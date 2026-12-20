//! 玻璃设置里的软件更新页：把既有更新状态机投影为只读 schema，并把窄动作
//! 转发回 `updates.rs`。渠道、频率、忽略版本、下载校验与安装重启仍只有一套实现。

use std::time::Duration;

use eframe::egui;
use serde_json::{json, Value};

use crate::app::{App, Cmd};
use crate::updates::{self, GlassState};

pub const UPDATE_CHECK_ACTION: &str = "update_check";
pub const UPDATE_INSTALL_ACTION: &str = "update_install";
pub const UPDATE_CANCEL_ACTION: &str = "update_cancel";
pub const UPDATE_DISMISS_ACTION: &str = "update_dismiss";
pub const UPDATE_OPEN_LINK_ACTION: &str = "update_open_link";

#[cfg(test)]
const GITHUB_RELEASES: &str = "https://github.com/Renly1994/xiaotang-daozai/releases/latest";
#[cfg(not(test))]
const GITHUB_RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");
#[cfg(test)]
const GITEE_RELEASES: &str = "https://gitee.com/xiaotangtoken/xiaotang-daozai/releases";
#[cfg(test)]
const GITHUB_RELEASE_TAGS: &str = "https://github.com/Renly1994/xiaotang-daozai/releases/tag/";
#[cfg(not(test))]
const GITHUB_RELEASE_TAGS: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/tag/");
#[cfg(test)]
const GITEE_RELEASE_TAGS: &str = "https://gitee.com/xiaotangtoken/xiaotang-daozai/releases/tag/";
#[cfg(test)]
const BACKUP_DOWNLOAD: &str = "https://pan.quark.cn/s/0a39b4e1f332";

const PREVIEW_NOTICE: &str = "当前预览版未接入在线更新，不会下载或安装其他来源的更新。";
const MAX_NOTES_CHARS: usize = 6000;
const MAX_NOTES_LINES: usize = 120;

/// 推进原有更新状态机并按需请求重绘。这里不创建线程、不发网络请求，也不改变更新状态；
/// 网络只由用户动作触发（与经典界面里的按钮一致）。返回是否仍有进行中的更新/检查任务。
pub fn poll(ctx: &egui::Context, app: &mut App) -> bool {
    app.updates.poll(ctx);
    if !updates::glass_channel_available() {
        return false;
    }
    let state = app.updates.glass_snapshot();
    let active = state.checking || state.downloading || state.installing;
    if active {
        ctx.request_repaint_after(Duration::from_millis(100));
    } else if state.manual_wait_secs > 0 {
        ctx.request_repaint_after(Duration::from_secs(1));
    }
    active
}

/// 只读 schema items。预览渠道关闭时只返回原来的提示，不暴露任何更新控件。
pub fn updates_items(app: &App) -> Vec<Value> {
    items_from_state(&app.updates.glass_snapshot(), updates::glass_channel_available())
}

/// 可直接嵌入“关于”等页面的更新 section。
pub fn updates_section(app: &App) -> Value {
    json!({
        "id": "about-updates",
        "title": "软件更新",
        "items": updates_items(app),
    })
}

/// 也可作为独立页面注册（SchemaPage：id/title/subtitle/sections）。
pub fn updates_page(app: &App) -> Value {
    json!({
        "id": "updates",
        "title": "软件更新",
        "subtitle": "检查、下载、校验并安装汐屿的新版本。",
        "sections": [updates_section(app)],
    })
}

/// 玻璃动作入口。返回 `Ok(Some(message))` 作为界面提示，链接打开返回 `Ok(None)`。
/// 所有错误都来自原状态机或本模块的静态校验，不含本地路径；成功只表示动作已交给状态机，
/// 不表示下载/安装已经成功（真实结果由后续轮询快照展示）。
pub fn apply_action(
    app: &mut App,
    ctx: &egui::Context,
    action: &str,
    value: Option<&str>,
) -> Result<Option<String>, String> {
    match action {
        UPDATE_CHECK_ACTION => {
            app.updates.glass_check(ctx)?;
            Ok(Some("正在检查更新…".to_string()))
        }
        UPDATE_INSTALL_ACTION => {
            let staged = app.updates.glass_snapshot().staged_ready;
            app.updates.glass_install(ctx)?;
            Ok(Some(if staged {
                "正在准备重启并安装已验证的更新…".to_string()
            } else {
                "已开始下载更新，完成校验后才会安装并重启。".to_string()
            }))
        }
        UPDATE_CANCEL_ACTION => {
            app.updates.glass_cancel()?;
            Ok(Some("正在取消下载并清理临时文件…".to_string()))
        }
        UPDATE_DISMISS_ACTION => {
            app.updates.glass_dismiss()?;
            Ok(Some("已关闭本次更新提示".to_string()))
        }
        UPDATE_OPEN_LINK_ACTION => {
            let state = app.updates.glass_snapshot();
            let url = link_target(&state, updates::glass_channel_available(), value.unwrap_or_default())?;
            app.pending.push(Cmd::OpenUrl(url));
            Ok(None)
        }
        _ => Err("不支持的更新操作".to_string()),
    }
}

/// 仅按快照校验并解析官方链接；白名单之外的 value、无效发布页或预览渠道都会被拒绝。
pub(crate) fn link_target(state: &GlassState, channel_available: bool, kind: &str) -> Result<String, String> {
    if !channel_available {
        return Err(PREVIEW_NOTICE.to_string());
    }
    let unavailable = || "当前没有可打开的更新链接".to_string();
    match kind {
        #[cfg(test)]
        "backup" => match &state.result {
            Some(Ok(Some(_))) => Ok(BACKUP_DOWNLOAD.to_string()),
            _ => Err(unavailable()),
        },
        "github" => match &state.result {
            Some(Err(_)) => Ok(GITHUB_RELEASES.to_string()),
            _ => Err(unavailable()),
        },
        #[cfg(test)]
        "gitee" => match &state.result {
            Some(Err(_)) => Ok(GITEE_RELEASES.to_string()),
            Some(Ok(Some(release))) if release.gitee_link => Ok(GITEE_RELEASES.to_string()),
            _ => Err(unavailable()),
        },
        "browser" | "notes" => match &state.result {
            Some(Ok(Some(release))) => {
                let page = release.page.trim();
                if is_official_release_page(page) {
                    Ok(page.to_string())
                } else {
                    Err("更新发布页地址无效".to_string())
                }
            }
            _ => Err(unavailable()),
        },
        _ => Err("不支持的更新链接".to_string()),
    }
}

fn is_official_release_page(url: &str) -> bool {
    if url.is_empty() || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let valid = |prefix: &str| {
        url.strip_prefix(prefix)
            .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
    };
    if valid(GITHUB_RELEASE_TAGS) {
        return true;
    }
    #[cfg(test)]
    if valid(GITEE_RELEASE_TAGS) {
        return true;
    }
    false
}

fn note(text: impl Into<String>, tone: &str) -> Value {
    json!({ "kind": "note", "tone": tone, "text": text.into() })
}

#[allow(clippy::too_many_arguments)]
fn action_item(
    action: &str,
    value: Option<&str>,
    label: &str,
    desc: Option<&str>,
    button: &str,
    tone: Option<&str>,
    disabled: bool,
    busy: bool,
    status: Option<&str>,
    status_tone: &str,
) -> Value {
    let mut item = json!({
        "kind": "action",
        "action": action,
        "label": label,
        "button": button,
        "disabled": disabled,
        "busy": busy,
    });
    if let Some(value) = value {
        item["value"] = Value::String(value.to_string());
    }
    if let Some(desc) = desc {
        item["desc"] = Value::String(desc.to_string());
    }
    if let Some(tone) = tone {
        item["tone"] = Value::String(tone.to_string());
    }
    if let Some(status) = status {
        item["status"] = Value::String(status.to_string());
        item["status_tone"] = Value::String(status_tone.to_string());
    }
    item
}

fn current_version() -> &'static str {
    option_env!("DAOZAI_BUILD_LABEL").unwrap_or(env!("CARGO_PKG_VERSION"))
}

/// 与经典更新对话框一致的下载阶段文案。
fn download_phase(progress: f32) -> String {
    if progress <= 0.0 {
        crate::tr!("正在连接下载服务器…", "Connecting to the download server…").to_string()
    } else if progress < 1.0 {
        crate::tr!("正在下载更新 · {:.0}%", "Downloading update · {:.0}%"; progress * 100.0).to_string()
    } else {
        crate::tr!("正在校验安装包…", "Verifying the download…").to_string()
    }
}

/// 发布说明只做展示格式化与长度上限；去掉 Markdown 标题/列表标记，保留段落文字。
/// 内容来自上游公开 release，不解释为指令；React 文本节点会转义它。
fn format_notes(raw: &str) -> String {
    if raw.trim().is_empty() {
        return "新版本已准备好。".to_string();
    }
    let mut out = String::new();
    let mut chars = 0usize;
    let mut lines = 0usize;
    let mut truncated = false;
    for line in raw.lines() {
        let line = line.trim();
        if line == "-" || line == "*" || (!line.is_empty() && line.chars().all(|c| c == '#')) {
            continue;
        }
        if line.is_empty() {
            if !out.is_empty() && !out.ends_with("\n\n") {
                out.push('\n');
            }
            continue;
        }
        let heading = line.starts_with('#');
        let text = if heading {
            line.trim_start_matches('#').trim().to_string()
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            format!("•  {item}")
        } else {
            line.to_string()
        };
        if text.is_empty() {
            continue;
        }
        if lines >= MAX_NOTES_LINES || chars + text.chars().count() > MAX_NOTES_CHARS {
            truncated = true;
            break;
        }
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&text);
        out.push('\n');
        chars += text.chars().count();
        lines += 1;
    }
    let mut out = out.trim_end().to_string();
    if truncated {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str("…\n发布说明较长，完整内容请在浏览器发布页查看。");
    }
    if out.is_empty() {
        "新版本已准备好。".to_string()
    } else {
        out
    }
}

pub(crate) fn items_from_state(state: &GlassState, channel_available: bool) -> Vec<Value> {
    if !channel_available {
        return vec![note(PREVIEW_NOTICE, "muted")];
    }

    let checking = state.checking;
    let downloading = state.downloading;
    let installing = state.installing;
    let staged = state.staged_ready;
    let canceling = state.canceling;
    let busy = checking || downloading || installing;
    let progress = if state.progress.is_finite() { state.progress.clamp(0.0, 1.0) } else { 0.0 };
    let release = match &state.result {
        Some(Ok(Some(release))) => Some(release),
        _ => None,
    };
    let error = match &state.result {
        Some(Err(error)) => Some(error.as_str()),
        _ => None,
    };
    let up_to_date = matches!(state.result, Some(Ok(None)));
    let message_present = !state.message.is_empty();
    let mut items = Vec::new();

    // 概览数字：只暴露公开版本号、大小/校验结果对应的进度百分比。
    let mut stats = vec![json!({ "label": "当前版本", "value": current_version() })];
    if let Some(release) = release {
        stats.push(json!({ "label": "可用版本", "value": release.version, "tone": "warn" }));
    }
    if downloading {
        stats.push(json!({
            "label": "下载进度",
            "value": format!("{:.0}%", progress * 100.0),
            "detail": if state.background_download { "后台下载" } else if canceling { "正在取消" } else { "前台下载" },
            "tone": "warn",
        }));
    } else if installing {
        stats.push(json!({ "label": "更新状态", "value": "正在准备安装", "detail": "即将重启" }));
    } else if staged {
        stats.push(json!({ "label": "更新状态", "value": "已下载并校验", "detail": "等待安装" }));
    }
    items.push(json!({ "kind": "stats", "items": stats }));

    // 检查结果与版本说明。
    if let Some(error) = error {
        items.push(note(format!("检查更新失败：{error}"), "danger"));
    }
    if up_to_date {
        items.push(note("当前已是最新版本。", "ok"));
    }
    if let Some(release) = release {
        items.push(note(
            format!("发现新版本 {}。\n\n本次更新\n{}", release.version, format_notes(&release.notes)),
            "warn",
        ));
    }

    // 当前阶段提示。下载失败后 result 仍是旧版本，靠更新器自己的 message 显示失败原因。
    if downloading {
        if state.background_download {
            let text = if message_present {
                state.message.clone()
            } else {
                crate::tr!(
                    "更新下载完成后，将在你从托盘退出汐屿时安装。",
                    "After downloading, the update will install when you quit Xiyu from the tray."
                )
                .to_string()
            };
            items.push(note(text, "muted"));
        } else if message_present {
            items.push(note(state.message.clone(), "muted"));
        }
    } else if !installing {
        if message_present {
            let tone = if staged {
                "ok"
            } else if state.message == crate::tr!("下载已取消", "Download canceled") {
                "muted"
            } else {
                "danger"
            };
            items.push(note(state.message.clone(), tone));
        } else if staged {
            items.push(note(
                crate::tr!(
                    "更新已就绪，从托盘退出汐屿时安装。",
                    "Update ready. It will install when you quit Xiyu from the tray."
                ),
                "ok",
            ));
        }
    }

    // 主操作：下载并安装 / 立即安装并重启；安装中或后台下载时只展示进度与禁用态。
    if let Some(release) = release {
        let has_package = release.has_package;
        let (button, desc, disabled, primary_busy, status, tone): (&str, String, bool, bool, Option<String>, Option<&str>) = if installing {
            let status = if message_present {
                state.message.clone()
            } else {
                crate::tr!("正在准备重启…", "Preparing to restart…").to_string()
            };
            (
                "正在准备重启…",
                "安装程序准备接管并重启应用；期间无法取消或关闭提示。".to_string(),
                true,
                true,
                Some(status),
                Some("primary"),
            )
        } else if downloading {
            let desc = if state.background_download {
                "后台下载完成后将在你从托盘退出汐屿时安装；就绪后也可立即安装。"
            } else {
                "正在下载并校验安装包；完成后将自动安装并重启，设置和记录会保留。"
            };
            (
                if state.background_download { "正在后台下载…" } else { "正在下载…" },
                desc.to_string(),
                true,
                true,
                Some(download_phase(progress)),
                Some("primary"),
            )
        } else if !has_package {
            (
                "应用内更新不可用",
                "此版本没有提供应用内安装包，请通过下方链接在浏览器中下载。".to_string(),
                true,
                false,
                None,
                None,
            )
        } else if checking {
            (
                "下载并安装",
                "正在检查更新，请稍候。".to_string(),
                true,
                false,
                None,
                Some("primary"),
            )
        } else if staged {
            (
                "立即安装并重启",
                "安装包已下载并通过校验，将立即安装并重启；设置和记录会保留。".to_string(),
                false,
                false,
                None,
                Some("primary"),
            )
        } else {
            (
                "下载并安装",
                "下载并校验安装包，完成后自动安装并重启；设置和记录会保留。".to_string(),
                false,
                false,
                None,
                Some("primary"),
            )
        };
        items.push(action_item(
            UPDATE_INSTALL_ACTION,
            None,
            &format!("更新到 {}", release.version),
            Some(&desc),
            button,
            tone,
            disabled,
            primary_busy,
            status.as_deref(),
            "muted",
        ));
    }

    // 取消只存在于前台下载；后台下载沿用原语义：等托盘退出时安装，不支持在设置里取消。
    if downloading && !state.background_download {
        let (status, status_tone) = if canceling {
            (Some("正在取消下载并清理临时文件…"), "warn")
        } else {
            (None, "muted")
        };
        items.push(action_item(
            UPDATE_CANCEL_ACTION,
            None,
            "取消下载",
            Some("停止当前下载并清理未完成的临时文件，不会安装这次更新。"),
            if canceling { "正在取消…" } else { "取消下载" },
            None,
            canceling,
            canceling,
            status,
            status_tone,
        ));
    }

    // 稍后：只在原来的更新提示仍打开时出现；调用原 dismiss（关闭提示并取消前台下载）。
    if state.dialog_open && !downloading && !installing {
        items.push(action_item(
            UPDATE_DISMISS_ACTION,
            None,
            "稍后",
            Some("关闭本次更新提示，稍后再安装；不会更改自动更新设置或后续检查频率。"),
            "稍后",
            None,
            false,
            false,
            None,
            "muted",
        ));
    }

    // 检查更新始终可用（冷却、进行中、暂存待安装或安装中禁用，与原状态机一致）。
    let check_disabled = busy || staged || state.manual_wait_secs > 0;
    let check_status = if checking {
        Some("正在检查更新…".to_string())
    } else if !busy && !staged && state.manual_wait_secs > 0 {
        Some(format!("本机冷却中，{} 秒后可重新检查。", state.manual_wait_secs))
    } else {
        None
    };
    items.push(action_item(
        UPDATE_CHECK_ACTION,
        None,
        "检查更新",
        Some("使用汐屿官方更新渠道检查新版本，并遵守原有检查频率。"),
        "检查更新",
        None,
        check_disabled,
        checking,
        check_status.as_deref(),
        "muted",
    ));

    // 官方链接只以固定动作值暴露，schema 里不出现 URL、升级包地址、校验摘要或本地路径。
    if let Some(release) = release {
        #[cfg(test)]
        items.push(action_item(
            UPDATE_OPEN_LINK_ACTION,
            Some("backup"),
            "网盘下载",
            Some("通过夸克网盘获取安装包。"),
            "打开网盘",
            None,
            false,
            false,
            None,
            "muted",
        ));
        #[cfg(test)]
        if release.gitee_link {
            items.push(action_item(
                UPDATE_OPEN_LINK_ACTION,
                Some("gitee"),
                "Gitee 发布页",
                Some("在浏览器中查看 Gitee 上的汐屿发布页面。"),
                "打开 Gitee",
                None,
                false,
                false,
                None,
                "muted",
            ));
        }
        items.push(action_item(
            UPDATE_OPEN_LINK_ACTION,
            Some("browser"),
            "浏览器下载",
            Some("在浏览器中打开当前版本的发布页。"),
            "打开下载页",
            None,
            false,
            false,
            None,
            "muted",
        ));
        items.push(action_item(
            UPDATE_OPEN_LINK_ACTION,
            Some("notes"),
            "查看发布说明",
            Some("在浏览器中查看完整发布说明。"),
            "查看说明",
            None,
            false,
            false,
            None,
            "muted",
        ));
    } else if error.is_some() {
        items.push(action_item(
            UPDATE_OPEN_LINK_ACTION,
            Some("github"),
            "GitHub Releases",
            Some("在浏览器中查看 GitHub 发布页，寻找可手动下载的版本。"),
            "打开 GitHub",
            None,
            false,
            false,
            None,
            "muted",
        ));
        #[cfg(test)]
        items.push(action_item(
            UPDATE_OPEN_LINK_ACTION,
            Some("gitee"),
            "Gitee Releases",
            Some("在浏览器中查看 Gitee 发布页，寻找可手动下载的版本。"),
            "打开 Gitee",
            None,
            false,
            false,
            None,
            "muted",
        ));
    }

    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release() -> updates::GlassRelease {
        updates::GlassRelease {
            version: "v9.9.9".to_string(),
            notes: "# 更新内容\n- 修复问题\n* 优化体验\n\n欢迎使用".to_string(),
            page: "https://github.com/Renly1994/xiaotang-daozai/releases/tag/v9.9.9".to_string(),
            has_package: true,
            package_size: 12 * 1024 * 1024,
            gitee_link: true,
        }
    }

    fn idle() -> GlassState {
        GlassState {
            result: None,
            checking: false,
            downloading: false,
            background_download: false,
            canceling: false,
            installing: false,
            progress: 0.0,
            message: String::new(),
            dialog_open: false,
            staged_ready: false,
            manual_wait_secs: 0,
            auto_update: Some(false),
        }
    }

    fn found() -> GlassState {
        let mut state = idle();
        state.result = Some(Ok(Some(release())));
        state.dialog_open = true;
        state
    }

    fn actions<'a>(items: &'a [Value], action: &str) -> Vec<&'a Value> {
        items.iter().filter(|item| item["kind"] == "action" && item["action"] == action).collect()
    }

    fn one<'a>(items: &'a [Value], action: &str) -> &'a Value {
        let found = actions(items, action);
        assert_eq!(found.len(), 1, "expected exactly one {action} action");
        found[0]
    }

    fn note_text(items: &[Value]) -> String {
        items.iter().filter(|item| item["kind"] == "note")
            .filter_map(|item| item["text"].as_str()).collect::<Vec<_>>().join("\n")
    }

    fn link_values(items: &[Value]) -> Vec<String> {
        actions(items, UPDATE_OPEN_LINK_ACTION).iter()
            .filter_map(|item| item["value"].as_str().map(str::to_string)).collect()
    }

    #[test]
    fn preview_channel_only_shows_the_original_notice() {
        for state in [idle(), found(), {
            let mut state = found();
            state.downloading = true;
            state.canceling = true;
            state.progress = 0.5;
            state
        }] {
            let items = items_from_state(&state, false);
            assert_eq!(items.len(), 1);
            assert_eq!(items[0]["kind"], "note");
            assert_eq!(items[0]["text"], PREVIEW_NOTICE);
            let serialized = serde_json::to_string(&items).unwrap();
            assert!(!serialized.contains("update_"));
            assert!(!serialized.contains("http"));
        }
    }

    #[test]
    fn default_state_snapshot_is_passive_idle() {
        let state = crate::updates::State::default();
        let first = state.glass_snapshot();
        let second = state.glass_snapshot();
        assert_eq!(first, second);
        assert_eq!(first.result, None);
        assert!(!first.checking && !first.downloading && !first.background_download && !first.canceling);
        assert!(!first.installing && !first.staged_ready && !first.dialog_open);
        assert_eq!(first.progress, 0.0);
        assert_eq!(first.manual_wait_secs, 0);
        assert_eq!(first.auto_update, None);
        assert!(first.message.is_empty());
        let items = items_from_state(&first, true);
        assert!(actions(&items, UPDATE_CHECK_ACTION).len() == 1);
        assert!(!one(&items, UPDATE_CHECK_ACTION)["disabled"].as_bool().unwrap());
        assert!(actions(&items, UPDATE_INSTALL_ACTION).is_empty());
        assert!(actions(&items, UPDATE_OPEN_LINK_ACTION).is_empty());
    }

    #[test]
    fn default_state_actions_fail_without_spawning_or_mutating() {
        let mut state = crate::updates::State::default();
        let before = state.glass_snapshot();
        let ctx = egui::Context::default();
        let err = state.glass_install(&ctx).unwrap_err();
        assert!(err.contains("请先检查更新"), "unexpected error: {err}");
        assert!(state.glass_cancel().is_err());
        assert!(state.glass_dismiss().is_err());
        assert_eq!(state.glass_snapshot(), before);
        assert!(!state.glass_snapshot().checking && !state.glass_snapshot().downloading && !state.glass_snapshot().installing);
    }

    #[test]
    fn available_release_exposes_only_safe_actions_and_protocol() {
        let items = items_from_state(&found(), true);
        let install = one(&items, UPDATE_INSTALL_ACTION);
        assert_eq!(install["label"], "更新到 v9.9.9");
        assert_eq!(install["button"], "下载并安装");
        assert_eq!(install["tone"], "primary");
        assert_eq!(install["disabled"], false);
        assert_eq!(install["busy"], false);
        assert!(install.get("value").is_none());
        assert_eq!(link_values(&items), vec!["backup", "gitee", "browser", "notes"]);
        assert_eq!(actions(&items, UPDATE_DISMISS_ACTION).len(), 1);
        assert!(actions(&items, UPDATE_CANCEL_ACTION).is_empty());
        assert_eq!(actions(&items, UPDATE_CHECK_ACTION).len(), 1);
        let notes = note_text(&items);
        assert!(notes.contains("发现新版本 v9.9.9。"));
        assert!(notes.contains("本次更新\n更新内容\n•  修复问题\n•  优化体验\n\n欢迎使用"));
        let serialized = serde_json::to_string(&items).unwrap();
        for forbidden in ["https://", "http://", ".zip", "sha256", "C:\\\\", "LOCALAPPDATA", "package_url", "hash"] {
            assert!(!serialized.contains(forbidden), "schema leaked {forbidden}: {serialized}");
        }
    }

    #[test]
    fn missing_package_disables_install_but_keeps_manual_links() {
        let mut state = found();
        if let Some(Ok(Some(release))) = &mut state.result {
            release.has_package = false;
            release.gitee_link = false;
        }
        let items = items_from_state(&state, true);
        let install = one(&items, UPDATE_INSTALL_ACTION);
        assert_eq!(install["button"], "应用内更新不可用");
        assert_eq!(install["disabled"], true);
        assert_eq!(install["busy"], false);
        assert!(install["desc"].as_str().unwrap().contains("浏览器"));
        assert_eq!(link_values(&items), vec!["backup", "browser", "notes"]);
        assert_eq!(actions(&items, UPDATE_DISMISS_ACTION).len(), 1);
    }

    #[test]
    fn foreground_download_shows_progress_cancel_and_never_dismiss() {
        let mut state = found();
        state.downloading = true;
        state.progress = 0.426;
        let items = items_from_state(&state, true);
        let stats = &items[0]["items"];
        assert!(stats.as_array().unwrap().iter().any(|row| row["label"] == "下载进度" && row["value"] == "43%"));
        let install = one(&items, UPDATE_INSTALL_ACTION);
        assert_eq!(install["disabled"], true);
        assert_eq!(install["busy"], true);
        assert_eq!(install["status"], "正在下载更新 · 43%");
        let cancel = one(&items, UPDATE_CANCEL_ACTION);
        assert_eq!(cancel["disabled"], false);
        assert_eq!(cancel["busy"], false);
        assert_eq!(cancel["button"], "取消下载");
        assert!(actions(&items, UPDATE_DISMISS_ACTION).is_empty());
        let check = one(&items, UPDATE_CHECK_ACTION);
        assert_eq!(check["disabled"], true);

        state.canceling = true;
        let items = items_from_state(&state, true);
        let cancel = one(&items, UPDATE_CANCEL_ACTION);
        assert_eq!(cancel["disabled"], true);
        assert_eq!(cancel["busy"], true);
        assert!(cancel["status"].as_str().unwrap().contains("正在取消下载"));
        assert_eq!(items[0]["items"][2]["detail"], "正在取消");
        assert!(actions(&items, UPDATE_DISMISS_ACTION).is_empty());
    }

    #[test]
    fn download_phase_matches_the_classic_dialog() {
        assert_eq!(download_phase(0.0), "正在连接下载服务器…");
        assert_eq!(download_phase(0.426), "正在下载更新 · 43%");
        assert_eq!(download_phase(0.999), "正在下载更新 · 100%");
        assert_eq!(download_phase(1.0), "正在校验安装包…");
    }

    #[test]
    fn background_download_offers_no_cancel_and_explains_tray_install() {
        let mut state = found();
        state.dialog_open = false;
        state.downloading = true;
        state.background_download = true;
        state.progress = 0.5;
        let items = items_from_state(&state, true);
        assert!(actions(&items, UPDATE_CANCEL_ACTION).is_empty());
        assert!(actions(&items, UPDATE_DISMISS_ACTION).is_empty());
        let install = one(&items, UPDATE_INSTALL_ACTION);
        assert_eq!(install["disabled"], true);
        assert_eq!(install["busy"], true);
        assert_eq!(install["status"], "正在下载更新 · 50%");
        assert!(note_text(&items).contains("从托盘退出汐屿时安装"));
        assert_eq!(items[0]["items"][2]["detail"], "后台下载");
        let check = one(&items, UPDATE_CHECK_ACTION);
        assert_eq!(check["disabled"], true);

        state.message = "正在通过 Gitee 镜像下载…".to_string();
        let items = items_from_state(&state, true);
        let notes = note_text(&items);
        assert!(notes.contains("正在通过 Gitee 镜像下载…"));
        assert!(!notes.contains("更新下载完成后，将在你从托盘退出汐屿时安装。"));
    }

    #[test]
    fn staged_update_offers_immediate_install_and_restart() {
        let mut state = found();
        state.dialog_open = false;
        state.staged_ready = true;
        state.message = "更新已就绪，从托盘退出汐屿时安装。".to_string();
        let items = items_from_state(&state, true);
        let install = one(&items, UPDATE_INSTALL_ACTION);
        assert_eq!(install["button"], "立即安装并重启");
        assert_eq!(install["disabled"], false);
        assert_eq!(install["busy"], false);
        assert!(install["desc"].as_str().unwrap().contains("通过校验"));
        assert!(note_text(&items).contains("更新已就绪，从托盘退出汐屿时安装。"));
        let check = one(&items, UPDATE_CHECK_ACTION);
        assert_eq!(check["disabled"], true);
        assert_eq!(items[0]["items"][2]["label"], "更新状态");
        assert_eq!(items[0]["items"][2]["value"], "已下载并校验");

        state.message.clear();
        let items = items_from_state(&state, true);
        assert!(note_text(&items).contains("更新已就绪，从托盘退出汐屿时安装。"));
        assert_eq!(one(&items, UPDATE_INSTALL_ACTION)["button"], "立即安装并重启");
    }

    #[test]
    fn installing_blocks_install_cancel_dismiss_and_check() {
        let mut state = found();
        state.installing = true;
        state.message = "正在准备重启…".to_string();
        let items = items_from_state(&state, true);
        let install = one(&items, UPDATE_INSTALL_ACTION);
        assert_eq!(install["disabled"], true);
        assert_eq!(install["busy"], true);
        assert_eq!(install["status"], "正在准备重启…");
        assert!(actions(&items, UPDATE_CANCEL_ACTION).is_empty());
        assert!(actions(&items, UPDATE_DISMISS_ACTION).is_empty());
        assert_eq!(one(&items, UPDATE_CHECK_ACTION)["disabled"], true);
        assert_eq!(items[0]["items"][2]["detail"], "即将重启");
    }

    #[test]
    fn checking_and_cooldown_are_visible_and_disable_reentry() {
        let mut state = idle();
        state.checking = true;
        let items = items_from_state(&state, true);
        let check = one(&items, UPDATE_CHECK_ACTION);
        assert_eq!(check["disabled"], true);
        assert_eq!(check["busy"], true);
        assert_eq!(check["status"], "正在检查更新…");
        assert!(actions(&items, UPDATE_INSTALL_ACTION).is_empty());
        assert!(actions(&items, UPDATE_DISMISS_ACTION).is_empty());

        state.checking = false;
        state.manual_wait_secs = 12;
        let items = items_from_state(&state, true);
        let check = one(&items, UPDATE_CHECK_ACTION);
        assert_eq!(check["disabled"], true);
        assert_eq!(check["busy"], false);
        assert!(check["status"].as_str().unwrap().contains("12 秒后可重新检查"));

        state.manual_wait_secs = 0;
        state.result = Some(Ok(None));
        let items = items_from_state(&state, true);
        assert!(note_text(&items).contains("当前已是最新版本。"));
        assert_eq!(one(&items, UPDATE_CHECK_ACTION)["disabled"], false);
        assert!(actions(&items, UPDATE_INSTALL_ACTION).is_empty());
        assert!(actions(&items, UPDATE_OPEN_LINK_ACTION).is_empty());
    }

    #[test]
    fn failure_projection_redacts_paths_and_offers_release_links_only_as_values() {
        let mut state = idle();
        state.result = Some(Err(updates::glass_safe_message(
            "写入 'C:\\Users\\alice\\AppData\\Local\\Xiyu\\update.zip' 失败 https://example.invalid/pkg?token=SECRET",
        )));
        let items = items_from_state(&state, true);
        let notes = note_text(&items);
        assert!(notes.contains("检查更新失败："));
        for forbidden in ["alice", "AppData", "example.invalid", "SECRET", "token", "update.zip"] {
            assert!(!notes.contains(forbidden), "leaked {forbidden}: {notes}");
        }
        assert_eq!(link_values(&items), vec!["github", "gitee"]);
        let serialized = serde_json::to_string(&items).unwrap();
        assert!(!serialized.contains("https://"));
        let check = one(&items, UPDATE_CHECK_ACTION);
        assert_eq!(check["disabled"], false);
    }

    #[test]
    fn download_failure_is_shown_as_danger_while_release_remains() {
        let mut state = found();
        state.message = "下载校验失败，请重试".to_string();
        let items = items_from_state(&state, true);
        let failure = items.iter().find(|item| item["kind"] == "note" && item["text"] == "下载校验失败，请重试").unwrap();
        assert_eq!(failure["tone"], "danger");
        assert_eq!(one(&items, UPDATE_INSTALL_ACTION)["disabled"], false);
    }

    #[test]
    fn release_notes_formatting_matches_dialog_and_is_bounded() {
        assert_eq!(
            format_notes("# 更新内容\n- 修复问题\n* 优化体验\n\n欢迎使用"),
            "更新内容\n•  修复问题\n•  优化体验\n\n欢迎使用"
        );
        assert_eq!(format_notes("   \n\t\n"), "新版本已准备好。");
        assert_eq!(format_notes("###\n- \n* "), "新版本已准备好。");
        let long = "x".repeat(MAX_NOTES_CHARS + 50);
        let formatted = format_notes(&long);
        assert!(formatted.contains("完整内容请在浏览器发布页查看"));
        assert!(formatted.chars().count() <= MAX_NOTES_CHARS + 64);
        let many_lines = (0..MAX_NOTES_LINES + 20).map(|i| format!("行{i}")).collect::<Vec<_>>().join("\n");
        let formatted = format_notes(&many_lines);
        assert!(formatted.contains("完整内容请在浏览器发布页查看"));
        assert!(!formatted.contains(&format!("行{}", MAX_NOTES_LINES)));
    }

    #[test]
    fn link_target_whitelists_channel_state_and_official_pages() {
        let mut state = found();
        assert!(link_target(&state, false, "backup").is_err());
        assert_eq!(link_target(&state, true, "backup").unwrap(), BACKUP_DOWNLOAD);
        assert_eq!(link_target(&state, true, "gitee").unwrap(), GITEE_RELEASES);
        assert_eq!(link_target(&state, true, "browser").unwrap(), release().page);
        assert_eq!(link_target(&state, true, "notes").unwrap(), release().page);
        assert!(link_target(&state, true, "github").is_err());
        assert!(link_target(&state, true, "other").is_err());

        if let Some(Ok(Some(release))) = &mut state.result {
            release.page = "https://evil.invalid/releases/tag/v9.9.9".to_string();
        }
        assert!(link_target(&state, true, "browser").is_err());
        assert!(link_target(&state, true, "notes").is_err());
        assert_eq!(link_target(&state, true, "backup").unwrap(), BACKUP_DOWNLOAD);

        state.result = Some(Ok(Some({
            let mut release = release();
            release.gitee_link = false;
            release
        })));
        assert!(link_target(&state, true, "gitee").is_err());
        assert_eq!(link_target(&state, true, "backup").unwrap(), BACKUP_DOWNLOAD);

        state.result = Some(Err("无法检查更新".to_string()));
        assert!(link_target(&state, true, "backup").is_err());
        assert!(link_target(&state, true, "browser").is_err());
        assert!(link_target(&state, true, "notes").is_err());
        assert_eq!(link_target(&state, true, "github").unwrap(), GITHUB_RELEASES);
        assert_eq!(link_target(&state, true, "gitee").unwrap(), GITEE_RELEASES);

        state.result = None;
        for kind in ["backup", "github", "gitee", "browser", "notes"] {
            assert!(link_target(&state, true, kind).is_err());
        }
    }

    #[test]
    fn sanitizer_redacts_windows_unc_posix_paths_and_urls() {
        let win = updates::glass_safe_message("无法写入 'C:\\Users\\alice\\AppData\\Local\\Temp\\update work\\x.exe'。");
        assert!(win.contains("[本地路径]"), "missing marker: {win}");
        for secret in ["C:", "alice", "AppData", "Temp", "update work", "x.exe"] {
            assert!(!win.contains(secret), "leaked {secret}: {win}");
        }
        let unc = updates::glass_safe_message("失败：\\\\fileserver\\share\\secret\\payload");
        assert!(unc.contains("[本地路径]"));
        assert!(!unc.contains("fileserver") && !unc.contains("secret") && !unc.contains("payload"));

        let posix = updates::glass_safe_message("failed opening /home/alice/.config/secret for writing");
        assert!(posix.contains("[本地路径]"));
        assert!(!posix.contains("alice") && !posix.contains(".config") && !posix.contains("secret"));

        let link = updates::glass_safe_message("下载 https://example.invalid/dl?token=SECRET&sig=abc 失败");
        assert!(link.contains("[链接]"), "missing marker: {link}");
        assert!(link.contains("失败"));
        for secret in ["example.invalid", "SECRET", "sig", "abc", "token"] {
            assert!(!link.contains(secret), "leaked {secret}: {link}");
        }
        assert_eq!(updates::glass_safe_message("普通错误，无路径"), "普通错误，无路径");
    }
}
