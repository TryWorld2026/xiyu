//! 「通用」设置页的玻璃描述与宿主内动作。
//!
//! 页面仅把真实的 `Settings` / `App` 状态投影成 schema；同步偏好通过 `apply_patch`
//! 校验后写回，业务动作通过 `apply_action` 执行。自动避让的候选应用由本模块在
//! 后台线程读取并在宿主轮询，选择结果只在用户确认后写入设置。
use std::time::{Duration, Instant};

use eframe::egui;
use serde_json::{json, Value};

use crate::app::{App, Cmd};
use crate::avoidance;
use crate::locale::{self, Language};
use crate::model::{AutostartState, ExpandSpeed, ResidentDate, Settings};

const PICKER_QUERY_MAX: usize = 120;
/// 开机启动命令交给宿主后，等待注册表投影稳定的上限。
#[cfg(windows)]
const AUTOSTART_SETTLE_TIMEOUT: Duration = Duration::from_secs(2);

/// 自动避让选择器的宿主侧临时状态；不持久化，也不写入 `App`。
#[derive(Default)]
struct PickerState {
    active: bool,
    loading: bool,
    entries: Vec<avoidance::Candidate>,
    query: String,
    selected: Vec<String>,
    error: Option<String>,
    rx: Option<std::sync::mpsc::Receiver<Result<Vec<avoidance::Candidate>, String>>>,
}

impl PickerState {
    fn close(&mut self) {
        self.active = false;
        self.loading = false;
        self.entries.clear();
        self.query.clear();
        self.selected.clear();
        self.error = None;
        // 丢弃接收端，后台线程的结果不会在关闭后进入界面。
        self.rx = None;
    }

    /// 收割一次后台结果。返回是否真的收到了候选列表或错误。
    fn poll_results(&mut self) -> bool {
        let Some(rx) = self.rx.as_ref() else {
            self.loading = false;
            return false;
        };
        match rx.try_recv() {
            Ok(result) => {
                self.rx = None;
                self.loading = false;
                match result {
                    Ok(entries) => self.entries = entries,
                    Err(error) => self.error = Some(error),
                }
                true
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                self.loading = false;
                self.error = Some("无法读取应用列表，请刷新重试。".into());
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
        }
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        if self.loading {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.rx = Some(rx);
        self.loading = true;
        self.error = None;
        self.entries.clear();
        self.selected.clear();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            #[cfg(windows)]
            let result = crate::system::avoidance_windows();
            #[cfg(not(windows))]
            let result = Err("应用选择仅支持 Windows。".to_string());
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
}

/// MCP 操作后的页内反馈；不包含配置内容或任何凭据。
#[cfg(windows)]
#[derive(Default)]
struct McpState {
    feedback: Option<(String, &'static str)>,
}

#[cfg(windows)]
struct McpClientSpec {
    id: &'static str,
    label: &'static str,
    codex: bool,
    instruction: &'static str,
}

#[cfg(windows)]
const MCP_CLIENTS: [McpClientSpec; 4] = [
    McpClientSpec {
        id: "workbuddy",
        label: "WorkBuddy",
        codex: false,
        instruction: "在 WorkBuddy 的「插件 → MCP 服务器 → 配置 MCP」中添加汐屿。",
    },
    McpClientSpec {
        id: "qoder",
        label: "Qoder",
        codex: false,
        instruction: "在 Qoder IDE 的「设置 → MCP → 我的服务」中添加汐屿。",
    },
    McpClientSpec {
        id: "codex",
        label: "Codex",
        codex: true,
        instruction: "将配置加入 Codex 的 config.toml。",
    },
    McpClientSpec {
        id: "generic",
        label: "通用 JSON",
        codex: false,
        instruction: "将配置加入本机客户端的 MCP 设置。",
    },
];

#[cfg(windows)]
fn find_client(id: &str) -> Option<&'static McpClientSpec> {
    MCP_CLIENTS.iter().find(|client| client.id == id)
}

#[cfg(windows)]
struct PendingAutostart {
    desired: bool,
    requested_at: Instant,
}

#[cfg(windows)]
struct AutostartFeedback {
    text: String,
    tone: &'static str,
    at_status: AutostartState,
}

#[cfg(windows)]
#[derive(Default)]
struct AutostartFlow {
    status: Option<AutostartState>,
    pending: Option<PendingAutostart>,
    feedback: Option<AutostartFeedback>,
}

#[cfg(windows)]
impl AutostartFlow {
    fn current(&mut self) -> AutostartState {
        let status = crate::tray::autostart_status();
        self.status = Some(status);
        status
    }

    /// 读取真实注册表投影，并在命令得到反映后收尾。超时只表示没有观察到
    /// 预期状态，不能据此宣称命令失败；保留真实状态并提示用户重试。
    fn observe(&mut self, status: AutostartState, now: Instant, ctx: Option<&egui::Context>) -> bool {
        let before = self.signature();
        self.status = Some(status);
        if let Some(pending) = self.pending.as_ref() {
            let settled = match (pending.desired, status) {
                (true, AutostartState::On) => Some((
                    "已设为开机启动。".to_string(),
                    "ok",
                )),
                (true, AutostartState::DisabledByWindows) => Some((
                    "Windows 已禁用此启动项，请在系统「启动应用」中启用汐屿。".to_string(),
                    "warn",
                )),
                (false, AutostartState::Off) => Some((
                    "已取消开机启动。".to_string(),
                    "ok",
                )),
                _ if now.saturating_duration_since(pending.requested_at) >= AUTOSTART_SETTLE_TIMEOUT => {
                    Some((
                        "开机启动设置尚未生效，请检查 Windows 启动项或权限后重试。".to_string(),
                        "danger",
                    ))
                }
                _ => None,
            };
            if let Some((text, tone)) = settled {
                self.pending = None;
                self.feedback = Some(AutostartFeedback { text, tone, at_status: status });
            }
        } else if let Some(feedback) = self.feedback.as_ref() {
            // 外部（任务管理器 / 系统设置）改变状态后，旧反馈不再适用。
            if feedback.at_status != status {
                self.feedback = None;
            }
        }
        let changed = self.signature() != before;
        if let Some(ctx) = ctx {
            if self.pending.is_some() {
                ctx.request_repaint_after(Duration::from_millis(120));
            } else if changed {
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
        }
        changed
    }

    fn signature(&self) -> (Option<AutostartState>, bool, Option<(String, &'static str)>) {
        (
            self.status,
            self.pending.is_some(),
            self.feedback.as_ref().map(|feedback| (feedback.text.clone(), feedback.tone)),
        )
    }

    fn queue(&mut self, app: &mut App, desired: bool, ctx: &egui::Context) -> Result<bool, String> {
        if self.pending.is_some() {
            return Err("开机启动设置正在应用，请稍候。".into());
        }
        let status = self.current();
        if desired == (status == AutostartState::On) && status != AutostartState::DisabledByWindows {
            return Ok(false);
        }
        self.pending = Some(PendingAutostart { desired, requested_at: Instant::now() });
        self.feedback = None;
        // 由 Shell 的命令循环执行注册表修改并给出系统提示；本模块只投影真实状态。
        app.pending.push(Cmd::SetAutostart(desired));
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        Ok(false)
    }
}

/// 「通用」页的宿主侧临时状态。调用方保存在玻璃设置状态中，随面板关闭而清理。
#[derive(Default)]
pub struct GeneralState {
    picker: PickerState,
    restart_requested: bool,
    #[cfg(windows)]
    autostart: AutostartFlow,
    #[cfg(windows)]
    mcp: McpState,
}

impl GeneralState {
    fn picker_is_busy(&self) -> bool {
        self.picker.loading
    }
}

/// 关闭设置面板时调用：终止自动避让选择器的展示并丢弃尚未送达的结果。
pub fn close(app: &mut App, state: &mut GeneralState) {
    let _ = app;
    state.picker.close();
    state.restart_requested = false;
}

/// 每帧调用一次：收割自动避让候选列表并推进开机启动状态投影。
/// 返回 true 表示页面快照可能已变化，或仍有需要继续轮询的后台工作。
pub fn poll(app: &App, state: &mut GeneralState, ctx: &egui::Context) -> bool {
    let _ = app;
    let mut refresh = state.picker.poll_results();
    let mut working = state.picker.loading && state.picker.active;
    #[cfg(windows)]
    {
        let status = crate::tray::autostart_status();
        if state.autostart.observe(status, Instant::now(), Some(ctx)) {
            refresh = true;
            working = true;
        }
        if state.autostart.pending.is_some() {
            refresh = true;
            working = true;
        }
    }
    refresh || working
}

fn bool_value(value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| "这个开关只接受布尔值。".to_string())
}

fn text_value<'a>(value: &'a Value, message: &str) -> Result<&'a str, String> {
    value.as_str().ok_or_else(|| message.to_string())
}

fn switch(key: &str, label: &str, desc: &str, value: bool, disabled: bool) -> Value {
    json!({
        "kind": "switch",
        "key": key,
        "label": label,
        "desc": desc,
        "value": value,
        "disabled": disabled,
    })
}

fn note(tone: &str, text: impl Into<String>) -> Value {
    json!({"kind": "note", "tone": tone, "text": text.into()})
}

#[cfg(windows)]
fn material_capture_forced(app: &App) -> bool {
    #[cfg(feature = "sdk-material")]
    {
        app.material_capture_forced
    }
    #[cfg(not(feature = "sdk-material"))]
    {
        let _ = app;
        false
    }
}

#[cfg(windows)]
fn capture_supported() -> bool {
    crate::native::Window::capture_exclusion_supported()
}

/// 渲染兼容偏好是否仍在等待重启。与经典设置保持同一判定：玻璃透镜材质由
/// 材质运行时切换后端，不提示重启；其余皮肤按偏好与本次运行后端比较。
fn render_restart_needed(app: &App) -> bool {
    let needed = app.settings.render_compat != app.render_compat_running;
    #[cfg(all(windows, feature = "sdk-js", feature = "sdk-material"))]
    {
        needed && app.effective_skin() != crate::model::Skin::GlassLens
    }
    #[cfg(not(all(windows, feature = "sdk-js", feature = "sdk-material")))]
    {
        needed
    }
}

fn picker_reason(candidate: &avoidance::Candidate, settings: &Settings) -> Option<&'static str> {
    if settings.avoid_browsers && candidate.browser {
        Some("浏览器规则已覆盖")
    } else if avoidance::contains_app(&settings.avoid_apps, &candidate.path) {
        Some("已添加")
    } else {
        None
    }
}

fn filter_control(raw: &str) -> String {
    raw.chars()
        .filter(|ch| !ch.is_control())
        .take(PICKER_QUERY_MAX)
        .collect()
}

/// 搜索只去除首尾空白并做不区分大小写的子串匹配；不把查询解释为路径或通配符。
fn matches_query(candidate: &avoidance::Candidate, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    candidate.name.to_lowercase().contains(&query)
        || candidate.title.to_lowercase().contains(&query)
        || candidate.path.to_lowercase().contains(&query)
}

fn candidate_title(candidate: &avoidance::Candidate) -> String {
    if !candidate.name.trim().is_empty() {
        candidate.name.clone()
    } else if !candidate.title.trim().is_empty() {
        candidate.title.clone()
    } else {
        candidate.path.clone()
    }
}

fn candidate_subtitle(candidate: &avoidance::Candidate) -> String {
    let name = candidate.name.trim();
    let title = candidate.title.trim();
    if !title.is_empty() && title != name {
        format!("{}\n{}", candidate.path, title)
    } else {
        candidate.path.clone()
    }
}

fn jianying_install_root(path: &str) -> Option<&str> {
    let (dir, exe) = path.rsplit_once(['\\', '/'])?;
    if !exe.eq_ignore_ascii_case("JianyingPro.exe") {
        return None;
    }
    if let Some((root, folder)) = dir.rsplit_once(['\\', '/']) {
        let mut parts = folder.split('.');
        if matches!(parts.clone().count(), 3 | 4)
            && parts.all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        {
            return Some(root);
        }
    }
    Some(dir)
}

/// 与旧版自动避让保存路径保持同一规则：剪映启动程序存入安装目录，升级后图标仍可复用。
fn stored_app_path(path: &str) -> String {
    if let Some(root) = jianying_install_root(path) {
        let launcher = format!("{root}{}JianyingPro.exe", std::path::MAIN_SEPARATOR);
        if std::path::Path::new(&launcher).is_file() {
            return launcher;
        }
    }
    path.to_string()
}

fn eligible_for_add(settings: &Settings, picker: &PickerState) -> usize {
    let mut stored_paths: Vec<String> = Vec::new();
    for path in &picker.selected {
        let Some(candidate) = picker.entries.iter().find(|candidate| &candidate.path == path) else {
            continue;
        };
        if picker_reason(candidate, settings).is_some() {
            continue;
        }
        let stored = stored_app_path(&candidate.path);
        if stored_paths.iter().any(|saved| avoidance::same_app(saved, &stored)) {
            continue;
        }
        stored_paths.push(stored);
    }
    stored_paths.len()
}

fn push_picker_items(
    settings: &Settings,
    picker: &PickerState,
    items: &mut Vec<Value>,
) {
    if let Some(error) = picker.error.as_deref() {
        items.push(note("danger", error));
    } else if picker.loading {
        items.push(note("muted", "正在读取当前运行的应用…"));
    } else {
        items.push(note(
            "muted",
            "选择需要避让的应用，可多选，也可先搜索再选择。已登记或由浏览器规则覆盖的应用不会重复添加。",
        ));
    }

    items.push(json!({
        "kind": "text",
        "key": "general.avoid_picker.query",
        "label": "搜索运行中的应用",
        "desc": "按应用名称、窗口标题或路径筛选；留空显示全部。",
        "value": picker.query,
        "placeholder": "输入应用名称或路径",
        "max_length": PICKER_QUERY_MAX,
        "disabled": picker.loading,
    }));

    let query = picker.query.trim().to_lowercase();
    let mut rows = Vec::new();
    for (index, candidate) in picker.entries.iter().enumerate() {
        if !matches_query(candidate, &query) {
            continue;
        }
        let covered = picker_reason(candidate, settings);
        let selected = picker.selected.iter().any(|path| path == &candidate.path);
        let mut row = json!({
            "id": format!("candidate-{index}"),
            "title": candidate_title(candidate),
            "subtitle": candidate_subtitle(candidate),
        });
        if let Some(reason) = covered {
            row["meta"] = json!(reason);
            row["active"] = json!(false);
        } else if selected {
            row["meta"] = json!("已选择");
            row["active"] = json!(true);
            row["actions"] = json!([{
                "action": "general.avoid_picker.toggle",
                "value": candidate.path,
                "label": "取消选择",
            }]);
        } else {
            row["meta"] = json!("运行中");
            row["active"] = json!(false);
            row["actions"] = json!([{
                "action": "general.avoid_picker.toggle",
                "value": candidate.path,
                "label": "选择",
                "tone": "primary",
            }]);
        }
        rows.push(row);
    }

    let empty = if picker.loading {
        "正在读取当前运行的应用…"
    } else if picker.error.is_some() {
        "读取失败，请刷新重试。"
    } else if picker.entries.is_empty() {
        "没有找到正在运行的应用。"
    } else {
        "没有匹配的应用，试试更短的关键词。"
    };
    items.push(json!({
        "kind": "list",
        "key": "general.avoid_picker.apps",
        "label": "运行中的应用",
        "rows": rows,
        "empty": empty,
    }));

    let eligible = eligible_for_add(settings, picker);
    let mut confirm_action = json!({
        "action": "general.avoid_picker.confirm",
        "label": "确认添加",
        "tone": "primary",
        "disabled": eligible == 0 || picker.loading,
    });
    if eligible > 0 && !picker.loading {
        confirm_action["success"] = json!(format!("已添加 {eligible} 个自动避让应用"));
    }
    let mut refresh_action = json!({
        "action": "general.avoid_picker.refresh",
        "label": "刷新",
        "disabled": picker.loading,
    });
    if picker.loading {
        refresh_action["busy"] = json!(true);
    }
    items.push(json!({
        "kind": "list",
        "key": "general.avoid_picker.controls",
        "label": "选择操作",
        "rows": [
            {
                "id": "confirm",
                "title": format!("确认添加（{eligible}）"),
                "subtitle": format!("已选择 {} 项，其中 {} 项可添加。确认后才会写入自定义应用列表。", picker.selected.len(), eligible),
                "meta": if eligible == 0 { "暂无可添加" } else { "可添加" },
                "actions": [confirm_action],
            },
            {
                "id": "refresh",
                "title": "刷新运行中应用",
                "subtitle": "重新读取当前运行的应用，并清空已选择和搜索内容。",
                "actions": [refresh_action],
            },
            {
                "id": "cancel",
                "title": "关闭应用选择器",
                "subtitle": "不会添加任何应用。",
                "actions": [{
                    "action": "general.avoid_picker.cancel",
                    "label": "取消",
                }],
            },
        ],
    }));
}

fn time_section(settings: &Settings) -> Value {
    let clock_period = match settings.clock_period {
        1 => "brief",
        2 => "detailed",
        _ => "hidden",
    };
    let resident_date = match settings.resident_date {
        ResidentDate::Off => "off",
        ResidentDate::Gregorian => "gregorian",
        ResidentDate::LunarOnly => "lunar-only",
        ResidentDate::Lunar => "lunar",
    };
    let mut items = vec![
        json!({
            "kind": "segmented",
            "key": "general.language",
            "label": "界面语言",
            "desc": "切换后立即生效并重绘根窗口，同时保存为下次启动的语言。",
            "value": match settings.language { Language::Chinese => "zh-CN", Language::English => "en" },
            "options": [
                {"value": "zh-CN", "label": "简体中文"},
                {"value": "en", "label": "English"},
            ],
        }),
        switch(
            "general.clock_12h",
            "12 小时制",
            "使用 12 小时制显示岛上的时间。",
            settings.clock_12h,
            false,
        ),
        json!({
            "kind": "segmented",
            "key": "general.clock_period",
            "label": "上午 / 下午显示",
            "desc": "选择 12 小时制下时段文字的出现方式。",
            "value": clock_period,
            "options": [
                {"value": "hidden", "label": "隐藏"},
                {"value": "brief", "label": "上午 / 下午"},
                {"value": "detailed", "label": "详细时段"},
            ],
        }),
        switch(
            "general.clock_seconds",
            "显示秒数",
            "时间显示为 14:32:08。",
            settings.clock_seconds,
            false,
        ),
        json!({
            "kind": "segmented",
            "key": "general.resident_date",
            "label": "日期常驻",
            "desc": "选择收起时日期在岛上的常驻方式。",
            "value": resident_date,
            "options": [
                {"value": "off", "label": "关闭"},
                {"value": "lunar-only", "label": "仅农历"},
                {"value": "gregorian", "label": "仅公历"},
                {"value": "lunar", "label": "公历＋农历"},
            ],
        }),
    ];
    if settings.clock_period == 2 {
        items.push(note("muted", "详细时段：凌晨、上午、中午、下午、傍晚、晚上。"));
    }
    json!({
        "id": "general-time",
        "title": "语言与时间",
        "items": items,
    })
}

#[cfg(windows)]
fn autostart_items(app: &App, state: &mut GeneralState, items: &mut Vec<Value>) {
    let status = crate::tray::autostart_status();
    state.autostart.observe(status, Instant::now(), None);
    let status = state.autostart.status.unwrap_or(AutostartState::Off);
    let pending = state.autostart.pending.is_some();
    let (label, desc) = match status {
        AutostartState::On => (
            "开机启动",
            "已登记为开机启动，随 Windows 登录自动运行。",
        ),
        AutostartState::DisabledByWindows => (
            "开机启动",
            "Windows 已禁用此启动项。打开开关后，请在系统「启动应用」中启用汐屿。",
        ),
        AutostartState::Off => (
            "开机启动",
            "登录 Windows 后自动启动汐屿；状态以系统实际登记为准。",
        ),
    };
    items.push(switch(
        "general.autostart",
        label,
        desc,
        status == AutostartState::On,
        pending,
    ));
    if pending {
        items.push(note("muted", "正在应用开机启动设置…"));
    }
    if let Some(feedback) = state.autostart.feedback.as_ref() {
        if state.autostart.pending.is_none() && feedback.at_status == status {
            items.push(note(feedback.tone, feedback.text.clone()));
        }
    }
    // App 仅用于保持与其它分支一致的调用约定；状态全部来自 tray / AutostartFlow。
    let _ = app;
}

#[cfg(windows)]
fn mcp_items(app: &App, state: &mut GeneralState) -> Vec<Value> {
    let mcp = app.settings.mcp;
    let enabled = mcp.enabled();
    let enabled_tools = [
        (mcp.todo_write, "待办"),
        (mcp.calendar_read, "日程"),
        (mcp.focus_control, "专注"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect::<Vec<_>>()
    .join("、");
    let mut items = Vec::new();
    items.push(json!({
        "kind": "stats",
        "items": [
            {
                "label": "服务状态",
                "value": if enabled { "已启用" } else { "未启用" },
                "tone": if enabled { "ok" } else { "muted" },
                "detail": if enabled {
                    format!("已授权：{enabled_tools}。关闭全部权限会停用服务。")
                } else {
                    "启用并复制任一客户端配置后，本机 MCP 服务开始工作。".to_string()
                },
            },
            {
                "label": "工具权限",
                "value": format!("{}/3", [mcp.todo_write, mcp.calendar_read, mcp.focus_control].into_iter().filter(|on| *on).count()),
                "tone": "muted",
                "detail": "只开放下方勾选的能力，不读取其它模块数据。",
            },
        ],
    }));
    if let Some((text, tone)) = state.mcp.feedback.as_ref() {
        items.push(note(tone, text.clone()));
    }

    for client in MCP_CLIENTS.iter() {
        items.push(json!({
            "kind": "text",
            "key": format!("general.mcp.preview.{}", client.id),
            "label": format!("{} 配置预览", client.label),
            "desc": client.instruction,
            "value": crate::mcp::client_config(client.codex).trim_end(),
            "textarea": true,
            "disabled": true,
        }));
    }

    let mut rows = Vec::new();
    for client in MCP_CLIENTS.iter() {
        let actions = if enabled {
            json!([
                {
                    "action": "general.mcp.copy",
                    "value": client.id,
                    "label": "复制",
                    "tone": "primary",
                },
                {
                    "action": "general.mcp.disable",
                    "value": client.id,
                    "label": "停用服务",
                    "tone": "danger",
                },
            ])
        } else {
            json!([
                {
                    "action": "general.mcp.enable_copy",
                    "value": client.id,
                    "label": "启用并复制",
                    "tone": "primary",
                },
            ])
        };
        rows.push(json!({
            "id": format!("mcp-{}", client.id),
            "title": client.label,
            "subtitle": client.instruction,
            "meta": if enabled { "服务已启用" } else { "服务未启用" },
            "tone": if enabled { "ok" } else { "muted" },
            "actions": actions,
        }));
    }
    items.push(json!({
        "kind": "list",
        "key": "general.mcp.clients",
        "label": "客户端配置",
        "desc": "启用并复制会开启全部工具权限，并把对应配置复制到剪贴板；复制仅复制配置，不改变权限；停用服务会清空全部工具权限。",
        "rows": rows,
        "empty": "没有可用的客户端配置。",
    }));

    items.push(switch(
        "general.mcp.todo_write",
        "添加待办和提醒",
        "允许 AI 客户端通过 MCP 添加待办与提醒。",
        mcp.todo_write,
        !enabled,
    ));
    items.push(switch(
        "general.mcp.calendar_read",
        "查询日程",
        "允许 AI 客户端通过 MCP 读取本地缓存的日程。",
        mcp.calendar_read,
        !enabled,
    ));
    items.push(switch(
        "general.mcp.focus_control",
        "控制专注计时",
        "允许 AI 客户端通过 MCP 查询、开始、暂停或重置专注计时。",
        mcp.focus_control,
        !enabled,
    ));
    items.push(note(
        "muted",
        "使用时请保持汐屿运行。配置只指向本机汐屿可执行文件，不包含密钥或账号凭据。停止服务后，已复制到客户端的配置不会再获得工具权限。",
    ));
    items
}

/// 构造玻璃「通用」设置页。只读 `App` 的真实状态；`state` 仅更新临时投影。
pub fn page(app: &App, state: &mut GeneralState) -> Value {
    let _ = state.picker.poll_results();
    if !app.settings.browser_minimal {
        // 自动避让总开关关闭后不保留选择器，避免隐藏期间或在途结果被误用。
        if state.picker.active || state.picker.loading {
            state.picker.close();
        }
    }
    #[cfg(windows)]
    {
        let status = crate::tray::autostart_status();
        state.autostart.observe(status, Instant::now(), None);
    }

    let settings = &app.settings;
    let mut sections = Vec::new();

    // 「通用」改用 schema 渲染后保留原有设置页主题偏好入口；写入仍走宿主的
    // settings_theme 校验与持久化，不在这里维护第二份主题状态。
    sections.push(json!({
        "id": "general-theme",
        "title": "设置页外观",
        "items": [{
            "kind": "segmented",
            "key": "settings_theme",
            "label": "设置页主题",
            "desc": "跟随系统，或固定为钴蓝浅色、深海深色。只改变设置界面的配色。",
            "value": settings.settings_theme.key(),
            "options": [
                {"value": "system", "label": "跟随系统"},
                {"value": "light", "label": "浅色"},
                {"value": "dark", "label": "深色"},
            ],
        }],
    }));

    sections.push(time_section(settings));

    let mut system_items = Vec::new();
    #[cfg(windows)]
    autostart_items(app, state, &mut system_items);
    #[cfg(not(windows))]
    system_items.push(note("muted", "开机启动仅在 Windows 上可用。"));

    system_items.push(switch(
        "general.hide_fullscreen",
        "全屏时隐藏",
        "全屏隐藏汐屿，健康提醒静默保留。",
        settings.hide_fullscreen,
        false,
    ));
    system_items.push(switch(
        "general.fullscreen_game_guard",
        "游戏全屏防误触",
        "识别到同屏全屏游戏时收起汐屿，鼠标经过也不会展开。",
        settings.fullscreen_game_guard,
        false,
    ));

    #[cfg(windows)]
    {
        let forced = material_capture_forced(app);
        let supported = capture_supported();
        let pending = app.capture_exclusion_request.is_some();
        let current = app.capture_exclusion_request.unwrap_or(settings.exclude_from_capture);
        system_items.push(switch(
            "general.exclude_from_capture",
            "在截图和录屏中隐藏汐屿",
            "桌面上照常显示，支持的截图和录屏工具会略过汐屿。",
            current || forced,
            !supported || forced || pending,
        ));
        if forced {
            system_items.push(note(
                "muted",
                "材质生效时需隐藏汐屿自身，才能读取它背后的画面。停用材质后恢复原设置。",
            ));
        } else if pending {
            system_items.push(note("muted", "正在应用截图和录屏隐藏设置…"));
        } else if let Some(error) = app.capture_exclusion_error.as_deref() {
            system_items.push(note("danger", error));
        } else if !supported {
            system_items.push(note("danger", "当前系统不支持在截图和录屏中隐藏汐屿。"));
        }
    }
    #[cfg(not(windows))]
    system_items.push(note("muted", "在截图和录屏中隐藏汐屿仅支持 Windows。"));

    system_items.push(json!({
        "kind": "segmented",
        "key": "general.expand_speed",
        "label": "展开速度",
        "desc": "调整悬停等待和展开动画，自动避让时也生效。",
        "value": match settings.expand_speed {
            ExpandSpeed::Fast => "fast",
            ExpandSpeed::Standard => "standard",
            ExpandSpeed::Gentle => "gentle",
        },
        "options": [
            {"value": "fast", "label": "快速"},
            {"value": "standard", "label": "标准"},
            {"value": "gentle", "label": "舒缓"},
        ],
    }));
    sections.push(json!({
        "id": "general-system",
        "title": "启动、显示与动效",
        "items": system_items,
    }));

    let auto_on = settings.browser_minimal;
    let mut avoid_items = Vec::new();
    avoid_items.push(switch(
        "general.avoid_enabled",
        "自动避让",
        "下列应用遮住岛时，岛会收成细线。",
        auto_on,
        false,
    ));
    avoid_items.push(switch(
        "general.avoid_browsers",
        "常用浏览器",
        "前台浏览器窗口遮住岛时避让。",
        settings.avoid_browsers,
        !auto_on,
    ));
    let mut app_rows = Vec::new();
    for (index, (path, name)) in settings.avoid_apps.iter().enumerate() {
        let title = if name.trim().is_empty() { path.clone() } else { name.clone() };
        app_rows.push(json!({
            "id": format!("avoid-app-{index}"),
            "title": title,
            "subtitle": path,
            "meta": "已登记",
            "actions": [{
                "action": "general.avoid_remove",
                "value": path,
                "label": "移除",
                "tone": "danger",
                "disabled": !auto_on,
            }],
        }));
    }
    avoid_items.push(json!({
        "kind": "list",
        "key": "general.avoid_apps",
        "label": "自定义应用",
        "desc": "这些应用遮住岛时自动避让；只保存应用路径与名称。",
        "rows": app_rows,
        "empty": "还没有添加自定义应用。",
    }));
    if state.picker.active && auto_on {
        push_picker_items(settings, &state.picker, &mut avoid_items);
    } else {
        let picker_loading = state.picker_is_busy() && auto_on;
        avoid_items.push(json!({
            "kind": "action",
            "action": "general.avoid_picker.open",
            "label": "添加自定义应用",
            "desc": "打开玻璃内应用选择器，从当前运行的应用中搜索并多选添加。",
            "button": "选择运行中应用",
            "tone": "primary",
            "busy": picker_loading,
            "disabled": !auto_on || picker_loading,
        }));
    }
    if auto_on {
        avoid_items.push(note(
            "muted",
            "切到插件浮窗时，宿主窗口仍遮住岛就会继续避让。",
        ));
    } else {
        avoid_items.push(note("muted", "开启自动避让后，可设置常用浏览器和自定义应用。"));
    }
    sections.push(json!({
        "id": "general-avoidance",
        "title": "自动避让",
        "items": avoid_items,
    }));

    #[cfg(windows)]
    sections.push(json!({
        "id": "general-mcp",
        "title": "MCP 接入",
        "hint": "让 AI 客户端通过本机 MCP 服务使用待办、日程与专注计时。",
        "items": mcp_items(app, state),
    }));

    let needs_restart = render_restart_needed(app);
    let restart_queued =
        state.restart_requested || app.pending.iter().any(|cmd| matches!(cmd, Cmd::RestartApp));
    let mut render_items = Vec::new();
    render_items.push(switch(
        "general.render_compat",
        "兼容渲染（Direct3D 12）",
        "出现黑框、闪烁或打开设置后崩溃时开启；切换后重启汐屿生效。",
        settings.render_compat,
        false,
    ));
    render_items.push(json!({
        "kind": "stats",
        "items": [
            {
                "label": "本次运行后端",
                "value": if app.render_compat_running { "Direct3D 12 兼容" } else { "默认图形后端" },
                "tone": "muted",
            },
            {
                "label": "兼容渲染偏好",
                "value": if needs_restart { "待重启生效" } else { "已同步" },
                "tone": if needs_restart { "warn" } else { "ok" },
                "detail": if needs_restart {
                    "设置已更改，重启汐屿后应用。"
                } else {
                    "当前设置与本次运行状态一致。"
                },
            },
        ],
    }));
    if !settings.render_compat_reason.is_empty() {
        render_items.push(note("warn", settings.render_compat_reason.clone()));
    }
    if needs_restart {
        render_items.push(note("warn", "兼容渲染重启汐屿后生效。"));
        render_items.push(json!({
            "kind": "action",
            "action": "general.restart_app",
            "label": "立即重启",
            "desc": "重启汐屿以应用兼容渲染设置；未保存的操作请先完成。",
            "button": if restart_queued { "正在重启…" } else { "立即重启" },
            "tone": "danger",
            "busy": restart_queued,
            "disabled": restart_queued,
            "confirm": "立即重启汐屿以应用兼容渲染设置？",
        }));
    }
    sections.push(json!({
        "id": "general-render",
        "title": "兼容性",
        "items": render_items,
    }));

    json!({
        "id": "general",
        "title": "通用",
        "subtitle": "语言与时间、启动与显示、自动避让、MCP 接入与兼容渲染。",
        "sections": sections,
    })
}

/// 校验并应用通用的同步偏好。返回 `Ok(true)` 表示需要宿主保存 `Settings`。
pub fn apply_patch(
    app: &mut App,
    state: &mut GeneralState,
    ctx: &egui::Context,
    key: &str,
    value: &Value,
) -> Result<bool, String> {
    match key {
        "general.language" => {
            let raw = text_value(value, "界面语言选项无效。")?;
            let language = match raw {
                "zh-CN" => Language::Chinese,
                "en" => Language::English,
                _ => return Err("界面语言选项无效。".into()),
            };
            locale::set(language);
            ctx.request_repaint();
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            if app.settings.language == language {
                Ok(false)
            } else {
                app.settings.language = language;
                Ok(true)
            }
        }
        "general.clock_12h" => {
            let on = bool_value(value)?;
            Ok(set_bool(&mut app.settings.clock_12h, on))
        }
        "general.clock_period" => {
            let period = match value {
                Value::Number(number) => number.as_u64().filter(|v| *v <= 2).map(|v| v as u8),
                Value::String(text) => match text.as_str() {
                    "0" | "hidden" => Some(0),
                    "1" | "brief" => Some(1),
                    "2" | "detailed" => Some(2),
                    _ => None,
                },
                _ => None,
            }
            .ok_or_else(|| "上午 / 下午显示选项无效。".to_string())?;
            Ok(set_value(&mut app.settings.clock_period, period))
        }
        "general.clock_seconds" => {
            let on = bool_value(value)?;
            Ok(set_bool(&mut app.settings.clock_seconds, on))
        }
        "general.resident_date" => {
            let raw = text_value(value, "日期常驻选项无效。")?;
            let mode = match raw {
                "off" => ResidentDate::Off,
                "gregorian" => ResidentDate::Gregorian,
                "lunar-only" => ResidentDate::LunarOnly,
                "lunar" => ResidentDate::Lunar,
                _ => return Err("日期常驻选项无效。".into()),
            };
            Ok(set_value(&mut app.settings.resident_date, mode))
        }
        "general.autostart" => {
            let desired = bool_value(value)?;
            #[cfg(windows)]
            {
                state.autostart.queue(app, desired, ctx)
            }
            #[cfg(not(windows))]
            {
                let _ = (app, state, ctx, desired);
                Err("开机启动仅支持 Windows。".into())
            }
        }
        "general.hide_fullscreen" => {
            let on = bool_value(value)?;
            Ok(set_bool(&mut app.settings.hide_fullscreen, on))
        }
        "general.fullscreen_game_guard" => {
            let on = bool_value(value)?;
            Ok(set_bool(&mut app.settings.fullscreen_game_guard, on))
        }
        "general.exclude_from_capture" => {
            let on = bool_value(value)?;
            #[cfg(windows)]
            {
                let forced = material_capture_forced(app);
                if forced {
                    return Err("材质生效时需保持隐藏汐屿自身；请先停用材质。".into());
                }
                if app.capture_exclusion_request.is_some() {
                    return Err("截图和录屏隐藏设置正在应用，请稍候。".into());
                }
                if !capture_supported() {
                    return Err("当前系统不支持在截图和录屏中隐藏汐屿。".into());
                }
                if app.settings.exclude_from_capture == on && app.capture_exclusion_error.is_none() {
                    return Ok(false);
                }
                // 不直接写 settings：由 Shell 实际应用成功后再落盘并回写错误/状态。
                app.capture_exclusion_request = Some(on);
                app.capture_exclusion_error = None;
                ctx.request_repaint_of(egui::ViewportId::ROOT);
                Ok(false)
            }
            #[cfg(not(windows))]
            {
                let _ = (app, state, ctx, on);
                Err("截图和录屏隐藏仅支持 Windows。".into())
            }
        }
        "general.expand_speed" => {
            let raw = text_value(value, "展开速度选项无效。")?;
            let speed = match raw {
                "fast" => ExpandSpeed::Fast,
                "standard" => ExpandSpeed::Standard,
                "gentle" => ExpandSpeed::Gentle,
                _ => return Err("展开速度选项无效。".into()),
            };
            Ok(set_value(&mut app.settings.expand_speed, speed))
        }
        "general.avoid_enabled" => {
            let on = bool_value(value)?;
            let changed = app.settings.browser_minimal != on;
            if changed {
                app.settings.browser_minimal = on;
            }
            if !on {
                state.picker.close();
            }
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            Ok(changed)
        }
        "general.avoid_browsers" => {
            let on = bool_value(value)?;
            if !app.settings.browser_minimal {
                return Err("请先开启自动避让。".into());
            }
            Ok(set_bool(&mut app.settings.avoid_browsers, on))
        }
        "general.avoid_remove" => {
            let path = text_value(value, "缺少要移除的应用路径。")?;
            if !app.settings.browser_minimal {
                return Err("请先开启自动避让。".into());
            }
            let before = app.settings.avoid_apps.len();
            app.settings.avoid_apps.retain(|(saved, _)| !avoidance::same_app(saved, path));
            if app.settings.avoid_apps.len() == before {
                return Err("这个应用已不在自定义避让列表中。".into());
            }
            state.picker.selected.retain(|selected| {
                !(avoidance::same_app(selected, path) && !avoidance::contains_app(&app.settings.avoid_apps, selected))
            });
            ctx.request_repaint();
            Ok(true)
        }
        "general.avoid_picker.query" => {
            if !state.picker.active || !app.settings.browser_minimal {
                return Ok(false);
            }
            let raw = text_value(value, "搜索内容无效。")?;
            let query = filter_control(raw);
            if state.picker.query != query {
                state.picker.query = query;
                ctx.request_repaint();
            }
            Ok(false)
        }
        "general.mcp.todo_write" | "general.mcp.calendar_read" | "general.mcp.focus_control" => {
            let on = bool_value(value)?;
            #[cfg(windows)]
            {
                if !app.settings.mcp.enabled() {
                    return Err("请先启用 MCP 服务。".into());
                }
                let changed = match key {
                    "general.mcp.todo_write" => set_bool(&mut app.settings.mcp.todo_write, on),
                    "general.mcp.calendar_read" => set_bool(&mut app.settings.mcp.calendar_read, on),
                    _ => set_bool(&mut app.settings.mcp.focus_control, on),
                };
                if changed {
                    state.mcp.feedback = None;
                }
                Ok(changed)
            }
            #[cfg(not(windows))]
            {
                let _ = (app, state, ctx, key, on);
                Err("MCP 接入仅支持 Windows。".into())
            }
        }
        "general.render_compat" => {
            let on = bool_value(value)?;
            if app.settings.render_compat == on {
                return Ok(false);
            }
            app.settings.render_compat = on;
            app.settings.render_compat_reason.clear();
            crate::renderer::clear_vulkan_preference();
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            Ok(true)
        }
        _ if key.starts_with("general.mcp.") => {
            Err(format!("通用设置项不允许写入：{key}"))
        }
        _ => Err(format!("不支持的通用设置项：{key}")),
    }
}

fn set_bool(slot: &mut bool, value: bool) -> bool {
    if *slot == value {
        false
    } else {
        *slot = value;
        true
    }
}

fn set_value<T: PartialEq>(slot: &mut T, value: T) -> bool {
    if *slot == value {
        false
    } else {
        *slot = value;
        true
    }
}

fn action_value<'a>(action: &str, value: Option<&'a str>) -> Result<&'a str, String> {
    value
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("操作 {action} 缺少参数。"))
}

/// 执行通用页的业务动作。返回 `Ok(true)` 表示宿主需要保存被修改的 `Settings`。
pub fn apply_action(
    app: &mut App,
    state: &mut GeneralState,
    ctx: &egui::Context,
    action: &str,
    value: Option<&str>,
) -> Result<bool, String> {
    // 动作到达前先收割一次后台结果，避免宿主漏过一次 poll 时仍依据旧列表校验。
    let _ = state.picker.poll_results();
    if !app.settings.browser_minimal && (state.picker.active || state.picker.loading) {
        state.picker.close();
    }
    match action {
        "general.avoid_picker.open" => {
            if !app.settings.browser_minimal {
                return Err("请先开启自动避让。".into());
            }
            if state.picker.active {
                return Ok(false);
            }
            state.picker.active = true;
            state.picker.query.clear();
            state.picker.selected.clear();
            state.picker.refresh(ctx);
            ctx.request_repaint();
            Ok(false)
        }
        "general.avoid_picker.refresh" => {
            if !app.settings.browser_minimal {
                state.picker.close();
                return Err("请先开启自动避让。".into());
            }
            if !state.picker.active {
                return Err("应用选择器尚未打开，请重新打开。".into());
            }
            if state.picker.loading {
                return Ok(false);
            }
            state.picker.query.clear();
            state.picker.refresh(ctx);
            ctx.request_repaint();
            Ok(false)
        }
        "general.avoid_picker.cancel" => {
            state.picker.close();
            ctx.request_repaint();
            Ok(false)
        }
        "general.avoid_picker.toggle" => {
            if !app.settings.browser_minimal {
                state.picker.close();
                return Err("请先开启自动避让。".into());
            }
            if !state.picker.active {
                return Err("应用选择器尚未打开，请重新打开。".into());
            }
            if state.picker.loading {
                return Err("应用列表正在刷新，请稍候。".into());
            }
            let path = action_value(action, value)?;
            let Some(candidate) = state.picker.entries.iter().find(|candidate| candidate.path == path) else {
                return Err("这个应用已不在当前运行列表中，请刷新后重试。".into());
            };
            if candidate.browser && app.settings.avoid_browsers {
                return Err("这个应用已由常用浏览器规则覆盖，无需重复添加。".into());
            }
            if avoidance::contains_app(&app.settings.avoid_apps, path) {
                return Err("这个应用已在自定义避让列表中。".into());
            }
            if let Some(index) = state.picker.selected.iter().position(|selected| selected == path) {
                state.picker.selected.remove(index);
            } else {
                state.picker.selected.push(path.to_string());
            }
            ctx.request_repaint();
            Ok(false)
        }
        "general.avoid_picker.confirm" => {
            if !app.settings.browser_minimal {
                state.picker.close();
                return Err("请先开启自动避让。".into());
            }
            if !state.picker.active {
                return Err("应用选择器尚未打开，请重新打开。".into());
            }
            if state.picker.loading {
                return Err("应用列表正在刷新，请稍候。".into());
            }
            if state.picker.selected.is_empty() {
                return Err("请先选择要添加的应用。".into());
            }
            // 以当前真实列表重新校验每个已选项；已移除、已登记或已被浏览器规则
            // 覆盖的项跳过，不把界面上的旧选择当作可写入依据。
            let mut additions: Vec<(String, String)> = Vec::new();
            for path in &state.picker.selected {
                let Some(candidate) = state.picker.entries.iter().find(|candidate| &candidate.path == path) else {
                    continue;
                };
                if picker_reason(candidate, &app.settings).is_some() {
                    continue;
                }
                let stored = stored_app_path(&candidate.path);
                if additions.iter().any(|(saved, _)| avoidance::same_app(saved, &stored)) {
                    continue;
                }
                additions.push((stored, candidate_title(candidate)));
            }
            if additions.is_empty() {
                state.picker.selected.clear();
                ctx.request_repaint();
                return Err("所选应用均已被覆盖或已登记，没有可添加项。".into());
            }
            let added = additions.len();
            app.settings.avoid_apps.extend(additions);
            state.picker.close();
            ctx.request_repaint();
            let _ = added;
            Ok(true)
        }
        "general.avoid_remove" => {
            let path = action_value(action, value)?;
            apply_patch(app, state, ctx, "general.avoid_remove", &Value::String(path.to_string()))
        }
        "general.mcp.copy" | "general.mcp.enable_copy" => {
            #[cfg(windows)]
            {
                let id = action_value(action, value)?;
                let client = find_client(id).ok_or_else(|| "不支持的 MCP 客户端。".to_string())?;
                let config = crate::mcp::client_config(client.codex);
                if config.trim().is_empty() {
                    return Err("无法生成 MCP 客户端配置。".into());
                }
                let enabling = action == "general.mcp.enable_copy";
                let mut changed = false;
                if enabling {
                    let all = crate::mcp::Permissions::ALL;
                    changed = app.settings.mcp != all;
                    app.settings.mcp = all;
                }
                // 只放入剪贴板，不写客户端文件、不读取或打印其它账号信息。
                ctx.copy_text(config);
                state.mcp.feedback = Some((
                    if enabling {
                        format!("已启用 MCP 服务并复制 {} 配置。", client.label)
                    } else {
                        format!("已复制 {} 配置。", client.label)
                    },
                    "ok",
                ));
                ctx.request_repaint_of(egui::ViewportId::ROOT);
                Ok(changed)
            }
            #[cfg(not(windows))]
            {
                let _ = (app, state, ctx, action, value);
                Err("MCP 接入仅支持 Windows。".into())
            }
        }
        "general.mcp.disable" => {
            #[cfg(windows)]
            {
                let id = action_value(action, value)?;
                let client = find_client(id).ok_or_else(|| "不支持的 MCP 客户端。".to_string())?;
                let cleared = app.settings.mcp != crate::mcp::Permissions::default();
                app.settings.mcp = crate::mcp::Permissions::default();
                state.mcp.feedback = Some((
                    format!("已停用 MCP 服务，清空了全部工具权限（{}）。", client.label),
                    "ok",
                ));
                ctx.request_repaint_of(egui::ViewportId::ROOT);
                Ok(cleared)
            }
            #[cfg(not(windows))]
            {
                let _ = (app, state, ctx, action, value);
                Err("MCP 接入仅支持 Windows。".into())
            }
        }
        "general.restart_app" => {
            if !render_restart_needed(app) {
                return Err("当前没有需要重启生效的兼容渲染更改。".into());
            }
            let queued = state.restart_requested
                || app.pending.iter().any(|cmd| matches!(cmd, Cmd::RestartApp));
            state.restart_requested = true;
            if !queued {
                app.pending.push(Cmd::RestartApp);
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
            Ok(false)
        }
        _ => Err(format!("不支持的通用设置动作：{action}")),
    }
}
