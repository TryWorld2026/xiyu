//! 汐屿自有渠道的签名更新：发现、验证、后台暂存与安全移交安装器。
//!
//! Release 中的清单是唯一版本事实来源。官网与桌面端读取同一份清单；桌面端
//! 只接受由内置公钥验证的更新，并在启动安装脚本前校验归档、大小与程序哈希。

use base64::Engine;
use eframe::egui;
use ring::digest::{Context as HashContext, SHA256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) const FEED: &str = "https://xiyu.tryworld.com.cn/api/releases/latest";
pub(crate) const REPO: &str = "TryWorld2026/xiyu";
/// Ed25519 公钥（原始 32 字节的 base64）。私钥只保存在发布环境。
const PUBLIC_KEY_B64: &str = "64BLV8h32YdHu/HuAqRqqzibAgKGf06lINSUIRB5ZPg=";
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const STARTUP_DELAY: Duration = Duration::from_secs(12);
const RETRY_DELAY: Duration = Duration::from_secs(60 * 60);
const MAX_MANIFEST: usize = 256 * 1024;
const MAX_PACKAGE: u64 = 200 * 1024 * 1024;
const INSTALL_PREPARE_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<String>,
}

impl Version {
    fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim().strip_prefix('v').unwrap_or(text.trim());
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };
        if core.contains('+') || pre.is_some_and(|p| p.is_empty() || p.contains('+')) {
            return Err("不支持带构建元数据的版本号".into());
        }
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err("版本号格式无效".into());
        }
        let number = |s: &str| -> Result<u64, String> {
            if s.is_empty()
                || !s.bytes().all(|b| b.is_ascii_digit())
                || (s.len() > 1 && s.starts_with('0'))
            {
                return Err("版本号中的数字无效".into());
            }
            s.parse().map_err(|_| "版本号数值超出范围".into())
        };
        let mut identifiers = Vec::new();
        if let Some(pre) = pre {
            for id in pre.split('.') {
                if id.is_empty()
                    || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return Err("预发布标识无效".into());
                }
                if id.bytes().all(|b| b.is_ascii_digit()) && id.len() > 1 && id.starts_with('0') {
                    return Err("预发布数字标识不能有前导零".into());
                }
                identifiers.push(id.to_owned());
            }
        }
        Ok(Self { major: number(parts[0])?, minor: number(parts[1])?, patch: number(parts[2])?, pre: identifiers })
    }

    fn channel(&self) -> &'static str {
        if self.pre.is_empty() { "stable" } else { "preview" }
    }

    /// A preview client can graduate to a newer stable build, while a stable
    /// client never opts into prereleases on its own.
    fn accepts(&self, offered: &Self) -> bool {
        offered > self && (self.channel() == "preview" || offered.channel() == "stable")
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        self.major.cmp(&other.major).then(self.minor.cmp(&other.minor)).then(self.patch.cmp(&other.patch)).then_with(|| {
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (a, b) in self.pre.iter().zip(&other.pre) {
                        let (na, nb) = (a.parse::<u64>(), b.parse::<u64>());
                        let order = match (na, nb) {
                            (Ok(a), Ok(b)) => a.cmp(&b),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => a.cmp(b),
                        };
                        if order != Ordering::Equal { return order; }
                    }
                    self.pre.len().cmp(&other.pre.len())
                }
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) }
}

#[derive(Clone, Debug, serde::Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Artifact {
    name: String,
    url: String,
    size: u64,
    sha256: String,
    #[serde(default)]
    binary_sha256: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Payload {
    schema: u32,
    version: String,
    channel: String,
    published_at: String,
    notes: String,
    page: String,
    installer: Artifact,
    portable: Artifact,
}

#[derive(Clone, Debug)]
struct Release {
    payload: Payload,
    parsed: Version,
}

impl Release {
    fn tag(&self) -> String { format!("v{}", self.payload.version) }
}

fn canonical(value: &serde_json::Value) -> Result<String, String> {
    match value {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_unstable();
            let mut out = String::from("{");
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 { out.push(','); }
                out.push_str(&serde_json::to_string(key).map_err(|_| "清单无法规范化")?);
                out.push(':');
                out.push_str(&canonical(&map[key])?);
            }
            out.push('}');
            Ok(out)
        }
        serde_json::Value::Array(items) => {
            let mut out = String::from("[");
            for (index, item) in items.iter().enumerate() {
                if index > 0 { out.push(','); }
                out.push_str(&canonical(item)?);
            }
            out.push(']');
            Ok(out)
        }
        other => serde_json::to_string(other).map_err(|_| "清单包含不支持的数值".into()),
    }
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 120
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        && !name.starts_with('.')
}

fn allowed_url(text: &str, local: bool) -> bool {
    let Ok(url) = url::Url::parse(text) else { return false; };
    if url.username() != "" || url.password().is_some() || url.port().is_some() { return false; }
    if local {
        return url.scheme() == "http" && matches!(url.host_str(), Some("127.0.0.1") | Some("localhost"));
    }
    url.scheme() == "https" && url.host_str() == Some("github.com")
        && url.path().starts_with(&format!("/{REPO}/releases/download/"))
}

fn allowed_page_url(text: &str, local: bool, version: &str) -> bool {
    if local { return allowed_url(text, true); }
    text == format!("https://github.com/{REPO}/releases/tag/v{version}")
}

fn parse_manifest(bytes: &[u8], public_key: &[u8], local: bool) -> Result<Release, String> {
    if bytes.is_empty() || bytes.len() > MAX_MANIFEST { return Err("更新清单大小异常".into()); }
    let root: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| "更新清单不是有效 JSON".to_owned())?;
    let payload_value = root.get("payload").ok_or("更新清单缺少 payload")?.clone();
    let encoded = root.get("signature").and_then(|s| s.as_str()).ok_or("更新清单缺少签名")?;
    let engine = base64::engine::general_purpose::STANDARD;
    let signature = engine.decode(encoded).map_err(|_| "更新签名不是有效 base64")?;
    let canonical_payload = canonical(&payload_value)?;
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, public_key)
        .verify(canonical_payload.as_bytes(), &signature)
        .map_err(|_| "更新清单签名校验失败")?;
    let payload: Payload = serde_json::from_value(payload_value).map_err(|_| "更新清单字段无效")?;
    if payload.schema != 1 { return Err("不支持的更新清单版本".into()); }
    let parsed = Version::parse(&payload.version)?;
    if payload.channel != parsed.channel() { return Err("清单渠道与版本不匹配".into()); }
    if !safe_name(&payload.installer.name) || !safe_name(&payload.portable.name) { return Err("更新包名称无效".into()); }
    let expected_installer = format!("Xiyu-Setup-v{}-x64.exe", payload.version);
    let expected_portable = format!("Xiyu-v{}-windows-x64.zip", payload.version);
    if payload.installer.name != expected_installer || payload.portable.name != expected_portable {
        return Err("更新包名称与版本不匹配".into());
    }
    for artifact in [&payload.installer, &payload.portable] {
        if artifact.size == 0 || artifact.size > MAX_PACKAGE || !valid_sha256(&artifact.sha256) || !allowed_url(&artifact.url, local) {
            return Err("更新包大小、摘要或地址无效".into());
        }
    }
    if payload.portable.binary_sha256.as_deref().is_none_or(|hash| !valid_sha256(hash)) {
        return Err("免安装包缺少程序摘要".into());
    }
    if !allowed_page_url(&payload.page, local, &payload.version) || payload.notes.len() > 32 * 1024 {
        return Err("发布页或更新说明无效".into());
    }
    Ok(Release { payload, parsed })
}

fn feed_endpoint() -> String {
    std::env::var("XIYU_UPDATE_FEED").ok().map(|s| s.trim().trim_end_matches('?').to_owned())
        .filter(|s| !s.is_empty()).unwrap_or_else(|| FEED.to_owned())
}

fn feed_url(endpoint: &str, current: &Version) -> Result<String, String> {
    if std::env::var("XIYU_UPDATE_FEED").is_err() && endpoint != FEED {
        return Err("更新源地址无效".into());
    }
    let local = std::env::var("XIYU_UPDATE_FEED").is_ok();
    let url = url::Url::parse(endpoint).map_err(|_| "更新源地址无效")?;
    if local && !(url.scheme() == "http" && matches!(url.host_str(), Some("127.0.0.1") | Some("localhost"))) {
        return Err("本地更新源必须使用回环 HTTP 地址".into());
    }
    if !local && endpoint != FEED { return Err("更新源地址无效".into()); }
    Ok(format!("{endpoint}?channel={}", current.channel()))
}

fn read_limited(reader: impl Read, limit: usize, what: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader.take((limit + 1) as u64).read_to_end(&mut bytes).map_err(|_| format!("读取{what}失败"))?;
    if bytes.len() > limit { return Err(format!("{what}超过大小上限")); }
    Ok(bytes)
}

fn fetch_release(endpoint: &str, current: &Version) -> Result<Option<Release>, String> {
    let url = feed_url(endpoint, current)?;
    let local = std::env::var("XIYU_UPDATE_FEED").is_ok();
    let agent = crate::updates::update_agent_builder(None, Duration::from_secs(8))
        .map_err(|_| "无法初始化更新连接")?.build();
    let response = agent.get(&url)
        .set("User-Agent", concat!("Xiyu-Update/", env!("CARGO_PKG_VERSION")))
        .set("Accept", "application/json").call().map_err(|error| match error {
            ureq::Error::Status(404, _) => crate::tr!("暂未找到可用版本，请打开发布页查看", "No release is available yet. See the release page.").to_owned(),
            ureq::Error::Status(429, _) => crate::tr!("更新服务暂时限流，请稍后重试", "The update service is busy. Try again shortly.").to_owned(),
            _ => crate::tr!("无法连接更新服务，请检查网络后重试", "Could not reach the update service. Check your connection and try again.").to_owned(),
        })?;
    let bytes = read_limited(response.into_reader(), MAX_MANIFEST, "更新清单")?;
    let public_key = base64::engine::general_purpose::STANDARD.decode(PUBLIC_KEY_B64).map_err(|_| "内置更新公钥无效")?;
    let release = parse_manifest(&bytes, &public_key, local)?;
    Ok(current.accepts(&release.parsed).then_some(release))
}

struct DownloadedUpdate(PathBuf);

impl DownloadedUpdate {
    fn install(mut self, restart: bool) -> Result<(), String> {
        launch_installer(&self.0, restart)?;
        self.0.clear();
        Ok(())
    }
}

impl Drop for DownloadedUpdate {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() { let _ = std::fs::remove_dir_all(&self.0); }
    }
}

#[derive(Clone, Default)]
pub(crate) struct ExitAction(Arc<Mutex<Option<DownloadedUpdate>>>);

impl ExitAction {
    pub(crate) fn apply(&self) {
        let update = self.0.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(update) = update {
            if let Err(error) = update.install(false) {
                crate::resources::append_log(&crate::model::config_dir().join("diagnostics"), "updates",
                    &format!("{} 退出时无法启动更新程序：{error}", chrono::Utc::now().timestamp()));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Idle, Checking, Available, Downloading, Ready, Installing, UpToDate, Error }

enum Event {
    Checked { result: Result<Option<Release>, String>, automatic: bool },
    Progress(f32),
    Downloaded { result: Result<DownloadedUpdate, String>, automatic: bool },
    Installed(Result<(), String>),
}

pub(crate) struct State {
    rx: Option<Receiver<Event>>,
    phase: Phase,
    available: Option<Release>,
    progress: f32,
    automatic: bool,
    automatic_download: bool,
    cancel: Option<Arc<AtomicBool>>,
    staged: ExitAction,
    next_auto: Option<Instant>,
    history_path: Option<PathBuf>,
    last_manual_error: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self { rx: None, phase: Phase::Idle, available: None, progress: 0.0, automatic: false,
            automatic_download: false, cancel: None, staged: ExitAction::default(), next_auto: None,
            history_path: None, last_manual_error: None }
    }
}

impl Drop for State {
    fn drop(&mut self) {
        if let Some(cancel) = &self.cancel { cancel.store(true, Ordering::Relaxed); }
        let _ = self.staged.0.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}

impl State {
    pub(crate) fn load(path: PathBuf) -> Self {
        let mut state = Self::default();
        let next = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<i64>(&bytes).ok()).unwrap_or(0);
        let now = chrono::Utc::now().timestamp();
        let wait = if next <= now { STARTUP_DELAY.as_secs() as i64 } else { (next - now).min(CHECK_INTERVAL.as_secs() as i64) };
        state.next_auto = Some(Instant::now() + Duration::from_secs(wait.max(0) as u64));
        state.history_path = Some(path);
        state
    }

    pub(crate) fn exit_action(&self) -> ExitAction { self.staged.clone() }

    pub(crate) fn set_auto_update(&mut self, enabled: bool) {
        self.automatic = enabled;
        if enabled {
            if self.next_auto.is_none() { self.next_auto = Some(Instant::now() + STARTUP_DELAY); }
        } else if self.automatic_download {
            // Stop only our own background request. A verified, already
            // downloaded package and a manual download stay under user control.
            if let Some(cancel) = &self.cancel { cancel.store(true, Ordering::Relaxed); }
            self.rx = None;
            self.cancel = None;
            self.automatic_download = false;
            self.phase = Phase::Idle;
            self.progress = 0.0;
        }
    }

    fn choice_path(&self) -> Option<PathBuf> {
        self.history_path.as_ref().map(|path| path.with_file_name("brand-update-choice.txt"))
    }

    /// Older previews shipped with `auto_update=0`, while the control could only
    /// point at the retired upstream channel. Adopt those settings once. A
    /// completed check or an explicit choice in this updater means the saved
    /// value is intentional and must be preserved.
    pub(crate) fn adopt_legacy_auto_default(&self, enabled: &mut bool) -> bool {
        if *enabled || self.history_path.as_ref().is_some_and(|path| path.exists())
            || self.choice_path().is_some_and(|path| path.exists())
        {
            return false;
        }
        *enabled = true;
        true
    }

    /// Record an intentional choice, including turning automatic updates off
    /// before this installation has completed its first background check.
    pub(crate) fn remember_choice(&self) {
        let Some(path) = self.choice_path() else { return; };
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = std::fs::write(path, "brand-update");
    }

    fn remember(&mut self, delay: Duration) {
        self.next_auto = Some(Instant::now() + delay);
        let Some(path) = &self.history_path else { return; };
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = std::fs::write(path, (chrono::Utc::now().timestamp() + delay.as_secs() as i64).to_string());
    }

    fn begin_check(&mut self, ctx: &egui::Context, automatic: bool) {
        if self.rx.is_some() { return; }
        let Ok(current) = Version::parse(env!("CARGO_PKG_VERSION")) else { return; };
        let endpoint = feed_endpoint();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        if !automatic {
            self.phase = Phase::Checking;
            self.last_manual_error = None;
        }
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = fetch_release(&endpoint, &current);
            let _ = tx.send(Event::Checked { result, automatic });
            ctx.request_repaint();
        });
    }

    fn begin_download(&mut self, ctx: &egui::Context, release: Release, automatic: bool) {
        if self.rx.is_some() || self.staged.0.lock().unwrap_or_else(|e| e.into_inner()).is_some() { return; }
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.rx = Some(rx);
        self.cancel = Some(cancel.clone());
        self.automatic_download = automatic;
        self.phase = Phase::Downloading;
        self.progress = 0.0;
        self.available = Some(release.clone());
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = download_release(&release, &tx, &cancel);
            let _ = tx.send(Event::Downloaded { result, automatic });
            ctx.request_repaint();
        });
    }

    fn begin_install(&mut self, ctx: &egui::Context) {
        if self.rx.is_some() { return; }
        let Some(update) = self.staged.0.lock().unwrap_or_else(|e| e.into_inner()).take() else { return; };
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.phase = Phase::Installing;
        self.automatic_download = false;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = update.install(true);
            let _ = tx.send(Event::Installed(result));
            ctx.request_repaint();
        });
    }

    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        loop {
            let event = match self.rx.as_ref().map(Receiver::try_recv) {
                Some(Ok(event)) => event,
                Some(Err(TryRecvError::Empty)) | None => break,
                Some(Err(TryRecvError::Disconnected)) => {
                    // A panic in the worker must not leave the UI checking or
                    // downloading forever. Background failures stay quiet.
                    let background = self.automatic_download;
                    self.rx = None;
                    self.cancel = None;
                    self.automatic_download = false;
                    if background {
                        self.phase = Phase::Idle;
                        self.progress = 0.0;
                        self.remember(RETRY_DELAY);
                    } else {
                        self.phase = Phase::Error;
                        self.last_manual_error = Some("更新服务意外中断，请稍后重试".into());
                    }
                    break;
                }
            };
            match event {
                Event::Checked { result, automatic } => {
                    self.rx = None;
                    self.automatic_download = false;
                    match result {
                        Ok(Some(release)) => {
                            self.available = Some(release.clone());
                            self.phase = Phase::Available;
                            if automatic {
                                self.remember(CHECK_INTERVAL);
                                self.begin_download(ctx, release, true);
                            } else {
                                self.remember(CHECK_INTERVAL);
                            }
                        }
                        Ok(None) => {
                            self.available = None;
                            self.phase = Phase::UpToDate;
                            self.remember(CHECK_INTERVAL);
                        }
                        Err(error) => {
                            self.last_manual_error = Some(error);
                            self.phase = Phase::Error;
                            if automatic { self.remember(RETRY_DELAY); }
                        }
                    }
                }
                Event::Progress(value) => self.progress = value.clamp(0.0, 1.0),
                Event::Downloaded { result, automatic } => {
                    self.rx = None;
                    self.cancel = None;
                    self.automatic_download = false;
                    match result {
                        Ok(update) => {
                            *self.staged.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(update);
                            self.phase = Phase::Ready;
                            self.progress = 1.0;
                            if !automatic {
                                // "下载并安装" is one user action: once the
                                // verified package is staged, restart into it.
                                self.begin_install(ctx);
                            }
                        }
                        Err(error) => {
                            if automatic {
                                // Background failures stay quiet; try again later.
                                self.phase = Phase::Idle;
                                self.progress = 0.0;
                                self.remember(RETRY_DELAY);
                            } else {
                                self.phase = Phase::Error;
                                self.last_manual_error = Some(error);
                            }
                        }
                    }
                }
                Event::Installed(result) => {
                    self.rx = None;
                    match result {
                        Ok(()) => {
                            self.phase = Phase::Installing;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        Err(error) => {
                            self.phase = Phase::Error;
                            self.last_manual_error = Some(error);
                        }
                    }
                }
            }
        }
        if self.automatic && self.rx.is_none() && self.staged.0.lock().unwrap_or_else(|e| e.into_inner()).is_none()
            && self.next_auto.is_some_and(|at| Instant::now() >= at)
        {
            self.begin_check(ctx, true);
        }
    }

    /// 返回 true 表示「自动更新」开关被用户改变，调用方应保存设置。
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui, auto_update: &mut bool) -> bool {
        let mut changed = false;
        let version = self.available.as_ref().map(|r| r.payload.version.clone());
        let ready = self.phase == Phase::Ready;
        ui.horizontal_wrapped(|ui| {
            match self.phase {
                Phase::Checking => { ui.spinner(); ui.label(crate::tr!("正在检查更新…", "Checking for updates…")); }
                Phase::Available => {
                    ui.label(crate::tr!("发现新版本", "Update available"));
                    if let Some(version) = &version { ui.strong(format!("v{version}")); }
                }
                Phase::Downloading => {
                    ui.label(crate::tr!("正在下载并校验更新…", "Downloading and verifying…"));
                    ui.add(egui::ProgressBar::new(self.progress).desired_width(150.0).show_percentage());
                }
                Phase::Ready => {
                    ui.label(crate::tr!("更新已就绪，退出汐屿时会自动安装", "Update ready. It will install when Xiyu exits."));
                }
                Phase::Installing => { ui.spinner(); ui.label(crate::tr!("正在准备重启并安装…", "Preparing to restart and install…")); }
                Phase::UpToDate => { ui.label(crate::tr!("已是最新版本", "You are up to date")); }
                Phase::Error if self.last_manual_error.is_some() => {
                    ui.colored_label(egui::Color32::from_rgb(190, 70, 55), self.last_manual_error.as_deref().unwrap_or(""));
                }
                _ => { ui.label(crate::tr!("自动检查会在后台安静进行", "Automatic checks run quietly in the background")); }
            }
            if self.phase != Phase::Installing && self.phase != Phase::Downloading && self.phase != Phase::Checking {
                let label = if ready { crate::tr!("立即重启更新", "Restart and update") }
                    else if self.phase == Phase::Available { crate::tr!("下载并安装", "Download and install") }
                    else { crate::tr!("检查更新", "Check for updates") };
                if ui.button(label).clicked() {
                    if ready { self.begin_install(ui.ctx()); }
                    else if self.phase == Phase::Available {
                        if let Some(release) = self.available.clone() { self.begin_download(ui.ctx(), release, false); }
                    } else { self.begin_check(ui.ctx(), false); }
                }
            }
        });
        if self.phase == Phase::Available {
            if let Some(notes) = self.available.as_ref().map(|r| r.payload.notes.trim()).filter(|s| !s.is_empty()) {
                let preview: String = notes.chars().take(240).collect();
                ui.label(egui::RichText::new(preview.replace('\r', "")).size(12.0));
            }
        }
        if self.phase == Phase::Ready {
            if let Some(version) = &version { crate::extras::settings_hint(ui, &format!("v{version} 已通过签名与 SHA-256 校验。保留当前版本可继续使用；安装将安全替换程序文件。")); }
        }
        if ui.checkbox(auto_update, crate::tr!("自动检查并下载更新（后台进行，退出时安装）", "Check and download updates automatically (in background, install on exit)")).changed() {
            changed = true;
            self.set_auto_update(*auto_update);
            self.remember_choice();
        }
        crate::extras::settings_hint(ui, crate::tr!("更新来自汐屿 GitHub 正式发布页，并经过 Ed25519 签名校验。关闭此选项不会卸载已下载的版本。", "Updates come from Xiyu's GitHub releases and are verified with Ed25519. Turning this off keeps an update that was already downloaded."));
        changed
    }
}

fn download_release(release: &Release, tx: &Sender<Event>, cancel: &Arc<AtomicBool>) -> Result<DownloadedUpdate, String> {
    let package = &release.payload.portable;
    let local = std::env::var("XIYU_UPDATE_FEED").is_ok();
    let binary_hash = package.binary_sha256.as_deref().ok_or("清单缺少程序摘要")?;
    if !allowed_url(&package.url, local) { return Err("更新包地址不受信任".into()); }
    let root = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Xiyu/Updates");
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let work = root.join(format!("{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&work).map_err(|_| "无法创建更新缓存目录")?;
    let result = (|| {
        let agent = crate::updates::update_agent_builder(None, Duration::from_secs(20)).map_err(|_| "无法初始化下载连接")?.build();
        let response = agent.get(&package.url).set("User-Agent", concat!("Xiyu-Update/", env!("CARGO_PKG_VERSION")))
            .call().map_err(|error| match error {
                ureq::Error::Status(404, _) => "更新包尚未上传完成，请稍后重试".to_owned(),
                ureq::Error::Status(429, _) => "下载服务暂时限流，请稍后重试".to_owned(),
                _ => "无法连接更新下载服务，请稍后重试".to_owned(),
            })?;
        if let Ok(final_url) = url::Url::parse(response.get_url()) {
            let trusted_redirect = if local { allowed_url(final_url.as_str(), true) }
                else { final_url.scheme() == "https" && matches!(final_url.host_str(), Some("github.com") | Some("release-assets.githubusercontent.com") | Some("objects.githubusercontent.com")) };
            if !trusted_redirect { return Err("更新下载被重定向到不受信任的地址".to_owned()); }
        }
        let mut file = std::fs::File::create(work.join("update.zip")).map_err(|_| "无法保存更新包，请检查磁盘空间")?;
        let mut reader = response.into_reader();
        let mut context = HashContext::new(&SHA256);
        let mut buffer = [0u8; 64 * 1024];
        let mut total = 0u64;
        loop {
            if cancel.load(Ordering::Relaxed) { return Err("更新下载已取消".into()); }
            let read = reader.read(&mut buffer).map_err(|_| "下载中断，请稍后重试")?;
            if read == 0 { break; }
            total += read as u64;
            if total > package.size { return Err("更新包大小与签名清单不符".into()); }
            file.write_all(&buffer[..read]).map_err(|_| "无法保存更新包，请检查磁盘空间")?;
            context.update(&buffer[..read]);
            let _ = tx.send(Event::Progress(total as f32 / package.size as f32));
        }
        file.flush().map_err(|_| "无法保存更新包，请检查磁盘空间")?;
        let digest = context.finish();
        let actual: String = digest.as_ref().iter().map(|b| format!("{b:02x}")).collect();
        if total != package.size || !actual.eq_ignore_ascii_case(&package.sha256) {
            return Err("更新包不完整或 SHA-256 校验失败，请重新下载".into());
        }
        if cancel.load(Ordering::Relaxed) { return Err("更新下载已取消".into()); }
        let script = format!("\u{feff}{}", include_str!("../installer/update.ps1"));
        for (name, value) in [("apply.ps1", script), ("version.txt", release.payload.version.clone()), ("hash.txt", package.sha256.clone()), ("binary-hash.txt", binary_hash.to_owned())] {
            std::fs::write(work.join(name), value).map_err(|_| "无法准备更新程序文件")?;
        }
        Ok(work.clone())
    })();
    match result {
        Ok(path) => Ok(DownloadedUpdate(path)),
        Err(error) => { let _ = std::fs::remove_dir_all(&work); Err(error) }
    }
}

#[cfg(windows)]
fn launch_installer(work: &Path, restart: bool) -> Result<(), String> {
    let target = std::env::current_exe().map_err(|_| "无法找到当前程序")?;
    let shell = std::env::var_os("SystemRoot").map(PathBuf::from).ok_or("无法找到 Windows 目录")?
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let mut command = std::process::Command::new(shell);
    command.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(work.join("apply.ps1")).arg("-WorkPath").arg(work).arg("-TargetExe").arg(target)
        .arg("-ParentProcessId").arg(std::process::id().to_string());
    if !restart { command.arg("-NoRestart"); }
    let mut child = crate::child_process::spawn(&mut command).map_err(|_| "无法启动更新程序，请从官网下载安装包")?;
    let ready = work.join("ready");
    let deadline = Instant::now() + INSTALL_PREPARE_TIMEOUT;
    let failure = loop {
        match child.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) => break format!("更新程序在准备安装时退出（退出码 {}），请从官网重新下载", status.code().unwrap_or(-1)),
            Err(error) => break format!("无法读取更新程序状态（{error}），请从官网重新下载"),
        }
        if ready.is_file() { return Ok(()); }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() { break "安装准备超时，请稍后重试或从官网下载".to_owned(); }
        std::thread::sleep(remaining.min(Duration::from_millis(50)));
    };
    if child.kill().is_ok() { let _ = child.wait(); }
    Err(std::fs::read_to_string(work.join("error.txt")).unwrap_or(failure))
}

#[cfg(not(windows))]
fn launch_installer(_: &Path, _: bool) -> Result<(), String> { Err("应用内更新仅支持 Windows；其他平台请从官网下载".into()) }

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    fn release_bytes(version: &str, channel: &str, seed: u8) -> Vec<u8> {
        let name_setup = format!("Xiyu-Setup-v{version}-x64.exe");
        let name_zip = format!("Xiyu-v{version}-windows-x64.zip");
        let hash = "a".repeat(64);
        let payload = serde_json::json!({
            "schema": 1,
            "version": version,
            "channel": channel,
            "published_at": "2026-12-18T00:00:00Z",
            "notes": "verified preview",
            "page": format!("https://github.com/{REPO}/releases/tag/v{version}"),
            "installer": {
                "name": name_setup,
                "url": format!("https://github.com/{REPO}/releases/download/v{version}/Xiyu-Setup-v{version}-x64.exe"),
                "size": 42,
                "sha256": hash,
            },
            "portable": {
                "name": name_zip,
                "url": format!("https://github.com/{REPO}/releases/download/v{version}/Xiyu-v{version}-windows-x64.zip"),
                "size": 43,
                "sha256": hash,
                "binary_sha256": hash,
            }
        });
        let key = Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap();
        let signature = key.sign(canonical(&payload).unwrap().as_bytes());
        let envelope = serde_json::json!({
            "payload": payload,
            "signature": base64::engine::general_purpose::STANDARD.encode(signature.as_ref()),
        });
        serde_json::to_vec(&envelope).unwrap()
    }

    fn public(seed: u8) -> Vec<u8> {
        Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap().public_key().as_ref().to_vec()
    }

    #[test]
    fn versions_follow_semver_and_channels_graduate_safely() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("1.0.0-preview.2") < v("1.0.0-preview.10"));
        assert!(v("1.0.0-preview.10") < v("1.0.0"));
        assert!(v("1.0.0") < v("1.0.1"));
        assert!(v("1.0.0-preview.1") < v("1.0.0-preview.2"));
        assert!(v("1.0.0-preview.3").accepts(&v("1.0.0-preview.4")));
        assert!(v("1.0.0-preview.3").accepts(&v("1.0.0")));
        assert!(!v("1.0.0-preview.3").accepts(&v("1.0.0-preview.3")));
        assert!(!v("1.0.0-preview.3").accepts(&v("1.0.0-preview.2")));
        assert!(!v("1.0.0").accepts(&v("1.0.1-preview.1")));
        for bad in ["", "v1.2", "1.2.3.4", "1.02.3", "1.0.0-", "1.0.0-alpha..1", "1.0.0+build"] {
            assert!(Version::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn signed_manifest_validates_and_tampering_is_rejected() {
        let bytes = release_bytes("1.0.0-preview.4", "preview", 7);
        let release = parse_manifest(&bytes, &public(7), false).unwrap();
        assert_eq!(release.tag(), "v1.0.0-preview.4");
        assert!(parse_manifest(&bytes, &public(8), false).is_err());

        let mut value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        value["payload"]["notes"] = serde_json::json!("tampered");
        let tampered = serde_json::to_vec(&value).unwrap();
        assert!(parse_manifest(&tampered, &public(7), false).is_err());
    }

    #[test]
    fn signed_but_invalid_artifact_fields_are_rejected() {
        let mut value: serde_json::Value = serde_json::from_slice(&release_bytes("1.0.0-preview.4", "preview", 7)).unwrap();
        value["payload"]["portable"]["url"] = serde_json::json!("https://attacker.invalid/update.zip");
        let key = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
        let signature = key.sign(canonical(&value["payload"]).unwrap().as_bytes());
        value["signature"] = serde_json::json!(base64::engine::general_purpose::STANDARD.encode(signature.as_ref()));
        let bytes = serde_json::to_vec(&value).unwrap();
        assert!(parse_manifest(&bytes, &public(7), false).is_err());
        assert!(allowed_url("https://github.com.evil.invalid/release", false) == false);
        assert!(allowed_url("https://user@github.com/release", false) == false);
        assert!(safe_name("../update.zip") == false);
        assert!(safe_name("Xiyu-v1.0.0-windows-x64.zip"));
    }

    #[test]
    fn disabling_background_downloads_keeps_a_verified_package() {
        let mut state = State::default();
        let folder = std::env::temp_dir().join(format!("xiyu-updater-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&folder);
        *state.staged.0.lock().unwrap() = Some(DownloadedUpdate(folder.clone()));
        state.phase = Phase::Ready;
        state.set_auto_update(false);
        assert!(!state.automatic);
        assert_eq!(state.phase, Phase::Ready);
        assert!(state.staged.0.lock().unwrap().is_some());
        assert!(folder.exists());
        let _ = state.staged.0.lock().unwrap().take();
        let _ = std::fs::remove_dir(folder);
    }

    #[test]
    fn disabling_background_downloads_cancels_only_the_worker() {
        let mut state = State::default();
        let cancel = Arc::new(AtomicBool::new(false));
        state.cancel = Some(cancel.clone());
        state.automatic = true;
        state.automatic_download = true;
        state.phase = Phase::Downloading;
        state.set_auto_update(false);
        assert!(cancel.load(Ordering::Relaxed));
        assert_eq!(state.phase, Phase::Idle);
        assert!(!state.automatic_download);
        assert!(state.cancel.is_none());
    }

    #[test]
    fn legacy_preview_adopts_signed_updates_once_and_preserves_explicit_opt_out() {
        let folder = std::env::temp_dir().join(format!("xiyu-updater-migration-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let history = folder.join("brand-update.json");

        // A fresh preview installed with the retired upstream switch still off.
        let first = State::load(history.clone());
        let mut enabled = false;
        assert!(first.adopt_legacy_auto_default(&mut enabled));
        assert!(enabled);
        assert!(!first.adopt_legacy_auto_default(&mut enabled), "migration must not save twice");

        // Turning it off before the first check is an explicit decision.
        first.remember_choice();
        let second = State::load(history.clone());
        let mut disabled = false;
        assert!(!second.adopt_legacy_auto_default(&mut disabled));
        assert!(!disabled);

        // A check record also proves this is a preview using the signed updater.
        std::fs::remove_file(folder.join("brand-update-choice.txt")).unwrap();
        std::fs::write(&history, "0").unwrap();
        let third = State::load(history);
        let mut disabled = false;
        assert!(!third.adopt_legacy_auto_default(&mut disabled));
        assert!(!disabled);
        let _ = std::fs::remove_dir_all(folder);
    }
}
