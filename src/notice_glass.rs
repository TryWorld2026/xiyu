//! 玻璃设置的通知来源与邮箱账号后端。
//!
//! 通知来源只在 Windows 上存在。本模块不读取接入端连接文件，也不接触
//! Windows 凭据管理器中的授权码：通知部分仅复制连接文件路径，邮箱测试复用
//! 既有 `mail::secrets::load` 并把授权码直接交给后台 `Cmd::MailTest`。

use crate::app::{App, Cmd};
use crate::mail;
use serde_json::{json, Value};

pub const NOTICE_SOURCE_ID_KEY: &str = "notice_source_id";
pub const NOTICE_SOURCE_NAME_KEY: &str = "notice_source_name";
pub const MAIL_ACCOUNT_ENABLED_PREFIX: &str = "mail_account_enabled:";
pub const MAIL_ACCOUNT_PROXY_PREFIX: &str = "mail_account_proxy:";

const NOTICE_SOURCE_ID_MAX: usize = 64;
const NOTICE_SOURCE_NAME_MAX: usize = 40;
// plugin_notice::valid_text 的名称上限按 UTF-8 字节计；玻璃层不能放宽它。
const NOTICE_SOURCE_NAME_MAX_BYTES: usize = 96;

fn mail_busy_error() -> String {
    "连接测试正在进行，请先等待测试完成".to_string()
}

fn missing_mail_email() -> String {
    "缺少邮箱地址".to_string()
}

fn find_mail_account(app: &App, email: &str) -> Option<usize> {
    let email = email.trim();
    if email.is_empty() {
        return None;
    }
    app.mail
        .accounts
        .iter()
        .position(|account| account.email.eq_ignore_ascii_case(email))
}

fn account_state_note(email: &str, enabled: bool) -> String {
    format!(
        "{email}：{}",
        if enabled {
            "已启用监控"
        } else {
            "已暂停监控"
        }
    )
}

// ---------------------------------------------------------------- 邮箱账号

/// 每个已保存邮箱账号对应一条标准 `list` row，包含真实开关值、测试状态、
/// 当前监控状态以及测试/移除动作。行内不包含授权码或连接秘密。
///
/// 启用开关和 Gmail 连接方式请分别用 [`mail_account_enabled_item`] 与
/// [`mail_account_proxy_item`] 生成标准控件；它们与下方 [`mail_account_items`]
/// 使用同一份 `app.mail.accounts` 快照。
pub fn mail_account_items(app: &App) -> Vec<Value> {
    app.mail
        .accounts
        .iter()
        .map(|account| {
            let is_testing = app
                .mail
                .testing
                .as_deref()
                .is_some_and(|email| email.eq_ignore_ascii_case(&account.email));
            let busy = app.mail.testing.is_some();
            let status = app.mail.status_of(&account.email);
            let status_label = status.label();
            let status_ok = status.ok();
            let proxy_editable = account.provider == mail::Provider::Gmail;
            let (meta, tone) = if is_testing {
                ("测试中".to_string(), "warn")
            } else if !account.enabled {
                ("已暂停".to_string(), "muted")
            } else if status_ok {
                (status_label.clone(), "ok")
            } else if matches!(status, mail::Status::Idle | mail::Status::Connecting) {
                (status_label.clone(), "muted")
            } else {
                (status_label.clone(), "danger")
            };
            json!({
                "id": format!("mail-account:{}", account.email),
                "title": account.email,
                "subtitle": account.provider.label(),
                "meta": meta,
                "tone": tone,
                "active": account.enabled,
                "actions": [
                    {
                        "action": "mail_test",
                        "value": account.email,
                        "label": "测试",
                        "tone": "muted",
                        "disabled": busy,
                        "busy": is_testing
                    },
                    {
                        "action": "mail_remove",
                        "value": account.email,
                        "label": "移除",
                        "tone": "danger",
                        "disabled": busy
                    }
                ],
                // 附加只读字段供需要自定义账号卡片的玻璃前端使用；标准
                // list 渲染器会忽略它们，仍由下面的标准控件承担编辑。
                "provider": account.provider.key(),
                "provider_label": account.provider.label(),
                "enabled": account.enabled,
                "use_windows_proxy": account.use_windows_proxy,
                "proxy_editable": proxy_editable,
                "testing": is_testing,
                "busy": busy,
                "status": status_label,
                "status_ok": status_ok
            })
        })
        .collect()
}

/// 为 `index` 指向的已保存账号生成真实启用/暂停开关。
/// `index` 必须是 [`mail_account_items`] 同一次快照中的有效下标。
pub fn mail_account_enabled_item(app: &App, index: usize) -> Value {
    let account = &app.mail.accounts[index];
    json!({
        "kind": "switch",
        "key": format!("{MAIL_ACCOUNT_ENABLED_PREFIX}{}", account.email),
        "label": format!("启用监控 · {}", account.email),
        "desc": if app.mail.testing.is_some() {
            "连接测试进行中，暂时不能暂停或启用账号。"
        } else {
            "暂停会停止此账号的后台收信并保留已保存账号、授权码和连接设置；重新开启后恢复监控。"
        },
        "value": account.enabled,
        "disabled": app.mail.testing.is_some()
    })
}

/// 仅已保存的 Gmail 账号有 Windows 代理/直连选择；其他服务商返回 `None`。
/// `index` 必须是 [`mail_account_items`] 同一次快照中的有效下标。
pub fn mail_account_proxy_item(app: &App, index: usize) -> Option<Value> {
    let account = app.mail.accounts.get(index)?;
    if account.provider != mail::Provider::Gmail {
        return None;
    }
    Some(json!({
        "kind": "segmented",
        "key": format!("{MAIL_ACCOUNT_PROXY_PREFIX}{}", account.email),
        "label": format!("Gmail 连接方式 · {}", account.email),
        "desc": "直连 imap.gmail.com，或使用 Windows 系统代理。切换后会保存账号清单并按新连接方式重新同步；连接测试进行中时不可更改。",
        "value": if account.use_windows_proxy { "windows" } else { "direct" },
        "options": [
            {"value": "direct", "label": "直连"},
            {"value": "windows", "label": "Windows 代理"}
        ],
        "disabled": app.mail.testing.is_some()
    }))
}

/// 判断设置 key 是否归邮箱账号玻璃后端所有。
pub fn mail_account_patch_key(key: &str) -> bool {
    key.starts_with(MAIL_ACCOUNT_ENABLED_PREFIX) || key.starts_with(MAIL_ACCOUNT_PROXY_PREFIX)
}

/// 应用一个邮箱账号设置。
///
/// 返回 `Ok(true)` 表示值已改变并已调用 `mail_accounts_changed()`；
/// `Ok(false)` 表示请求值与当前值相同，没有落盘或触发同步。
/// 连接测试期间拒绝启用/暂停与 Gmail 连接方式修改。
pub fn mail_account_patch(app: &mut App, key: &str, value: &Value) -> Result<bool, String> {
    if let Some(email) = key.strip_prefix(MAIL_ACCOUNT_ENABLED_PREFIX) {
        if email.trim().is_empty() {
            return Err("邮箱账号无效".to_string());
        }
        let enabled = value
            .as_bool()
            .ok_or_else(|| "账号开关值无效".to_string())?;
        let Some(index) = find_mail_account(app, email) else {
            return Err("这个邮箱账号已不存在".to_string());
        };
        if app.mail.testing.is_some() {
            return Err(mail_busy_error());
        }
        if app.mail.accounts[index].enabled == enabled {
            return Ok(false);
        }
        app.mail.accounts[index].enabled = enabled;
        let canonical = app.mail.accounts[index].email.clone();
        app.mail.note = account_state_note(&canonical, enabled);
        app.mail_accounts_changed();
        return Ok(true);
    }

    if let Some(email) = key.strip_prefix(MAIL_ACCOUNT_PROXY_PREFIX) {
        if email.trim().is_empty() {
            return Err("邮箱账号无效".to_string());
        }
        let use_windows_proxy = match value {
            Value::Bool(flag) => *flag,
            Value::String(mode) => match mode.as_str() {
                "windows" | "proxy" => true,
                "direct" => false,
                _ => return Err("连接方式无效".to_string()),
            },
            _ => return Err("连接方式无效".to_string()),
        };
        let Some(index) = find_mail_account(app, email) else {
            return Err("这个邮箱账号已不存在".to_string());
        };
        if app.mail.accounts[index].provider != mail::Provider::Gmail {
            return Err("只有 Gmail 账号支持选择 Windows 代理或直连".to_string());
        }
        if app.mail.testing.is_some() {
            return Err(mail_busy_error());
        }
        if app.mail.accounts[index].use_windows_proxy == use_windows_proxy {
            return Ok(false);
        }
        app.mail.accounts[index].use_windows_proxy = use_windows_proxy;
        let canonical = app.mail.accounts[index].email.clone();
        app.mail.note = format!(
            "{canonical}：Gmail 连接方式已切换为{}",
            if use_windows_proxy {
                " Windows 代理"
            } else {
                "直连"
            }
        );
        app.mail_accounts_changed();
        return Ok(true);
    }

    Err("不支持的邮箱账号设置".to_string())
}

fn set_mail_account_enabled(
    app: &mut App,
    email: &str,
    enabled: bool,
) -> Result<Option<String>, String> {
    let Some(index) = find_mail_account(app, email) else {
        return Err("这个邮箱账号已不存在".to_string());
    };
    if app.mail.testing.is_some() {
        return Err(mail_busy_error());
    }
    let canonical = app.mail.accounts[index].email.clone();
    if app.mail.accounts[index].enabled == enabled {
        return Ok(Some(account_state_note(&canonical, enabled)));
    }
    app.mail.accounts[index].enabled = enabled;
    let note = account_state_note(&canonical, enabled);
    app.mail.note = note.clone();
    app.mail_accounts_changed();
    Ok(Some(note))
}

fn test_mail_account(app: &mut App, email: &str) -> Result<Option<String>, String> {
    let Some(index) = find_mail_account(app, email) else {
        return Err("这个邮箱账号已不存在".to_string());
    };
    if app.mail.testing.is_some() {
        return Err(mail_busy_error());
    }
    let account = app.mail.accounts[index].clone();
    account.endpoint()?;
    // 与既有 mail_test 分支相同：授权码只存在局部变量并立即进入后台命令，
    // 不写入 note、items、错误字符串或返回消息。
    let password = mail::secrets::load(&account.credential_key())
        .map_err(|error| format!("{}：{error}", account.email))?;
    app.mail.testing = Some(account.email.clone());
    app.mail.note = format!("{}：正在测试连接…", account.email);
    app.pending.push(Cmd::MailTest(account, password));
    Ok(None)
}

fn remove_mail_account(app: &mut App, email: &str) -> Result<Option<String>, String> {
    let Some(index) = find_mail_account(app, email) else {
        return Err("这个邮箱账号已不存在".to_string());
    };
    if app.mail.testing.is_some() {
        return Err(mail_busy_error());
    }
    let account = app.mail.accounts.remove(index);
    let credential_cleanup = mail::secrets::delete_checked(&account.credential_key());
    app.mail.status.remove(&account.email.to_ascii_lowercase());
    app.mail.testing = None;
    app.mail_accounts_changed();
    match credential_cleanup {
        Ok(()) => {
            app.mail.note = format!("{}：已移除，凭据已从系统凭据管理器删除", account.email);
            Ok(Some(format!("已移除 {}", account.email)))
        }
        Err(error) => {
            let message = format!(
                "{}：账号已从汐屿移除，但{}。请在 Windows 凭据管理器中手动清理其授权码",
                account.email, error
            );
            app.mail.note = message.clone();
            Err(message)
        }
    }
}

/// 账号行操作：`mail_test`、`mail_remove`、`mail_account_enable`、
/// `mail_account_disable`、`mail_account_toggle`。`value` 为账号邮箱。
///
/// 与原有流程一样，新增/保存表单（`mail_form_*`）不在这里处理，继续交给
/// `settings_schema::apply_action`。测试进行中所有会改动账号或凭据的操作都拒绝。
pub fn mail_account_action(
    app: &mut App,
    action: &str,
    value: Option<&str>,
) -> Result<Option<String>, String> {
    let email = value
        .map(str::trim)
        .filter(|email| !email.is_empty())
        .ok_or_else(missing_mail_email)?;
    match action {
        "mail_test" => test_mail_account(app, email),
        "mail_remove" => remove_mail_account(app, email),
        "mail_account_enable" => set_mail_account_enabled(app, email, true),
        "mail_account_disable" => set_mail_account_enabled(app, email, false),
        "mail_account_toggle" => {
            let Some(index) = find_mail_account(app, email) else {
                return Err("这个邮箱账号已不存在".to_string());
            };
            if app.mail.testing.is_some() {
                return Err(mail_busy_error());
            }
            let enabled = !app.mail.accounts[index].enabled;
            set_mail_account_enabled(app, email, enabled)
        }
        _ => Err("不支持的邮箱账号操作".to_string()),
    }
}

// ---------------------------------------------------------------- 本机通知来源

/// 判断设置 key 是否归通知来源玻璃后端所有。
pub fn notice_patch_key(key: &str) -> bool {
    matches!(key, NOTICE_SOURCE_ID_KEY | NOTICE_SOURCE_NAME_KEY)
}

/// 与 `plugin_notice::Bridge::authorize` 的校验规则保持一致，并加上玻璃表单
/// 的显示名称 40 字符上限。返回去掉首尾空白后的值。
fn validate_notice_source<'a>(
    source_id: &'a str,
    display_name: &'a str,
) -> Result<(&'a str, &'a str), String> {
    let id = source_id.trim();
    if id.is_empty() {
        return Err("请填写来源 ID".to_string());
    }
    if id.len() > NOTICE_SOURCE_ID_MAX {
        return Err("来源 ID 最长 64 个字符".to_string());
    }
    let first = id.split('.').next().unwrap_or_default();
    let reserved_device = matches!(first, "con" | "prn" | "aux" | "nul")
        || first
            .strip_prefix("com")
            .or_else(|| first.strip_prefix("lpt"))
            .is_some_and(|rest| rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit());
    if reserved_device || id == "sources" {
        return Err("这个来源 ID 是保留名称，请换一个".to_string());
    }
    let valid_segments = id.split('.').all(|part| {
        !part.is_empty()
            && part.as_bytes()[0].is_ascii_alphanumeric()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    });
    if !valid_segments {
        return Err(
            "来源 ID 只能包含小写字母、数字、点和连字符，且每段须以字母或数字开头".to_string(),
        );
    }

    let name = display_name.trim();
    if name.is_empty() {
        return Err("请填写显示名称".to_string());
    }
    if name.chars().count() > NOTICE_SOURCE_NAME_MAX {
        return Err("显示名称最长 40 个字符".to_string());
    }
    if name.chars().any(char::is_control) {
        return Err("显示名称不能包含控制字符".to_string());
    }
    if name.len() > NOTICE_SOURCE_NAME_MAX_BYTES {
        return Err("显示名称超过后端 96 字节上限，请缩短".to_string());
    }
    Ok((id, name))
}

#[cfg(windows)]
pub fn notice_source_rows(app: &App) -> Vec<Value> {
    let Some(sources) = app.notice_glass_sources() else {
        return Vec::new();
    };
    sources
        .into_iter()
        .map(|(source_id, name)| {
            json!({
                "id": source_id,
                "title": name,
                "name": name,
                "source_id": source_id,
                "subtitle": format!("来源 ID：{source_id}"),
                "description": format!("来源 ID：{source_id} · 已授权"),
                "status": "已授权",
                "meta": "已授权",
                "tone": "ok",
                "active": true,
                "actions": [
                    {
                        "action": "notice_copy_path",
                        "value": source_id,
                        "label": "复制凭据路径",
                        "tone": "muted"
                    },
                    {
                        "action": "notice_revoke_source",
                        "value": source_id,
                        "label": "撤销授权",
                        "tone": "danger"
                    }
                ]
            })
        })
        .collect()
}

/// 通知来源整段标准 items：接入状态、操作结果、已授权来源列表与授权表单。
/// 有来源时由后台通知轮询继续处理审批/提问；本函数只返回安全状态。
#[cfg(windows)]
pub fn notice_items(app: &App) -> Vec<Value> {
    let message = app.notice_glass_message();
    let Some(sources) = app.notice_glass_sources() else {
        let text = if message.trim().is_empty() {
            "本机通知接入尚未启动。请重新启动汐屿；若仍然失败，请检查本机通知监听端口是否被占用。"
                .to_string()
        } else {
            message
        };
        return vec![json!({
            "kind": "note",
            "tone": "danger",
            "title": "本机通知接入未启动",
            "text": text,
            "role": "alert"
        })];
    };

    let count = sources.len();
    let polling = count > 0 && app.notice_glass_has_active_bridge();
    let mut items = vec![
        json!({
            "kind": "stats",
            "items": [
                {
                    "label": "本机通知接入",
                    "value": "运行中",
                    "tone": "ok"
                },
                {
                    "label": "已授权来源",
                    "value": format!("{count}"),
                    "tone": if count > 0 { "ok" } else { "muted" }
                },
                {
                    "label": "后台审批轮询",
                    "value": if polling { "已启用" } else { "待授权" },
                    "tone": if polling { "ok" } else { "muted" }
                }
            ]
        }),
        json!({
            "kind": "note",
            "tone": "muted",
            "title": "本机授权与岛屿审批",
            "text": "接入端只通过本机连接文件提交消息和审批请求。这里不读取、不回显凭据内容，只允许复制已授权来源的文件路径。批准操作、回答提问、提醒总开关、正文预览与锁屏隐藏仍由岛屿通知卡片统一处理。"
        }),
    ];
    if !message.trim().is_empty() {
        items.push(json!({
            "kind": "note",
            "tone": "info",
            "text": message,
            "role": "status"
        }));
    }
    items.push(json!({
        "kind": "list",
        "label": "已授权来源",
        "desc": "来源 ID 与显示名称来自本机授权配置；状态为已授权，凭据只保存在本机连接文件中。",
        "rows": notice_source_rows(app),
        "empty": "还没有授权任何通知来源。可在下方添加一个本机接入端。"
    }));

    let (source_id, source_name) = app.notice_glass_draft();
    let can_submit = !source_id.trim().is_empty() && !source_name.trim().is_empty();
    items.push(json!({
        "kind": "text",
        "key": NOTICE_SOURCE_ID_KEY,
        "label": "来源 ID",
        "desc": "最长 64 个字符；仅小写字母、数字、点和连字符，每段以字母或数字开头，不能使用 sources、con、prn、aux、nul、com1–9、lpt1–9 等保留名称。",
        "value": source_id,
        "placeholder": "例如 author.tool",
        "max_length": NOTICE_SOURCE_ID_MAX
    }));
    items.push(json!({
        "kind": "text",
        "key": NOTICE_SOURCE_NAME_KEY,
        "label": "显示名称",
        "desc": "最多 40 个字符，且需满足后端 96 字节上限；不能包含控制字符。",
        "value": source_name,
        "placeholder": "例如 写作助手",
        "max_length": NOTICE_SOURCE_NAME_MAX
    }));
    items.push(json!({
        "kind": "action",
        "action": "notice_authorize_source",
        "label": "授权新来源",
        "desc": "授权后，把凭据文件路径交给接入端。连接文件等同于本机接入凭据，请勿分享给不受信任的程序。",
        "button": "授权来源",
        "tone": "primary",
        "disabled": !can_submit,
        "success": "已授权。将凭据文件路径交给接入端。"
    }));
    items
}

/// 更新授权表单草稿。这里允许不完整的输入（例如正在输入的 `author.`），
/// 完整规则在 [`notice_action`] 的 `notice_authorize_source` 中校验。
#[cfg(windows)]
pub fn notice_patch(app: &mut App, key: &str, value: &Value) -> Result<bool, String> {
    let text = value
        .as_str()
        .ok_or_else(|| "这个设置项需要文本值".to_string())?;
    match key {
        NOTICE_SOURCE_ID_KEY => {
            if text.chars().count() > NOTICE_SOURCE_ID_MAX {
                return Err("来源 ID 最长 64 个字符".to_string());
            }
            if app.notice_glass_draft().0 == text {
                Ok(false)
            } else {
                app.notice_glass_set_source_id(text.to_string());
                Ok(true)
            }
        }
        NOTICE_SOURCE_NAME_KEY => {
            if text.chars().count() > NOTICE_SOURCE_NAME_MAX {
                return Err("显示名称最长 40 个字符".to_string());
            }
            if app.notice_glass_draft().1 == text {
                Ok(false)
            } else {
                app.notice_glass_set_source_name(text.to_string());
                Ok(true)
            }
        }
        _ => Err("不支持的通知来源设置".to_string()),
    }
}

/// 通知来源操作：`notice_authorize_source`、`notice_revoke_source`、
/// `notice_copy_path`。授权/撤销的校验与执行委托给现有 `Bridge`，失败时返回
/// 后端原始错误并同步保存到宿主提示。复制只针对当前已授权来源，并写入
/// `ctx` 的剪贴板；返回值为连接文件路径字符串，不读取文件内容。
#[cfg(windows)]
pub fn notice_action(
    app: &mut App,
    ctx: &eframe::egui::Context,
    action: &str,
    value: Option<&str>,
) -> Result<Option<String>, String> {
    match action {
        "notice_authorize_source" => {
            let (source_id, display_name) = app.notice_glass_draft();
            let (source_id, display_name) = match validate_notice_source(&source_id, &display_name)
            {
                Ok(checked) => checked,
                Err(error) => {
                    app.notice_glass_set_message(error.clone());
                    return Err(error);
                }
            };
            app.notice_glass_authorize_source(source_id, display_name)?;
            Ok(Some("已授权。将凭据文件路径交给接入端。".to_string()))
        }
        "notice_revoke_source" => {
            let source_id = value
                .map(str::trim)
                .filter(|source_id| !source_id.is_empty())
                .ok_or_else(|| "缺少通知来源".to_string())?;
            app.notice_glass_revoke_source(source_id)?;
            Ok(Some("已撤销授权".to_string()))
        }
        "notice_copy_path" => {
            let source_id = value
                .map(str::trim)
                .filter(|source_id| !source_id.is_empty())
                .ok_or_else(|| "缺少通知来源".to_string())?;
            let path = app.notice_glass_copy_path(ctx, source_id)?;
            Ok(Some(path))
        }
        _ => Err("不支持的本机通知操作".to_string()),
    }
}

/// 在玻璃宿主循环中轮询本机通知。实际工作仍由 `App::poll_plugin_notices`
/// 完成（刷新正文/预览/锁屏显示并接收审批事件）；返回 `true` 表示仍有授权
/// 来源，调用方可据此 `ctx.request_repaint_after(...)`。
#[cfg(windows)]
pub fn notice_tick(app: &mut App) -> bool {
    app.poll_plugin_notices();
    app.notice_glass_has_active_bridge()
}

// ---------------------------------------------------------------- 非 Windows 安全桩

#[cfg(not(windows))]
pub fn notice_source_rows(_app: &App) -> Vec<Value> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn notice_items(_app: &App) -> Vec<Value> {
    vec![json!({
        "kind": "note",
        "tone": "muted",
        "text": "本机通知授权来源仅在 Windows 上可用。"
    })]
}

#[cfg(not(windows))]
pub fn notice_patch(_app: &mut App, _key: &str, _value: &Value) -> Result<bool, String> {
    Err("本机通知授权来源仅在 Windows 上可用".to_string())
}

#[cfg(not(windows))]
pub fn notice_action(
    _app: &mut App,
    _ctx: &eframe::egui::Context,
    _action: &str,
    _value: Option<&str>,
) -> Result<Option<String>, String> {
    Err("本机通知授权来源仅在 Windows 上可用".to_string())
}

#[cfg(not(windows))]
pub fn notice_tick(_app: &mut App) -> bool {
    false
}
