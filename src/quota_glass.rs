//! 玻璃设置内的 AI 额度连接表单。
//!
//! 所有网络/浏览器/OAuth 验证都在隔离线程完成；凭据只在仍打开的主线程表单里
//! 提交，取消、关闭或切换后迟到回执不会写盘。页面快照永远不包含密钥、Cookie、
//! 访问令牌或自定义脚本正文。

use std::path::PathBuf;

use crate::app::{App, Cmd};
use crate::quota::{self, Provider};

/// 玻璃页原生支持的服务；中转的五种站点类型共用 `relay` 卡片与 `relay_mode`。
pub const PROVIDERS: &[Provider] = &[
    Provider::OpenCodeGo,
    Provider::MiniMax,
    Provider::Glm,
    Provider::DeepSeek,
    Provider::NewApi,
    Provider::OneApi,
    Provider::Sub2Api,
    Provider::RelayGeneral,
    Provider::RelayCustom,
    Provider::WorkBuddy,
    Provider::GrokBot,
    Provider::Gemini,
    Provider::Doubao,
    Provider::Kiro,
    Provider::Antigravity,
    Provider::Claude,
    Provider::Codex,
    Provider::Kimi,
    Provider::ZCode,
];

pub fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Codex => "codex",
        Provider::Claude => "claude",
        Provider::Kimi => "kimi",
        Provider::GrokBot => "grokbot",
        Provider::Gemini => "gemini",
        Provider::ZCode => "zcode",
        Provider::WorkBuddy => "workbuddy",
        Provider::DeepSeek => "deepseek",
        Provider::OpenCodeGo => "opencodego",
        Provider::MiniMax => "minimax",
        Provider::Glm => "glm",
        Provider::NewApi
        | Provider::OneApi
        | Provider::Sub2Api
        | Provider::RelayGeneral
        | Provider::RelayCustom => "relay",
        Provider::Kiro => "kiro",
        Provider::Doubao => "doubao",
        Provider::Antigravity => "antigravity",
    }
}

pub fn provider_from_key(key: &str) -> Option<Provider> {
    Some(match key {
        "codex" => Provider::Codex,
        "claude" => Provider::Claude,
        "kimi" => Provider::Kimi,
        "grokbot" => Provider::GrokBot,
        "gemini" => Provider::Gemini,
        "zcode" => Provider::ZCode,
        "workbuddy" => Provider::WorkBuddy,
        "deepseek" => Provider::DeepSeek,
        "opencodego" => Provider::OpenCodeGo,
        "minimax" => Provider::MiniMax,
        "glm" => Provider::Glm,
        "relay" => Provider::NewApi,
        "kiro" => Provider::Kiro,
        "doubao" => Provider::Doubao,
        "antigravity" => Provider::Antigravity,
        _ => return None,
    })
}

pub fn relay_key(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::NewApi => Some("newapi"),
        Provider::OneApi => Some("oneapi"),
        Provider::Sub2Api => Some("sub2api"),
        Provider::RelayGeneral => Some("general"),
        Provider::RelayCustom => Some("custom"),
        _ => None,
    }
}

/// 每种服务都有玻璃内的新增、导入或重连路径；ZCode 走智谱 API Key 重连。
pub fn reconnectable(_account: &quota::Account) -> bool {
    true
}

fn too_long(value: &str, max: usize) -> bool {
    value.chars().count() > max
}

fn valid_token(value: &str, max: usize) -> bool {
    !value.is_empty() && value.chars().count() <= max && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn valid_header(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32768 && value.bytes().all(|b| b >= 0x20 && b != 0x7f)
}

fn valid_script(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 65536 && !value.contains('\0')
}

struct PendingSet {
    api: Option<quota::api::Connect>,
    deepseek: Option<quota::deepseek::Connect>,
    workbuddy: Option<quota::workbuddy::DeferredConnect>,
    grok: Option<quota::grok::DeferredLogin>,
    gemini: Option<quota::gemini::Connect>,
    doubao: Option<quota::doubao::Connect>,
    kiro: Option<quota::kiro::Connect>,
}

impl Default for PendingSet {
    fn default() -> Self {
        Self { api: None, deepseek: None, workbuddy: None, grok: None, gemini: None, doubao: None, kiro: None }
    }
}

enum Outcome {
    Api(Result<quota::api::Validated, String>),
    DeepSeek(Result<quota::deepseek::Validated, String>),
    WorkBuddy(Result<quota::workbuddy::Validated, String>),
    Grok(Result<quota::grok::Validated, String>),
    Gemini(Result<quota::gemini::Connected, String>),
    Doubao(Result<quota::doubao::Validated, String>),
    Kiro(Result<quota::kiro::Connected, String>),
}

impl PendingSet {
    fn is_any(&self) -> bool {
        self.api.is_some()
            || self.deepseek.is_some()
            || self.workbuddy.is_some()
            || self.grok.is_some()
            || self.gemini.is_some()
            || self.doubao.is_some()
            || self.kiro.is_some()
    }

    fn poll(&self) -> Option<Outcome> {
        if let Some(c) = &self.api {
            return c.poll().map(Outcome::Api);
        }
        if let Some(c) = &self.deepseek {
            return c.poll().map(Outcome::DeepSeek);
        }
        if let Some(c) = &self.workbuddy {
            return c.poll().map(Outcome::WorkBuddy);
        }
        if let Some(c) = &self.grok {
            return c.poll().map(Outcome::Grok);
        }
        if let Some(c) = &self.gemini {
            return c.poll().map(Outcome::Gemini);
        }
        if let Some(c) = &self.doubao {
            return c.poll().map(Outcome::Doubao);
        }
        if let Some(c) = &self.kiro {
            return c.poll().map(Outcome::Kiro);
        }
        None
    }

    fn cancel(&mut self) {
        // Kiro 有权验线程可协作退出；其余 Drop 即置各自取消标志。
        if let Some(c) = self.kiro.as_mut() {
            c.cancel();
        }
        *self = Self::default();
    }
}

pub struct Form {
    pub open: bool,
    pub target: Option<String>,
    pub target_alias: String,
    pub provider: Provider,
    pub relay_mode: String,
    pub region: String,
    pub login_mode: String,
    pub source: String,
    pub alias: String,
    pub secret: String,
    pub user_id: String,
    pub script: String,
    pub access_token: String,
    pub gemini_email: String,
    pub gemini_cookie: String,
    pub doubao_cookie: String,
    pub file_path: String,
    pub busy: bool,
    pub status: Option<String>,
    pub status_tone: String,
    pending: PendingSet,
    redactions: Vec<String>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            open: false,
            target: None,
            target_alias: String::new(),
            provider: Provider::OpenCodeGo,
            relay_mode: "auto".into(),
            region: "cn".into(),
            login_mode: if cfg!(windows) { "auto".into() } else { "cookie".into() },
            source: String::new(),
            alias: String::new(),
            secret: String::new(),
            user_id: String::new(),
            script: String::new(),
            access_token: String::new(),
            gemini_email: String::new(),
            gemini_cookie: String::new(),
            doubao_cookie: String::new(),
            file_path: String::new(),
            busy: false,
            status: None,
            status_tone: "info".into(),
            pending: PendingSet::default(),
            redactions: Vec::new(),
        }
    }
}

impl Form {
    pub fn is_busy(&self) -> bool {
        self.busy && self.pending.is_any()
    }
    pub fn reconnect_target(&self) -> bool {
        self.target.is_some()
    }
    pub fn clear_secret(&mut self) {
        self.remember_credentials();
        self.clear_secrets();
    }
    pub fn clear_secrets(&mut self) {
        self.secret.clear();
        self.script.clear();
        self.access_token.clear();
        self.gemini_cookie.clear();
        self.doubao_cookie.clear();
    }
    pub fn clear_status(&mut self) {
        self.status = None;
        self.status_tone = "info".into();
    }
    fn redact(&self, message: String) -> String {
        let mut clean = message;
        for value in &self.redactions {
            if !value.is_empty() {
                clean = clean.replace(value, "[已隐藏]");
            }
        }
        clean
    }
    fn remember_credentials(&mut self) {
        let values = [
            self.secret.as_str(),
            self.script.as_str(),
            self.access_token.as_str(),
            self.gemini_cookie.as_str(),
            self.doubao_cookie.as_str(),
        ];
        for value in values {
            let trimmed = value.trim();
            for candidate in [value, trimmed] {
                if candidate.len() >= 4 && !self.redactions.iter().any(|known| known == candidate) {
                    self.redactions.push(candidate.into());
                }
            }
        }
    }
    pub fn set_info(&mut self, message: impl Into<String>) {
        self.status = Some(self.redact(message.into()));
        self.status_tone = "info".into();
    }
    pub fn set_error(&mut self, message: impl Into<String>) {
        self.status = Some(self.redact(message.into()));
        self.status_tone = "error".into();
    }
    pub fn set_ok(&mut self, message: impl Into<String>) {
        self.status = Some(self.redact(message.into()));
        self.status_tone = "ok".into();
    }
    pub fn set_warning(&mut self, message: impl Into<String>) {
        self.status = Some(self.redact(message.into()));
        self.status_tone = "warn".into();
    }
    fn reset_fields(&mut self) {
        let defaults = Self { open: true, ..Self::default() };
        self.provider = defaults.provider;
        self.relay_mode = defaults.relay_mode;
        self.region = defaults.region;
        self.login_mode = defaults.login_mode;
        self.source.clear();
        self.alias.clear();
        self.user_id.clear();
        self.gemini_email.clear();
        self.file_path.clear();
        self.clear_secrets();
        self.clear_status();
    }
    fn begin(&mut self, pending: PendingSet, info: &str) {
        self.remember_credentials();
        self.pending = pending;
        self.busy = true;
        self.clear_secrets();
        self.set_info(info);
    }
    fn finish(&mut self) {
        self.pending.cancel();
        self.busy = false;
    }
}

impl App {
    /// 打开新增/重连表单。不读取旧密钥到表单；自定义中转只回填非敏感字段，
    /// 已保存的脚本与令牌在提交时作为留空回退值使用。
    pub(crate) fn glass_quota_open(&mut self, id: Option<&str>) -> Result<String, String> {
        if self.quota.glass.is_busy() {
            return Err("已有连接正在验证，请等待完成或先取消。".into());
        }
        let mut form = Form { open: true, ..Form::default() };
        if let Some(id) = id {
            let Some(account) = self.quota.config.accounts.iter().find(|a| a.id == id).cloned() else {
                return Err("账号已不存在，请刷新列表后重试。".into());
            };
            form.target = Some(id.to_string());
            form.target_alias = if account.alias.trim().is_empty() { account.provider.display_name().into() } else { account.alias.clone() };
            form.alias = account.alias.clone();
            if account.provider.relay() {
                form.provider = Provider::NewApi;
                form.relay_mode = relay_key(account.provider).unwrap_or("auto").into();
                form.source = account.source.to_string_lossy().into_owned();
                match account.provider {
                    Provider::NewApi => {
                        if let Some(uid) = quota::api::new_api_user_id(&account) {
                            form.relay_mode = "user_token".into();
                            form.user_id = uid;
                        }
                    }
                    Provider::RelayCustom => {
                        if let Some(saved) = quota::api::custom_credentials(&account) {
                            form.user_id = saved.user_id;
                        }
                    }
                    _ => {}
                }
            } else {
                form.provider = match account.provider { Provider::ZCode => Provider::Glm, other => other };
                match account.provider {
                    Provider::MiniMax | Provider::Glm => {
                        form.region = if account.source.to_string_lossy() == "global" { "global".into() } else { "cn".into() };
                    }
                    Provider::Gemini => {
                        form.login_mode = if cfg!(windows) { "browser".into() } else { "cookie".into() };
                        form.gemini_email = quota::gemini::address(&account).unwrap_or_default();
                    }
                    Provider::Doubao => {
                        form.login_mode = if cfg!(windows) { "browser".into() } else { "cookie".into() };
                    }
                    Provider::WorkBuddy => {
                        form.login_mode = if cfg!(windows) { "auto".into() } else { "local".into() };
                    }
                    Provider::GrokBot => {
                        form.login_mode = if cfg!(windows) { "browser".into() } else { "file".into() };
                        if !account.source.as_os_str().is_empty() { form.file_path = account.source.to_string_lossy().into_owned(); }
                    }
                    Provider::Kiro => {
                        let path = quota::kiro::path().or_else(|| if account.source.is_file() { Some(account.source.clone()) } else { None });
                        if let Some(path) = path { form.file_path = path.to_string_lossy().into_owned(); }
                    }
                    Provider::Codex | Provider::Kimi | Provider::Claude => {
                        if !account.source.as_os_str().is_empty() { form.file_path = account.source.to_string_lossy().into_owned(); }
                    }
                    _ => {}
                }
            }
        }
        self.quota.glass = form;
        Ok("已打开连接表单。".into())
    }

    pub(crate) fn glass_quota_close(&mut self) -> Result<String, String> {
        if self.quota.glass.is_busy() {
            return Err("正在验证凭据，请先取消连接再关闭表单。".into());
        }
        self.quota.glass = Form::default();
        Ok("已收起连接表单。".into())
    }

    pub(crate) fn glass_quota_reset_form(&mut self) -> Result<String, String> {
        if self.quota.glass.is_busy() {
            return Err("正在验证凭据，请先取消连接再重置。".into());
        }
        let target = self.quota.glass.target.clone();
        self.glass_quota_open(target.as_deref())
    }

    pub(crate) fn glass_quota_cancel(&mut self) -> Result<String, String> {
        if !self.quota.glass.is_busy() {
            return Err("当前没有正在验证的连接。".into());
        }
        self.quota.glass.finish();
        self.quota.glass.clear_secrets();
        self.quota.glass.set_info("已取消连接，凭据未保存。");
        Ok("已取消连接，凭据未保存。".into())
    }

    /// 关闭/隐藏设置或页面销毁时直接丢弃内存态，不触碰任何已保存凭据。
    pub fn glass_quota_abandon(&mut self) {
        self.quota.glass.pending.cancel();
        self.quota.glass = Form::default();
    }

    pub fn glass_quota_is_busy(&self) -> bool {
        self.quota.glass.is_busy()
    }

    /// Grok Bot 浏览器 OAuth：只把一次性授权 URL 交给系统浏览器，verifier 保留在 worker 内。
    pub(crate) fn glass_quota_login_browser(&mut self) -> Result<String, String> {
        if self.quota.glass.is_busy() {
            return Err("已有连接正在验证，请等待完成或先取消。".into());
        }
        if !self.module_on(crate::app::QUOTA_PAGE) {
            return Err("请先启用 AI 额度页面。".into());
        }
        if self.quota.glass.provider != Provider::GrokBot {
            return Err("浏览器登录仅适用于 Grok Bot。".into());
        }
        let mut alias = self.quota.glass.alias.trim().to_string();
        if too_long(&alias, 48) || alias.chars().any(|c| c.is_control()) {
            return Err("账号别名不能超过 48 个字符，且不能包含控制字符。".into());
        }
        let target_id = self.quota.glass.target.clone();
        let old = target_id.as_deref().and_then(|id| self.quota.config.accounts.iter().find(|a| a.id == id)).cloned();
        if target_id.is_some() {
            let Some(old) = &old else { return Err("原账号已不存在，请刷新列表后重试。".into()); };
            if old.provider != Provider::GrokBot { return Err("重连时不能更改服务类型。".into()); }
            if alias.is_empty() { alias = old.alias.clone(); }
        }
        let expected = old.as_ref().and_then(|a| a.slot.clone());
        let (pending, url) = quota::grok::DeferredLogin::start_for(alias, expected)?;
        let info = if old.is_some() {
            "请在浏览器中完成原 Grok 账号登录；验证通过后将重连并更新授权。"
        } else {
            "请在浏览器中完成 Grok 登录；验证通过后将添加账号。"
        };
        self.quota.glass.begin(PendingSet { grok: Some(pending), ..PendingSet::default() }, info);
        self.pending.push(Cmd::OpenUrl(url));
        Ok(info.into())
    }

    pub(crate) fn glass_quota_import_claude(&mut self, kind: &str) -> Result<String, String> {
        if self.quota.glass.is_busy() { return Err("已有连接正在验证，请等待完成或先取消。".into()); }
        if !self.module_on(crate::app::QUOTA_PAGE) { return Err("请先启用 AI 额度页面。".into()); }
        if self.quota.glass.provider != Provider::Claude { return Err("当前表单不是 Claude 服务。".into()); }
        let alias = self.quota.glass.alias.trim().to_string();
        if too_long(&alias, 48) || alias.chars().any(|c| c.is_control()) {
            return Err("账号别名不能超过 48 个字符，且不能包含控制字符。".into());
        }
        let target_id = self.quota.glass.target.clone();
        let mut candidate = self.quota.config.clone();
        let result = if let Some(id) = target_id.as_deref() {
            candidate.reconnect_claude_local(id, kind).map(|_| ())
        } else {
            match kind {
                "desktop" => candidate.connect_claude_desktop(&alias).map(|_| ()),
                "code" => candidate.connect_claude_code(&alias).map(|_| ()),
                _ => Err("不支持的 Claude 本机读取方式。".into()),
            }
        };
        if let Err(error) = result.and_then(|_| candidate.save_checked()) {
            self.quota.glass.set_error(error.clone());
            return Err(error);
        }
        self.quota.config = candidate;
        if let Some(id) = target_id.as_deref() {
            self.quota.rows.remove(id);
            self.quota.stale.remove(id);
            self.quota.busy.remove(id);
            self.quota.glass.target = None;
            self.quota.glass.target_alias.clear();
        }
        self.quota.save_snapshots();
        let message = match (target_id.is_some(), kind) {
            (true, "desktop") => "已重新连接 Claude 桌面版，保留原账号设置。",
            (true, "code") => "已重新连接 Claude Code，保留原账号设置。",
            (true, _) => "已重新连接 Claude Code，保留原账号设置。",
            (false, "desktop") => "已连接，数据随 Claude 桌面版使用更新。",
            (false, _) => "本地采集已启用，使用 Claude Code 后更新。",
        };
        if target_id.is_some() {
            self.quota.glass.set_ok(message);
        }
        self.quota.note = message.into();
        self.pending.push(Cmd::QuotaConnected);
        Ok(message.into())
    }

    /// 同步读取当前 Antigravity CLI 登录；不启动浏览器，不保存额外秘密。
    pub(crate) fn glass_quota_connect_antigravity(&mut self) -> Result<String, String> {
        if self.quota.glass.is_busy() { return Err("已有连接正在验证，请等待完成或先取消。".into()); }
        if !self.module_on(crate::app::QUOTA_PAGE) { return Err("请先启用 AI 额度页面。".into()); }
        if self.quota.glass.provider != Provider::Antigravity { return Err("当前表单不是 Antigravity 服务。".into()); }
        let alias = self.quota.glass.alias.trim().to_string();
        if too_long(&alias, 48) || alias.chars().any(|c| c.is_control()) {
            return Err("账号别名不能超过 48 个字符，且不能包含控制字符。".into());
        }
        let reconnect = self.quota.glass.target.is_some();
        let mut candidate = self.quota.config.clone();
        let outcome = candidate.connect_antigravity(&alias).and_then(|id| candidate.save_checked().map(|_| id));
        let id = match outcome {
            Ok(id) => id,
            Err(error) => { self.quota.glass.set_error(error.clone()); return Err(error); }
        };
        self.quota.config = candidate;
        self.quota.rows.remove(&id);
        self.quota.stale.remove(&id);
        self.quota.busy.remove(&id);
        self.quota.save_snapshots();
        let message = if reconnect { "已重新连接 Antigravity。" } else { "已添加 Antigravity 额度来源。" };
        self.quota.glass.target = None;
        self.quota.glass.target_alias.clear();
        self.quota.glass.set_ok(message);
        self.quota.note = message.into();
        self.pending.push(Cmd::QuotaConnected);
        Ok(message.into())
    }

    /// 忽略表单里的路径，只从 Grok Bot 默认本机安装导入。
    pub(crate) fn glass_quota_import_local_grok(&mut self) -> Result<String, String> {
        if self.quota.glass.provider != Provider::GrokBot {
            return Err("本机默认导入仅适用于 Grok Bot；其他服务请填写登录文件路径。".into());
        }
        if self.quota.glass.is_busy() {
            return Err("已有连接正在验证，请等待完成或先取消。".into());
        }
        let saved = std::mem::take(&mut self.quota.glass.file_path);
        let result = self.glass_quota_import_file();
        self.quota.glass.file_path = saved;
        result
    }

    /// 从用户选择的本地登录/用量 JSON 导入；Grok 留空时尝试默认本机安装。
    pub(crate) fn glass_quota_import_file(&mut self) -> Result<String, String> {
        if self.quota.glass.is_busy() { return Err("已有连接正在验证，请等待完成或先取消。".into()); }
        if !self.module_on(crate::app::QUOTA_PAGE) { return Err("请先启用 AI 额度页面。".into()); }
        let provider = self.quota.glass.provider;
        if provider == Provider::Kiro {
            return self.glass_quota_start_mode(Some("file"));
        }
        if !matches!(provider, Provider::GrokBot | Provider::Codex | Provider::Kimi | Provider::Claude) {
            return Err("当前服务不使用登录文件导入。".into());
        }
        let alias = self.quota.glass.alias.trim().to_string();
        if too_long(&alias, 48) || alias.chars().any(|c| c.is_control()) {
            return Err("账号别名不能超过 48 个字符，且不能包含控制字符。".into());
        }
        let raw = self.quota.glass.file_path.trim().to_string();
        if raw.len() > 4096 || raw.chars().any(|c| c.is_control()) { return Err("登录文件路径格式无效。".into()); }
        let path = if !raw.is_empty() {
            PathBuf::from(raw)
        } else if provider == Provider::GrokBot {
            quota::grok::native_path().ok_or_else(|| "请先安装 Grok Bot 并登录，或展开“导入其他登录文件”选择文件。".to_string())?
        } else {
            return Err("请选择已有的登录 JSON 文件。".into());
        };
        if !path.is_file() { return Err("请选择已有的登录 JSON 文件。".into()); }
        let target_id = self.quota.glass.target.clone();
        let mut candidate = self.quota.config.clone();
        let result = if let Some(id) = target_id.as_deref() {
            candidate.reconnect_import(provider, id, &path)
        } else {
            candidate.add(provider, alias, path).map(|_| ())
        };
        if let Err(error) = result.and_then(|_| candidate.save_checked()) {
            self.quota.glass.set_error(error.clone());
            return Err(error);
        }
        self.quota.config = candidate;
        let reconnect = target_id.is_some();
        if let Some(id) = target_id.as_deref() {
            self.quota.rows.remove(id);
            self.quota.stale.remove(id);
            self.quota.busy.remove(id);
            self.quota.glass.target = None;
            self.quota.glass.target_alias.clear();
        }
        let message = if reconnect {
            match provider {
                Provider::GrokBot => "已重新连接 Grok Bot，保留原账号设置。",
                Provider::Claude => "已重新连接 Claude，保留原账号设置。",
                Provider::Codex => "已重新连接 Codex，保留原账号设置。",
                _ => "已重新连接 Kimi，保留原账号设置。",
            }
        } else if provider == Provider::GrokBot {
            "已从登录文件导入 Grok Bot 账号。"
        } else {
            "已导入本机登录文件，正在读取额度。"
        };
        self.quota.glass.clear_secrets();
        if reconnect { self.quota.glass.set_ok(message); }
        self.quota.note = message.into();
        self.pending.push(Cmd::QuotaConnected);
        Ok(message.into())
    }

    pub(crate) fn glass_quota_start(&mut self) -> Result<String, String> {
        self.glass_quota_start_mode(None)
    }

    /// `mode` 只用于 Kiro 的 `local`/`file` 或 WorkBuddy 的 `auto`/`local`/`browser`。
    pub(crate) fn glass_quota_start_mode(&mut self, mode: Option<&str>) -> Result<String, String> {
        if self.quota.glass.is_busy() { return Err("已有连接正在验证，请等待完成或先取消。".into()); }
        if !self.module_on(crate::app::QUOTA_PAGE) { return Err("请先启用 AI 额度页面。".into()); }
        let provider = self.quota.glass.provider;
        if provider == Provider::ZCode { return Err(quota::ZCODE_RECONNECT.into()); }
        let alias = self.quota.glass.alias.trim().to_string();
        if too_long(&alias, 48) || alias.chars().any(|c| c.is_control()) {
            return Err("账号别名不能超过 48 个字符，且不能包含控制字符。".into());
        }
        let target_id = self.quota.glass.target.clone();
        let old = target_id.as_deref().and_then(|id| self.quota.config.accounts.iter().find(|a| a.id == id)).cloned();
        if target_id.is_some() {
            let Some(old) = &old else { return Err("原账号已不存在，请刷新列表后重试。".into()); };
            let expected = match old.provider { Provider::ZCode => Provider::Glm, other => other };
            if provider != expected { return Err("重连时不能更改服务类型。".into()); }
            if provider == Provider::NewApi {
                let wanted = relay_key(old.provider).unwrap_or("auto");
                if old.provider != Provider::NewApi && self.quota.glass.relay_mode != wanted {
                    return Err("重连时不能更改站点类型。".into());
                }
            }
        }
        // 重连时留空别名保留原设置，避免 worker 的服务默认名覆盖用户命名。
        let alias = if alias.is_empty() {
            old.as_ref().map(|account| account.alias.clone()).filter(|saved| !saved.trim().is_empty()).unwrap_or(alias)
        } else {
            alias
        };
        match provider {
            Provider::GrokBot => return self.glass_quota_login_browser(),
            Provider::Antigravity => return Err("Antigravity 使用“连接本机 CLI”按钮，无需在线验证。".into()),
            Provider::Claude | Provider::Codex | Provider::Kimi => {
                return Err("此服务从本机登录/用量文件读取，请使用导入或本机读取操作。".into());
            }
            Provider::DeepSeek => {
                let raw = self.quota.glass.secret.trim().to_string();
                if !valid_token(&raw, 8192) { return Err("凭据格式无效，请检查是否包含空白或控制字符。".into()); }
                let connect = quota::deepseek::Connect::start(alias, raw);
                self.quota.glass.begin(PendingSet { deepseek: Some(connect), ..PendingSet::default() }, "正在验证凭据并读取 DeepSeek 余额，请稍候…");
                return Ok("正在验证凭据并读取 DeepSeek 余额…".into());
            }
            Provider::WorkBuddy => {
                let selected = mode.unwrap_or(self.quota.glass.login_mode.as_str()).to_string();
                let mode = match selected.as_str() {
                    "local" => quota::workbuddy::ConnectMode::Local,
                    "browser" => quota::workbuddy::ConnectMode::Browser,
                    "auto" => quota::workbuddy::ConnectMode::Auto,
                    _ => return Err("不支持的 WorkBuddy 连接方式。".into()),
                };
                if !cfg!(windows) && mode == quota::workbuddy::ConnectMode::Browser {
                    return Err("WorkBuddy 浏览器登录暂仅支持 Windows；可改用本机客户端登录。".into());
                }
                let expected = old.as_ref().and_then(|a| a.slot.clone());
                let connect = quota::workbuddy::DeferredConnect::start(alias, expected, mode);
                let info = if mode == quota::workbuddy::ConnectMode::Browser { "请在默认浏览器完成 WorkBuddy 官网登录…" } else { "正在识别 WorkBuddy 本机登录…" };
                self.quota.glass.begin(PendingSet { workbuddy: Some(connect), ..PendingSet::default() }, info);
                return Ok(info.into());
            }
            Provider::Gemini => {
                let selected = mode.unwrap_or(self.quota.glass.login_mode.as_str()).to_string();
                let expected = old.as_ref().and_then(|a| a.slot.clone());
                let raw_email = self.quota.glass.gemini_email.trim().to_string();
                if raw_email.len() > 320 || raw_email.chars().any(|c| c.is_control()) { return Err("Google 邮箱格式无效。".into()); }
                let connect = if selected == "cookie" {
                    let header = self.quota.glass.gemini_cookie.trim().to_string();
                    if raw_email.is_empty() { return Err("手动 Cookie 连接需要填写 Google 邮箱。".into()); }
                    if !valid_header(&header) { return Err("Gemini Cookie 头格式无效，请只粘贴一行完整的 Cookie 请求头。".into()); }
                    quota::gemini::Connect::start(alias, raw_email, Some(header), expected)
                } else if selected == "browser" {
                    if !cfg!(windows) { return Err("Chrome 原生连接暂仅支持 Windows，可使用手动 Cookie 连接。".into()); }
                    quota::gemini::Connect::start(alias, raw_email, None, expected)
                } else {
                    return Err("不支持的 Gemini 连接方式。".into());
                };
                self.quota.glass.begin(PendingSet { gemini: Some(connect), ..PendingSet::default() }, "正在连接并验证 Gemini 额度…");
                return Ok("正在连接并验证 Gemini 额度…".into());
            }
            Provider::Doubao => {
                let selected = mode.unwrap_or(self.quota.glass.login_mode.as_str()).to_string();
                let expected = old.as_ref().and_then(|a| a.slot.clone());
                let source = match selected.as_str() {
                    "cookie" => {
                        let header = self.quota.glass.doubao_cookie.trim().to_string();
                        if !valid_header(&header) { return Err("豆包 Cookie 头格式无效，请只粘贴一行完整的 Cookie 请求头。".into()); }
                        quota::doubao::LoginSource::Cookie(header)
                    }
                    "browser" => {
                        if !cfg!(windows) { return Err("豆包浏览器登录暂仅支持 Windows，可使用手动 Cookie 连接。".into()); }
                        quota::doubao::LoginSource::Browser
                    }
                    "local" => {
                        if !cfg!(windows) { return Err("豆包本机客户端导入暂仅支持 Windows，可使用手动 Cookie 连接。".into()); }
                        quota::doubao::LoginSource::Local
                    }
                    _ => return Err("不支持的豆包连接方式。".into()),
                };
                let connect = quota::doubao::Connect::start(alias, source, expected);
                self.quota.glass.begin(PendingSet { doubao: Some(connect), ..PendingSet::default() }, "正在连接豆包，请按提示在独立窗口登录…");
                return Ok("正在连接豆包…".into());
            }
            Provider::Kiro => {
                let path = if matches!(mode, Some("local")) {
                    quota::kiro::path().ok_or_else(|| "未找到 Kiro 登录目录；请选择登录 JSON 文件。".to_string())?
                } else if mode == Some("file") || self.quota.glass.file_path.trim().is_empty() {
                    if mode == Some("file") {
                        let raw = self.quota.glass.file_path.trim();
                        if raw.is_empty() { return Err("请选择 Kiro 登录 JSON 文件。".into()); }
                        if raw.len() > 4096 || raw.chars().any(|c| c.is_control()) { return Err("登录文件路径格式无效。".into()); }
                        let path = PathBuf::from(raw);
                        if !path.is_file() { return Err("请选择已有的 Kiro 登录 JSON 文件。".into()); }
                        path
                    } else {
                        quota::kiro::path().ok_or_else(|| "未找到 Kiro 登录目录；请选择登录 JSON 文件。".to_string())?
                    }
                } else {
                    let raw = self.quota.glass.file_path.trim();
                    if raw.len() > 4096 || raw.chars().any(|c| c.is_control()) { return Err("登录文件路径格式无效。".into()); }
                    let path = PathBuf::from(raw);
                    if !path.is_file() { return Err("请选择已有的 Kiro 登录 JSON 文件。".into()); }
                    path
                };
                let connect = quota::kiro::Connect::start(path, alias, old.clone());
                self.quota.glass.begin(PendingSet { kiro: Some(connect), ..PendingSet::default() }, "正在核验 Kiro 用户与额度…");
                return Ok("正在核验 Kiro 用户与额度…".into());
            }
            _ => {}
        }

        // 以下均为 API Key/中转路径，以及 MiniMax / GLM 的区域与认证方式分支。
        let form_provider = provider;
        let relay_mode = self.quota.glass.relay_mode.clone();
        let source = self.quota.glass.source.trim().to_string();
        let raw_secret = self.quota.glass.secret.trim().to_string();
        let raw_uid = self.quota.glass.user_id.trim().to_string();
        let raw_access = self.quota.glass.access_token.trim().to_string();
        let raw_script = self.quota.glass.script.clone();
        if source.len() > 2048 || source.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err("站点地址格式无效，请检查是否包含空白。".into());
        }
        if form_provider == Provider::NewApi {
            if source.is_empty() { return Err("请填写中转站站点地址。".into()); }
            let pending = match relay_mode.as_str() {
                "custom" => {
                    let saved = if old.as_ref().is_some_and(|a| a.provider == Provider::RelayCustom) { quota::api::custom_credentials(old.as_ref().unwrap()) } else { None };
                    let script = if !raw_script.trim().is_empty() { raw_script } else { saved.as_ref().map(|c| c.script.clone()).unwrap_or_else(|| quota::relay::script::DEFAULT_SCRIPT.to_string()) };
                    if !valid_script(&script) { return Err("查询脚本不能为空、不能包含 NUL，且不能超过 65536 字节。".into()); }
                    if !raw_secret.is_empty() && !valid_token(&raw_secret, 8192) { return Err("API Key 格式无效，请检查是否包含空白或控制字符。".into()); }
                    if !raw_access.is_empty() && !valid_token(&raw_access, 8192) { return Err("访问令牌格式无效，请检查是否包含空白或控制字符。".into()); }
                    if too_long(&raw_uid, 256) || raw_uid.chars().any(|c| c.is_control()) { return Err("脚本用户 ID 格式无效。".into()); }
                    let credential = quota::relay::script::Credential {
                        script,
                        api_key: if raw_secret.is_empty() { saved.as_ref().map(|c| c.api_key.clone()).unwrap_or_default() } else { raw_secret },
                        access_token: if raw_access.is_empty() { saved.as_ref().map(|c| c.access_token.clone()).unwrap_or_default() } else { raw_access },
                        user_id: if raw_uid.is_empty() { saved.as_ref().map(|c| c.user_id.clone()).unwrap_or_default() } else { raw_uid },
                    };
                    quota::api::Connect::start_custom(source, alias.clone(), credential)
                }
                "user_token" => {
                    if !valid_token(&raw_secret, 8192) { return Err("访问令牌格式无效，请检查是否包含空白或控制字符。".into()); }
                    if raw_uid.is_empty() || raw_uid.len() > 32 || !raw_uid.bytes().all(|b| b.is_ascii_digit()) {
                        return Err("用户 ID 格式无效，请检查是否为纯数字。".into());
                    }
                    quota::api::Connect::start_new_api_user(source, alias.clone(), raw_secret, raw_uid)
                }
                "auto" => {
                    if !valid_token(&raw_secret, 8192) { return Err("凭据格式无效，请检查是否包含空白或控制字符。".into()); }
                    quota::api::Connect::start_auto(source, alias.clone(), raw_secret)
                }
                "newapi" | "oneapi" | "sub2api" | "general" => {
                    if !valid_token(&raw_secret, 8192) { return Err("凭据格式无效，请检查是否包含空白或控制字符。".into()); }
                    let kind = match relay_mode.as_str() {
                        "newapi" => Provider::NewApi,
                        "oneapi" => Provider::OneApi,
                        "sub2api" => Provider::Sub2Api,
                        _ => Provider::RelayGeneral,
                    };
                    quota::api::Connect::start(kind, source, alias.clone(), raw_secret)
                }
                _ => return Err("不支持的中转认证方式。".into()),
            };
            self.quota.glass.begin(PendingSet { api: Some(pending), ..PendingSet::default() }, "正在验证凭据并读取额度，请稍候…");
            return Ok("正在验证凭据并读取额度…".into());
        }

        if !form_provider.api_key() {
            return Err("当前服务没有可用的 API Key 连接路径。".into());
        }
        if form_provider == Provider::RelayGeneral || form_provider.relay() {
            return Err("中转服务请选择“中转站”卡片。".into());
        }
        if !valid_token(&raw_secret, 8192) { return Err("凭据格式无效，请检查是否包含空白或控制字符。".into()); }
        let region = match form_provider {
            Provider::MiniMax | Provider::Glm => {
                if self.quota.glass.region == "global" { "global" } else { "cn" }
            }
            _ => "",
        };
        let pending = quota::api::Connect::start(form_provider, region.into(), alias, raw_secret);
        self.quota.glass.begin(PendingSet { api: Some(pending), ..PendingSet::default() }, "正在验证凭据并读取额度，请稍候…");
        Ok("正在验证凭据并读取额度…".into())
    }

    /// API 连接状态：只有配置与凭据提交成功才返回成功；旧凭据清理异常只作为成功结果上的附加警告。
    fn api_completion_status(result: Result<(), String>, cleanup: Result<(), String>) -> (&'static str, String) {
        const SAVED: &str = "已连接；额度数据以服务端返回为准。";
        match (result, cleanup) {
            (Ok(()), Ok(())) => ("ok", SAVED.into()),
            (Ok(()), Err(warning)) => ("ok", format!("{SAVED} 旧凭据清理未完成：{warning}")),
            (Err(error), Ok(())) => ("error", error),
            (Err(error), Err(warning)) => ("error", format!("{error}；另外，旧凭据清理未完成：{warning}")),
        }
    }

    /// 主线程轮询。只有仍打开的玻璃表单会接收回执并提交；关闭、取消、重置或切换
    /// Provider 都先 drop pending 并置取消标志，迟到结果只留在已断开的 channel 中。
    /// 新凭据已校验但尚未落盘时若写入失败：把先前持久化的候选配置恢复为原配置，并明确回报补偿结果。
    fn credential_rollback_warning(&self, previous: &quota::Config, error: String, cleanup: impl FnOnce() -> Result<(), String>) -> String {
        let mut message = error;
        match previous.save_checked() {
            Ok(()) => {
                message.push_str(" 已恢复原账号配置，新凭据未生效；请重试连接或检查系统凭据。");
                if let Err(warning) = cleanup() {
                    message.push_str(&format!(" 清理未生效的新凭据失败：{warning}"));
                }
            }
            Err(rollback) => {
                message.push_str(&format!(" 保存新凭据失败后，恢复原额度配置也失败：{rollback}。请重试或检查配置目录。"));
            }
        }
        message
    }

    pub fn glass_quota_poll(&mut self) {
        if !self.settings_open {
            if self.quota.glass.pending.is_any() || self.quota.glass.open || self.quota.glass.busy {
                self.glass_quota_abandon();
            }
            return;
        }
        if !self.quota.glass.open || !self.quota.glass.is_busy() { return; }
        let Some(outcome) = self.quota.glass.pending.poll() else { return; };
        self.quota.glass.finish();
        let target = self.quota.glass.target.clone();
        match outcome {
            Outcome::Api(result) => {
                let result = result.and_then(|validated| validated.finish()).and_then(|connected| {
                    let previous = self.quota.config.clone();
                    let outcome = self.quota.config.connect_api(&connected, target.as_deref())
                        .and_then(|id| self.quota.config.save_checked().map(|_| id));
                    match outcome {
                        Ok(id) => {
                            self.quota.rows.insert(id.clone(), Ok(connected.snapshot));
                            self.quota.stale.remove(&id);
                            self.quota.busy.remove(&id);
                            self.quota.save_snapshots();
                            self.quota.glass.target = None;
                            self.quota.glass.target_alias.clear();
                            self.pending.push(Cmd::QuotaConnected);
                            Ok(())
                        }
                        Err(error) => { self.quota.config = previous; Err(error) }
                    }
                });
                // connect_api 可能在配置写失败前已排队补偿；沿用现有的补偿清理流程。
                let cleanup = quota::api::cleanup_pending(&self.quota.config);
                // 清理失败只追加警告，不把已保存的成功结果改写为警告或错误状态。
                let (tone, message) = Self::api_completion_status(result, cleanup);
                if tone == "ok" {
                    self.quota.glass.set_ok(message);
                } else {
                    self.quota.glass.set_error(message);
                }
                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
            }
            Outcome::DeepSeek(result) => {
                let outcome = result.and_then(|validated| {
                    let new_slot = String::from(validated.candidate_slot());
                    let old = target.as_deref().and_then(|id| self.quota.config.accounts.iter().find(|a| a.id == id)).cloned();
                    if target.is_some() && old.is_none() {
                        return Err("原账号已不存在，请刷新列表后重试。".into());
                    }
                    if let Some(old) = old.as_ref() {
                        if old.provider != Provider::DeepSeek { return Err("重连时不能更改服务类型。".into()); }
                        if old.slot.as_deref() != Some(new_slot.as_str())
                            && self.quota.config.accounts.iter().any(|a| a.slot.as_deref() == Some(new_slot.as_str()))
                        {
                            return Err("这把 API Key 已连接到另一个账号".into());
                        }
                    }
                    let fresh = !self.quota.config.accounts.iter().any(|a| a.slot.as_deref() == Some(new_slot.as_str()));
                    let connected = match validated.finish() {
                        Ok(connected) => connected,
                        Err(error) => {
                            // finish 报错时新槽位可能已经写入；只在它是本次独立新槽位时清理，
                            // 原有账号的槽位（包括旧账号）绝不删除。
                            if fresh { quota::deepseek::forget_slot(&new_slot); }
                            return Err(error);
                        }
                    };
                    let previous = self.quota.config.clone();
                    let mut candidate = previous.clone();
                    let saved = if let Some(id) = target.as_deref() {
                        candidate.reconnect_deepseek(id, connected.slot.clone(), connected.label.clone())
                    } else {
                        Ok(candidate.connect_deepseek(connected.slot.clone(), connected.label.clone()))
                    }.and_then(|id| candidate.save_checked().map(|_| id));
                    match saved {
                        Ok(id) => {
                            self.quota.config = candidate;
                            if let Some(old) = old.as_ref() {
                                if old.slot.as_deref() != Some(connected.slot.as_str())
                                    && !self.quota.config.accounts.iter().any(|a| a.slot.as_deref() == old.slot.as_deref())
                                {
                                    quota::deepseek::forget(old);
                                }
                            }
                            self.quota.rows.insert(id.clone(), Ok(connected.snapshot));
                            self.quota.stale.remove(&id);
                            self.quota.busy.remove(&id);
                            self.quota.save_snapshots();
                            self.quota.glass.target = None;
                            self.quota.glass.target_alias.clear();
                            self.quota.glass.set_ok("DeepSeek 已连接。");
                            self.quota.note = "DeepSeek 已连接。".into();
                            self.pending.push(Cmd::QuotaConnected);
                            Ok(())
                        }
                        Err(error) => {
                            // finish 成功只说明新槽位可能已被本次写入。仅当该槽位在
                            // 写入前没有被任何账号引用时，才清理这个新槽位；绝不碰旧槽位。
                            if fresh { quota::deepseek::forget_slot(&new_slot); }
                            self.quota.config = previous;
                            Err(error)
                        }
                    }
                });
                if let Err(error) = outcome {
                    self.quota.glass.set_error(error.clone());
                    self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                }
            }
            Outcome::WorkBuddy(result) => {
                self.quota.glass.clear_secrets();
                match result {
                    Err(error) => { self.quota.glass.set_error(error.clone()); self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into()); }
                    Ok(validated) => {
                        let new_slot = String::from(validated.candidate_slot());
                        let fresh = !self.quota.config.accounts.iter().any(|a| a.slot.as_deref() == Some(new_slot.as_str()));
                        let old = target.as_deref().and_then(|id| self.quota.config.accounts.iter().find(|a| a.id == id)).cloned();
                        let invalid = if target.is_some() && old.is_none() {
                            Some("原账号已不存在，请刷新列表后重试。")
                        } else if old.as_ref().is_some_and(|a| a.provider != Provider::WorkBuddy) {
                            Some("重连时不能更改服务类型。")
                        } else if old.as_ref().is_some_and(|a| a.slot.as_deref() != Some(new_slot.as_str())) {
                            Some("当前登录的 WorkBuddy 账号与原账号不一致，请使用原账号登录或新增账号。")
                        } else { None };
                        if let Some(error) = invalid {
                            self.quota.glass.set_error(error);
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            return;
                        }
                        let previous = self.quota.config.clone();
                        let mut candidate = previous.clone();
                        let id = if let Some(old) = old.as_ref() {
                            let Some(account) = candidate.accounts.iter_mut().find(|a| a.id == old.id && a.provider == Provider::WorkBuddy) else {
                                self.quota.glass.set_error("原账号已移除，请重新添加账号。");
                                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                                return;
                            };
                            account.slot = Some(new_slot.clone());
                            account.source = PathBuf::new();
                            if !validated.candidate_label().trim().is_empty() { account.alias = String::from(validated.candidate_label()); }
                            let id = account.id.clone();
                            candidate.selected = id.clone();
                            id
                        } else {
                            candidate.connect_workbuddy(new_slot.clone(), String::from(validated.candidate_label()))
                        };
                        if let Err(error) = candidate.save_checked() {
                            self.quota.glass.set_error(error);
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            return;
                        }
                        match validated.finish() {
                            Err(error) => {
                                let message = self.credential_rollback_warning(&previous, error, || if fresh {
                                    quota::workbuddy::cleanup_failed_slot(&new_slot)
                                } else { Ok(()) });
                                self.quota.glass.set_error(message);
                                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            }
                            Ok(connected) => {
                                self.quota.config = candidate;
                                self.quota.rows.insert(id.clone(), Ok(connected.snapshot));
                                self.quota.stale.remove(&id);
                                self.quota.busy.remove(&id);
                                self.quota.save_snapshots();
                                self.quota.glass.target = None;
                                self.quota.glass.target_alias.clear();
                                self.quota.glass.set_ok("WorkBuddy 已连接。");
                                self.quota.note = "WorkBuddy 已连接。".into();
                                self.pending.push(Cmd::QuotaConnected);
                            }
                        }
                    }
                }
            }
            Outcome::Grok(result) => {
                self.quota.glass.clear_secrets();
                match result {
                    Err(error) => { self.quota.glass.set_error(error.clone()); self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into()); }
                    Ok(validated) => {
                        let new_slot = String::from(validated.candidate_slot());
                        let fresh = !self.quota.config.accounts.iter().any(|a| a.slot.as_deref() == Some(new_slot.as_str()));
                        let old = target.as_deref().and_then(|id| self.quota.config.accounts.iter().find(|a| a.id == id)).cloned();
                        let invalid = if target.is_some() && old.is_none() {
                            Some("原账号已不存在，请刷新列表后重试。")
                        } else if old.as_ref().is_some_and(|a| a.provider != Provider::GrokBot) {
                            Some("重连时不能更改服务类型。")
                        } else if old.as_ref().is_some_and(|a| a.slot.as_deref() != Some(new_slot.as_str())) {
                            Some("登录的 Grok 账号与原账号不一致，请使用原账号登录或新增账号。")
                        } else { None };
                        if let Some(error) = invalid {
                            self.quota.glass.set_error(error);
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            return;
                        }
                        let previous = self.quota.config.clone();
                        let mut candidate = previous.clone();
                        let id = if let Some(old) = old.as_ref() {
                            let Some(account) = candidate.accounts.iter_mut().find(|a| a.id == old.id && a.provider == Provider::GrokBot) else {
                                self.quota.glass.set_error("原账号已移除，请重新添加账号。");
                                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                                return;
                            };
                            account.slot = Some(new_slot.clone());
                            account.source = PathBuf::new();
                            if !validated.candidate_label().trim().is_empty() { account.alias = String::from(validated.candidate_label()); }
                            let id = account.id.clone();
                            candidate.selected = id.clone();
                            id
                        } else {
                            candidate.connect_grok(new_slot.clone(), String::from(validated.candidate_label()));
                            candidate.selected.clone()
                        };
                        if let Err(error) = candidate.save_checked() {
                            self.quota.glass.set_error(error);
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            return;
                        }
                        match validated.finish() {
                            Err(error) => {
                                let message = self.credential_rollback_warning(&previous, error, || if fresh {
                                    quota::grok::cleanup_failed_slot(&new_slot)
                                } else { Ok(()) });
                                self.quota.glass.set_error(message);
                                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            }
                            Ok(_connected) => {
                                self.quota.config = candidate;
                                self.quota.rows.remove(&id);
                                self.quota.stale.remove(&id);
                                self.quota.busy.remove(&id);
                                self.quota.save_snapshots();
                                self.quota.glass.target = None;
                                self.quota.glass.target_alias.clear();
                                self.quota.glass.set_ok("Grok Bot 已连接。");
                                self.quota.note = "Grok Bot 已连接。".into();
                                self.pending.push(Cmd::QuotaConnected);
                            }
                        }
                    }
                }
            }
            Outcome::Gemini(result) => {
                self.quota.glass.clear_secrets();
                match result {
                    Err(error) => { self.quota.glass.set_error(error.clone()); self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into()); }
                    Ok(connected) => {
                        let new_slot = connected.slot.clone();
                        let fresh = !self.quota.config.accounts.iter().any(|a| a.slot.as_deref() == Some(new_slot.as_str()));
                        let old = target.as_deref().and_then(|id| self.quota.config.accounts.iter().find(|a| a.id == id)).cloned();
                        let invalid = if target.is_some() && old.is_none() {
                            Some("原账号已不存在，请刷新列表后重试。")
                        } else if old.as_ref().is_some_and(|a| a.provider != Provider::Gemini) {
                            Some("重连时不能更改服务类型。")
                        } else if old.as_ref().is_some_and(|a| a.slot.as_deref() != Some(new_slot.as_str())) {
                            Some("当前浏览器是另一个 Google 账号，请切回原账号后重新连接。")
                        } else { None };
                        if let Some(error) = invalid {
                            self.quota.glass.set_error(error);
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            return;
                        }
                        let previous = self.quota.config.clone();
                        let mut candidate = previous.clone();
                        let id = if let Some(old) = old.as_ref() {
                            let Some(index) = candidate.accounts.iter().position(|a| a.id == old.id && a.provider == Provider::Gemini) else {
                                self.quota.glass.set_error("原账号已移除，请重新添加账号。");
                                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                                return;
                            };
                            candidate.accounts[index].slot = Some(new_slot.clone());
                            candidate.accounts[index].source = PathBuf::new();
                            if !connected.label.trim().is_empty() { candidate.accounts[index].alias = connected.label.clone(); }
                            let id = candidate.accounts[index].id.clone();
                            candidate.selected = id.clone();
                            id
                        } else {
                            candidate.connect_gemini(new_slot.clone(), connected.label.clone())
                        };
                        if let Err(error) = candidate.save_checked() {
                            self.quota.glass.set_error(error);
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            return;
                        }
                        match connected.finish() {
                            Err(error) => {
                                let message = self.credential_rollback_warning(&previous, error, || if fresh {
                                    quota::gemini::cleanup_failed_slot(&new_slot)
                                } else { Ok(()) });
                                self.quota.glass.set_error(message);
                                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            }
                            Ok(connected) => {
                                self.quota.config = candidate;
                                self.quota.rows.insert(id.clone(), Ok(connected.snapshot));
                                self.quota.stale.remove(&id);
                                self.quota.busy.remove(&id);
                                self.quota.save_snapshots();
                                self.quota.glass.target = None;
                                self.quota.glass.target_alias.clear();
                                self.quota.glass.set_ok("Gemini 已连接。");
                                self.quota.note = "Gemini 已连接。".into();
                                self.pending.push(Cmd::QuotaConnected);
                            }
                        }
                    }
                }
            }
            Outcome::Doubao(result) => {
                self.quota.glass.clear_secrets();
                let previous = self.quota.config.clone();
                match result {
                    Err(error) => {
                        self.quota.config = previous;
                        self.quota.glass.set_error(error.clone());
                        self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                    }
                    Ok(validated) => match validated.finish(&mut self.quota.config, target.as_deref()) {
                        Ok(connected) => {
                            let id = connected.id.clone();
                            self.quota.rows.insert(id.clone(), Ok(connected.snapshot));
                            self.quota.stale.remove(&id);
                            self.quota.busy.remove(&id);
                            self.quota.save_snapshots();
                            self.quota.glass.target = None;
                            self.quota.glass.target_alias.clear();
                            let message = if let Some(error) = connected.cleanup_error {
                                format!("豆包已连接；{error}")
                            } else { "豆包已连接。".into() };
                            self.quota.glass.set_ok(message);
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "豆包已连接。".into());
                            self.pending.push(Cmd::QuotaConnected);
                        }
                        Err(error) => {
                            self.quota.config = previous;
                            self.quota.glass.set_error(error.clone());
                            self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                        }
                    },
                }
            }
            Outcome::Kiro(result) => {
                self.quota.glass.clear_secrets();
                let previous = self.quota.config.clone();
                match result {
                    Err(error) => { self.quota.glass.set_error(error.clone()); self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into()); }
                    Ok(connected) => {
                        let target_account = target.as_deref().and_then(|id| previous.accounts.iter().find(|a| a.id == id)).cloned();
                        if target.is_some() && target_account.is_none() {
                            self.quota.glass.set_error("原账号已不存在，请刷新列表后重试。");
                            return;
                        }
                        let mut candidate = previous.clone();
                        let saved = quota::kiro::apply_connection(&mut candidate, target_account.as_ref(), &connected)
                            .and_then(|id| candidate.save_checked().map(|_| id));
                        match saved {
                            Ok(id) => {
                                self.quota.config = candidate;
                                self.quota.rows.insert(id.clone(), Ok(connected.snapshot));
                                self.quota.stale.remove(&id);
                                self.quota.busy.remove(&id);
                                self.quota.save_snapshots();
                                self.quota.glass.target = None;
                                self.quota.glass.target_alias.clear();
                                self.quota.glass.set_ok("Kiro 已连接，用户身份已核验。");
                                self.quota.note = "Kiro 已连接，用户身份已核验。".into();
                                self.pending.push(Cmd::QuotaConnected);
                            }
                            Err(error) => {
                                self.quota.glass.set_error(error.clone());
                                self.quota.note = self.quota.glass.status.clone().unwrap_or_else(|| "连接失败。".into());
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_cleanup_warning_never_overwrites_saved_success_status() {
        let (tone, message) = App::api_completion_status(Ok(()), Err("旧槽位暂不可删除".into()));
        assert_eq!(tone, "ok");
        assert!(message.contains("已连接"), "{message}");
        assert!(message.contains("旧凭据清理未完成"), "{message}");
        assert!(message.contains("旧槽位暂不可删除"), "{message}");
        assert_eq!(App::api_completion_status(Ok(()), Ok(())), ("ok", "已连接；额度数据以服务端返回为准。".to_string()));
    }

    #[test]
    fn api_failure_and_cleanup_warning_both_remain_visible() {
        let (tone, message) = App::api_completion_status(Err("无法保存额度配置".into()), Err("旧槽位暂不可删除".into()));
        assert_eq!(tone, "error");
        assert!(message.contains("无法保存额度配置"), "{message}");
        assert!(message.contains("旧凭据清理未完成"), "{message}");
    }
}
