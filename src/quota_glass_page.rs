//! AI 额度玻璃页：全部连接、导入、浏览器授权和本机读取都在玻璃设置内完成。
//!
//! 页面快照只含公开字段及“是否已填写”的布尔值；密码、Cookie、访问令牌、
//! 自定义脚本正文只写不回显，也不进入错误文案、通知或日志。
use crate::app::{App, Cmd};
use crate::quota;
use crate::quota::Provider;
use crate::quota_glass::{self, Form};
use serde_json::{json, Value};

const SERVICES: &[(&str, &str, &str)] = &[
    ("deepseek", "DeepSeek", "官方 API Key，读取账户余额"),
    ("opencodego", "OpenCode GO", "官方 API Key，读取 Go 套餐额度"),
    ("minimax", "MiniMax", "API Key + 区域，读取 Coding Plan 额度"),
    ("glm", "智谱 GLM", "API Key + 区域，读取 Coding Plan；旧 ZCode 可重连"),
    ("relay", "中转站", "API Key / 访问令牌 / 自定义脚本；New API、One API、Sub2API、通用站"),
    ("workbuddy", "WorkBuddy", "本机客户端、默认浏览器登录或官网用量页"),
    ("grokbot", "Grok Bot", "浏览器 OAuth、默认本机安装或登录文件导入"),
    ("gemini", "Gemini", "Chrome 原生连接，或 Google 邮箱 + 手动 Cookie"),
    ("doubao", "豆包", "浏览器登录、本机客户端导入，或手动 Cookie"),
    ("kiro", "Kiro", "本机登录目录或导入登录 JSON；核验用户与额度"),
    ("antigravity", "Antigravity", "读取当前官方 CLI 登录账号的额度"),
    ("claude", "Claude", "Claude 桌面基本地记录、Code 本地采集或用量 JSON"),
    ("codex", "Codex", "从 Codex CLI 登录文件导入并读取额度"),
    ("kimi", "Kimi", "从 Kimi CLI 登录文件导入并读取额度"),
];

fn text(value: &Value) -> Result<&str, String> {
    value.as_str().ok_or_else(|| String::from("表单需要文本值"))
}

fn is_checked(app: &App) -> Result<(), String> {
    if !app.module_on(crate::app::QUOTA_PAGE) {
        return Err("AI 额度模块已关闭".into());
    }
    if !app.quota.glass.open {
        return Err("请先打开账号连接表单".into());
    }
    if app.quota.glass.is_busy() {
        return Err("正在验证凭据，请等待完成或先取消连接".into());
    }
    Ok(())
}

fn default_login_mode(provider: Provider) -> &'static str {
    match provider {
        Provider::GrokBot => "browser",
        Provider::WorkBuddy => if cfg!(windows) { "auto" } else { "local" },
        Provider::Gemini | Provider::Doubao => if cfg!(windows) { "browser" } else { "cookie" },
        _ => "auto",
    }
}

fn action_item(
    action: &str,
    value: Option<&str>,
    label: &str,
    desc: &str,
    button: &str,
    tone: &str,
    disabled: bool,
) -> Value {
    let mut item = json!({
        "kind": "action", "action": action, "label": label, "desc": desc,
        "button": button, "disabled": disabled,
    });
    if let Some(value) = value {
        item["value"] = json!(value);
    }
    if !tone.is_empty() {
        item["tone"] = json!(tone);
    }
    item
}

fn note_item(message: &str, tone: &str) -> Value {
    json!({"kind": "note", "text": message, "tone": tone})
}

#[allow(clippy::too_many_arguments)]
fn text_item(
    key: &str,
    label: &str,
    desc: &str,
    value: &str,
    placeholder: &str,
    max_length: usize,
    disabled: bool,
) -> Value {
    json!({
        "kind": "text", "key": key, "label": label, "desc": desc, "value": value,
        "placeholder": placeholder, "max_length": max_length, "disabled": disabled,
    })
}

#[allow(clippy::too_many_arguments)]
fn secret_item(
    key: &str,
    label: &str,
    desc: &str,
    placeholder: &str,
    max_length: usize,
    configured: bool,
    textarea: bool,
    disabled: bool,
) -> Value {
    let mut item = json!({
        "kind": "text", "key": key, "label": label, "desc": desc, "value": "",
        "placeholder": placeholder, "max_length": max_length, "secret": true,
        "configured": configured, "disabled": disabled,
    });
    if textarea {
        item["textarea"] = json!(true);
    }
    item
}

fn segmented_item(
    key: &str,
    label: &str,
    desc: &str,
    value: &str,
    options: &[(&str, &str)],
    disabled: bool,
) -> Value {
    let options: Vec<Value> = options.iter().map(|(value, label)| json!({"value": value, "label": label})).collect();
    json!({
        "kind": "segmented", "key": key, "label": label, "desc": desc,
        "value": value, "options": options, "disabled": disabled,
    })
}

fn relay_label(key: &str) -> &'static str {
    match key {
        "auto" => "自动识别",
        "newapi" => "New API",
        "oneapi" => "One API",
        "sub2api" => "Sub2API",
        "general" => "通用中转",
        "user_token" => "访问令牌",
        "custom" => "自定义脚本",
        _ => "未知方式",
    }
}

/// 把 AI 额度页投影成页面快照。任何密钥、Cookie、访问令牌或脚本正文都不会进入返回值。
pub fn quota_page(app: &App) -> Value {
    let on = app.module_on(crate::app::QUOTA_PAGE);
    let form: &Form = &app.quota.glass;
    let provider = form.provider;
    let connecting = form.is_busy();
    let locked = !on || connecting;
    let target_account = form.target.as_deref().and_then(|id| app.quota.config.accounts.iter().find(|a| a.id == id));

    let mut rows = Vec::new();
    for account in &app.quota.config.accounts {
        let name = if account.alias.trim().is_empty() { account.provider.display_name() } else { account.alias.as_str() };
        let selected = app.quota.config.selected == account.id;
        let mut actions = Vec::new();
        actions.push(json!({"action":"quota_enable","value":account.id,"label":if account.enabled {"暂停监控"} else {"恢复监控"},"disabled":connecting}));
        actions.push(json!({"action":"quota_pin","value":account.id,"label":if account.pinned {"取消常驻"} else {"常驻岛上"},"disabled":connecting}));
        if account.enabled && !selected {
            actions.push(json!({"action":"quota_select","value":account.id,"label":"设为当前","disabled":connecting}));
        }
        if quota_glass::reconnectable(account) {
            actions.push(json!({"action":"quota_connect_open","value":account.id,"label":"重连","disabled":connecting || !on}));
        }
        actions.push(json!({"action":"quota_remove","value":account.id,"label":"移除","tone":"danger","disabled":connecting}));
        rows.push(json!({
            "id": account.id, "title": name, "subtitle": account.provider.display_name(),
            "meta": if selected {"当前 · 已启用"} else if account.enabled {"已启用"} else {"已暂停"},
            "tone": if account.enabled {"ok"} else {"muted"}, "active": selected, "actions": actions,
        }));
    }
    let busy = !app.quota.busy.is_empty();
    let mut account_items = vec![
        json!({"kind":"list","key":"quota-account-list","rows":rows,"empty":"还没有额度账号。请从下方添加：支持 API Key、浏览器 OAuth、Cookie、本机账号和登录文件导入。"}),
        json!({"kind":"action","action":"quota_refresh","label":"刷新额度","desc":"重新读取所有已启用账号的剩余额度。","button":"刷新","disabled":!on || busy || connecting,"busy":busy}),
        json!({"kind":"action","action":"quota_discover","label":"识别本机账号","desc":"扫描 Codex、Kimi、Claude、Grok Bot 与 Kiro 的默认本机登录；只添加能够识别的账号。","button":"识别","disabled":!on || connecting}),
    ];
    if !app.quota.note.is_empty() && !(form.open && app.quota.note == form.status.as_deref().unwrap_or("")) {
        account_items.push(note_item(&app.quota.note, "muted"));
    }

    let mut items: Vec<Value> = Vec::new();
    if !form.open {
        items.push(action_item(
            "quota_connect_open",
            None,
            "添加额度账号",
            "在此完成所有连接方式：API Key、中转访问令牌/自定义脚本、浏览器 OAuth、Cookie、本机账号与登录文件导入。凭据只写不回显。",
            "添加账号",
            "primary",
            !on || connecting,
        ));
    } else {
        if let Some(target) = form.target.as_deref() {
            let shown = if form.target_alias.trim().is_empty() { target } else { form.target_alias.as_str() };
            items.push(note_item(
                &format!("正在重新连接「{shown}」。验证通过后会替换凭据并保留原账号的监控、常驻等偏好；失败不会删除或改写原账号凭据。"),
                "info",
            ));
        } else {
            let options: Vec<Value> = SERVICES.iter().map(|(value, label, desc)| json!({
                "value": value, "label": label, "desc": desc,
            })).collect();
            items.push(json!({
                "kind":"choice_cards", "key":"quota_form_provider", "label":"服务类型",
                "desc":"选择一个服务。API Key、浏览器授权、Cookie、本机账号与登录文件导入均在本页完成，无需切换到其他设置页。",
                "value": quota_glass::provider_key(provider), "options": options,
                "columns": 3, "disabled": locked,
            }));
            items.push(note_item(
                "旧 ZCode 体验账号请在账号列表点「重连」，使用智谱 GLM Coding Plan 的 API Key 完成迁移；其他账号直接选对应服务新增。",
                "muted",
            ));
        }

        items.push(text_item(
            "quota_form_alias",
            "账号别名",
            "可选。留空使用服务名称；重连时留空沿用原别名。",
            &form.alias,
            "例如 主力账号",
            48,
            locked,
        ));

        let target_old = target_account.map(|account| account.provider);
        if provider.api_key() && provider != Provider::NewApi {
            match provider {
                Provider::MiniMax => {
                    items.push(segmented_item(
                        "quota_form_region",
                        "账号区域",
                        "按账号所属区域读取 Coding Plan 额度；密钥不会跨区自动重试。",
                        &form.region,
                        &[("cn", "中国区"), ("global", "国际区")],
                        locked,
                    ));
                    items.push(note_item("读取 MiniMax Coding Plan 额度，不查询按量 API 余额。", "muted"));
                }
                Provider::Glm => {
                    items.push(segmented_item(
                        "quota_form_region",
                        "账号区域",
                        "按账号所属区域验证 Coding Plan API Key；密钥不会跨区自动重试。",
                        &form.region,
                        &[("cn", "中国区"), ("global", "国际区")],
                        locked,
                    ));
                    items.push(action_item(
                        "quota_open_glm_console",
                        None,
                        if form.region == "global" { "获取国际区 GLM Coding Plan API Key" } else { "获取中国区 GLM Coding Plan API Key" },
                        if form.region == "global" { "打开 z.ai 控制台的 API Key 页面；请使用 GLM Coding Plan 套餐 Key。" } else { "打开智谱开放平台个人编程套餐页；请使用 GLM Coding Plan 套餐 Key。" },
                        "打开官方控制台",
                        "",
                        locked,
                    ));
                    items.push(note_item("只填写 GLM Coding Plan 套餐 Key；旧 ZCode 体验额度请到官方客户端查看，不会迁移成 GLM API Key。", "muted"));
                }
                Provider::OpenCodeGo => items.push(note_item("读取 OpenCode GO 套餐使用率，不包含 Zen 余额。", "muted")),
                Provider::DeepSeek => items.push(note_item("验证 DeepSeek API Key 并读取官方账户余额；凭据仅在本机加密保存。", "muted")),
                _ => items.push(note_item("填写官方 API Key 后验证并读取一次额度。", "muted")),
            }
            let (label, placeholder) = match provider {
                Provider::MiniMax => ("MiniMax API Key", "粘贴 MiniMax API Key"),
                Provider::Glm => ("GLM Coding Plan API Key", "粘贴 GLM Coding Plan 套餐 Key"),
                Provider::OpenCodeGo => ("OpenCode GO API Key", "粘贴 OpenCode GO API Key"),
                Provider::DeepSeek => ("DeepSeek API Key", "粘贴 DeepSeek API Key"),
                _ => ("API Key", "粘贴 API Key"),
            };
            items.push(secret_item(
                "quota_form_secret",
                label,
                "只写入应用内存并随本次连接提交；验证通过后加密保存到系统凭据管理器。页面快照、日志和通知均不回显，关闭或取消会丢弃草稿。",
                placeholder,
                8192,
                !form.secret.is_empty(),
                false,
                locked,
            ));
        } else if provider == Provider::NewApi {
            let fixed_relay = target_old.filter(|old| *old != Provider::NewApi);
            let all_relay = [
                ("auto", "自动识别"), ("newapi", "New API"), ("oneapi", "One API"),
                ("sub2api", "Sub2API"), ("general", "通用中转"), ("user_token", "访问令牌"),
                ("custom", "自定义脚本"),
            ];
            let relay_options: Vec<(&str, &str)> = if let Some(old) = fixed_relay {
                let fixed = quota_glass::relay_key(old).unwrap_or("auto");
                vec![(fixed, relay_label(fixed))]
            } else {
                all_relay.to_vec()
            };
            let fixed_site = fixed_relay.is_some();
            items.push(segmented_item(
                "quota_form_relay_mode",
                "站点类型与认证方式",
                "自动识别会探测常见站点接口，也可手动指定。访问令牌用于 New API 用户侧余额；自定义脚本适用于非标准接口。重连旧站点时沿用原站点类型。",
                &form.relay_mode,
                &relay_options,
                locked || fixed_site,
            ));
            let source_desc = if fixed_site {
                "重连沿用该账号原来的站点地址；更换站点请收起后重新添加账号。"
            } else {
                "填写完整网址，例如 https://relay.example.com；只连接这个地址，不读取浏览器 Cookie。"
            };
            items.push(text_item(
                "quota_form_source",
                "站点地址",
                source_desc,
                &form.source,
                "https://relay.example.com",
                2048,
                locked || fixed_site,
            ));

            let saved_custom = if form.relay_mode == "custom" {
                target_account.filter(|account| account.provider == Provider::RelayCustom)
                    .and_then(quota::api::custom_credentials)
            } else {
                None
            };
            if form.relay_mode == "custom" {
                items.push(note_item(
                    "自定义脚本从站点接口计算额度。脚本正文、API Key 与访问令牌都可能含凭据：仅以密码框提交一次，不进入页面快照、通知或日志；重连时留空沿用已保存值，新账号脚本留空使用内置默认模板。",
                    "muted",
                ));
                let key_configured = !form.secret.is_empty() || saved_custom.as_ref().is_some_and(|credential| !credential.api_key.is_empty());
                items.push(secret_item(
                    "quota_form_secret",
                    "API Key（脚本可选）",
                    "脚本需要 API Key 时填写；不鉴权的站点可留空。重连留空沿用已保存值。",
                    "输入 API Key（可选）",
                    8192,
                    key_configured,
                    false,
                    locked,
                ));
                let token_configured = !form.access_token.is_empty() || saved_custom.as_ref().is_some_and(|credential| !credential.access_token.is_empty());
                items.push(secret_item(
                    "quota_form_access_token",
                    "访问令牌（脚本可选）",
                    "部分站点的自定义脚本使用 Access Token；只写不回显。重连留空沿用已保存值。",
                    "输入 Access Token（可选）",
                    8192,
                    token_configured,
                    false,
                    locked,
                ));
                items.push(text_item(
                    "quota_form_user_id",
                    "脚本用户 ID（可选）",
                    "脚本需要用户 ID 时填写；不是 New API 用户令牌所需的纯数字 ID 时可留空或自由填写。",
                    &form.user_id,
                    "脚本变量 user_id，可留空",
                    256,
                    locked,
                ));
                let script_configured = !form.script.is_empty() || saved_custom.as_ref().is_some_and(|credential| !credential.script.is_empty());
                items.push(secret_item(
                    "quota_form_script",
                    "查询脚本",
                    "支持多行脚本，Ctrl+Enter 暂存。正文只写不回显；重连留空沿用已保存脚本，新账号留空使用内置默认脚本。",
                    "留空使用内置默认脚本",
                    65536,
                    script_configured,
                    true,
                    locked,
                ));
            } else if form.relay_mode == "user_token" {
                items.push(note_item("访问令牌方式读取 New API 用户侧余额；请同时填写个人资料中的纯数字用户 ID。", "muted"));
                items.push(secret_item(
                    "quota_form_secret",
                    "访问令牌",
                    "粘贴 New API 用户 Access Token（不是 API Key）。只写不回显，验证通过后加密保存。",
                    "粘贴用户 Access Token",
                    8192,
                    !form.secret.is_empty(),
                    false,
                    locked,
                ));
                items.push(text_item(
                    "quota_form_user_id",
                    "用户 ID",
                    "New API 个人资料中的数字用户 ID，与访问令牌一起验证；不超过 32 位纯数字。",
                    &form.user_id,
                    "例如 1234",
                    32,
                    locked,
                ));
            } else {
                let mode_desc = match form.relay_mode.as_str() {
                    "auto" => "自动识别会探测常见接口；验证成功一次后记住站点类型。",
                    "newapi" => "按 New API 的接口验证站点与密钥。",
                    "oneapi" => "按 One API 的接口验证站点与密钥。",
                    "sub2api" => "按 Sub2API 的接口验证站点与密钥。",
                    _ => "按通用中转站接口验证站点余额。",
                };
                items.push(note_item(mode_desc, "muted"));
                let label = if form.relay_mode == "user_token" { "访问令牌" } else { "API Key" };
                let placeholder = if form.relay_mode == "user_token" { "粘贴用户 Access Token" } else { "粘贴中转站 API Key" };
                items.push(secret_item(
                    "quota_form_secret",
                    label,
                    "只写入应用内存并随本次连接提交；验证通过后加密保存到系统凭据管理器。页面快照、日志和通知均不回显。",
                    placeholder,
                    8192,
                    !form.secret.is_empty(),
                    false,
                    locked,
                ));
            }

            let source_ready = !form.source.trim().is_empty();
            let can_start = match form.relay_mode.as_str() {
                "custom" => source_ready,
                "user_token" => {
                    let uid = form.user_id.trim();
                    source_ready && !form.secret.trim().is_empty() && !uid.is_empty()
                        && uid.len() <= 32 && uid.bytes().all(|byte| byte.is_ascii_digit())
                }
                "auto" | "newapi" | "oneapi" | "sub2api" | "general" => source_ready && !form.secret.trim().is_empty(),
                _ => false,
            };
            let button = if form.target.is_some() { "验证并重连" } else { "验证并连接" };
            items.push(action_item(
                "quota_connect_start",
                None,
                if form.target.is_some() { "验证并重连中转站" } else { "验证并连接中转站" },
                "先验证凭据并读取一次额度；成功后立即保存，失败时不改动已有账号。自定义脚本的凭据与正文留空时沿用该账号已保存值。",
                button,
                "primary",
                locked || !can_start,
            ));
        } else if provider == Provider::WorkBuddy {
            let modes: Vec<(&str, &str)> = if cfg!(windows) {
                vec![("auto", "自动识别"), ("local", "本机客户端"), ("browser", "浏览器登录")]
            } else {
                vec![("local", "本机客户端")]
            };
            items.push(segmented_item(
                "quota_form_login_mode",
                "连接方式",
                "自动识别优先复用本机 WorkBuddy 客户端登录，失败时再打开默认浏览器授权。Windows 支持浏览器登录；其他平台可使用本机客户端或官网用量页。",
                &form.login_mode,
                &modes,
                locked,
            ));
            items.push(note_item(
                "读取官网个人账号积分，不需要扩展。浏览器登录会打开默认浏览器并等待你完成官网登录；登录会话仅在验证成功后加密保存在本机，不会出现在页面快照、通知或日志中。",
                "muted",
            ));
            items.push(action_item(
                "quota_open_workbuddy_usage",
                None,
                "打开 WorkBuddy 官网用量页",
                "在默认浏览器打开发卡官网用量页，可先确认登录账号与当前积分。",
                "打开官网用量页",
                "",
                locked,
            ));
            let desc = match form.login_mode.as_str() {
                "local" => "读取本机 WorkBuddy 客户端登录态并验证积分。",
                "browser" => "打开默认浏览器完成 WorkBuddy 官网登录，授权后自动添加或重连账号。",
                _ => "先尝试本机登录；未能识别时打开默认浏览器完成官网登录。",
            };
            items.push(action_item(
                "quota_connect_start",
                None,
                if form.target.is_some() { "登录并重连 WorkBuddy" } else { "登录并连接 WorkBuddy" },
                desc,
                "登录并连接",
                "primary",
                locked,
            ));
        } else if provider == Provider::Gemini {
            let modes: Vec<(&str, &str)> = if cfg!(windows) {
                vec![("browser", "Chrome 原生连接"), ("cookie", "手动 Cookie")]
            } else {
                vec![("cookie", "手动 Cookie")]
            };
            items.push(segmented_item(
                "quota_form_login_mode",
                "连接方式",
                "Chrome 原生连接仅支持 Windows，需 Chrome 144+ 且已登录 Gemini；其他平台或无法开启远程调试时，使用 Google 邮箱 + 手动 Cookie。",
                &form.login_mode,
                &modes,
                locked,
            ));
            items.push(text_item(
                "quota_form_gemini_email",
                "Google 邮箱",
                "手动 Cookie 连接必填；Chrome 原生连接在多个账号页面并存时用于定位目标账号。",
                &form.gemini_email,
                "name@example.com",
                320,
                locked,
            ));
            if form.login_mode == "browser" && cfg!(windows) {
                items.push(note_item(
                    "使用 Chrome 原生连接：请确认 Chrome 144+ 已登录 Gemini，并在 chrome://inspect/#remote-debugging 允许远程调试。Chrome 会请求浏览器会话访问权限；连接时只读取 Gemini 登录并验证额度，完成后断开，后续仅用本机加密会话刷新。若无法授权或平台不是 Windows，请切换到“手动 Cookie”。",
                    "muted",
                ));
            } else {
                items.push(note_item(
                    "手动 Cookie 连接：在桌面浏览器打开 gemini.google.com/usage 并登录，按 F12 打开 Network，刷新后选择 gemini.google.com 用量页的文档请求，复制完整 Cookie 请求头（单行）粘贴到下方。",
                    "muted",
                ));
            }
            items.push(action_item(
                "quota_open_gemini_usage",
                None,
                "打开 Gemini 用量页",
                "在默认浏览器打开 Gemini 用量页，便于登录或提取单行 Cookie 请求头。",
                "打开 Gemini 用量页",
                "",
                locked,
            ));
            if form.login_mode == "cookie" {
                items.push(secret_item(
                    "quota_form_gemini_cookie",
                    "Cookie 请求头",
                    "只写不回显，不进入快照、通知或日志。请粘贴完整的一行 Cookie 请求头（可包含 Cookie: 前缀），不要包含换行。验证成功后由本机加密会话保存，不在页面保留草稿。",
                    "粘贴完整的一行 Cookie 请求头",
                    32768,
                    !form.gemini_cookie.is_empty(),
                    true,
                    locked,
                ));
            }
            let valid_mode = if cfg!(windows) { matches!(form.login_mode.as_str(), "browser" | "cookie") } else { form.login_mode == "cookie" };
            let can_start = valid_mode && if form.login_mode == "cookie" {
                !form.gemini_email.trim().is_empty() && !form.gemini_cookie.trim().is_empty()
            } else {
                true
            };
            let (label, button, desc) = if form.login_mode == "browser" {
                (if form.target.is_some() { "重新连接 Gemini（Chrome）" } else { "连接已登录的 Chrome" }, "连接 Chrome", "打开/连接本机 Chrome 原生调试会话，沿用已登录的 Gemini 账号验证额度；成功后加密保存续期会话。")
            } else {
                (if form.target.is_some() { "验证并重连 Gemini" } else { "验证并连接 Gemini" }, "验证并连接", "用填写的邮箱与单行 Cookie 请求头验证 Gemini 登录，验证成功才替换或新增账号。")
            };
            items.push(action_item("quota_connect_start", None, label, desc, button, "primary", locked || !can_start));
        } else if provider == Provider::Doubao {
            let modes: Vec<(&str, &str)> = if cfg!(windows) {
                vec![("browser", "浏览器登录"), ("local", "本机客户端"), ("cookie", "手动 Cookie")]
            } else {
                vec![("cookie", "手动 Cookie")]
            };
            items.push(segmented_item(
                "quota_form_login_mode",
                "连接方式",
                "浏览器登录会打开独立窗口完成豆包官网登录；也可导入本机豆包客户端登录。浏览器与本机导入仅支持 Windows，其他平台可使用手动 Cookie。",
                &form.login_mode,
                &modes,
                locked,
            ));
            if form.login_mode == "cookie" {
                items.push(note_item(
                    "手动 Cookie 连接：在豆包官网登录并打开额度页，按 F12 打开 Network，选择额度请求并复制完整 Cookie 请求头（单行）粘贴到下方。",
                    "muted",
                ));
                items.push(secret_item(
                    "quota_form_doubao_cookie",
                    "Cookie 请求头",
                    "只写不回显，不进入快照、通知或日志。请粘贴完整的一行 Cookie 请求头，不要包含换行；验证成功后才会保存账号。",
                    "粘贴完整的一行 Cookie 请求头",
                    32768,
                    !form.doubao_cookie.is_empty(),
                    true,
                    locked,
                ));
            } else if form.login_mode == "local" {
                items.push(note_item(
                    "读取本机豆包客户端登录态（仅 Windows）；无需扩展，请确认客户端已登录。登录会话仅在验证成功后加密保存在本机。",
                    "muted",
                ));
            } else {
                items.push(note_item(
                    "将打开独立浏览器窗口完成豆包官网登录（仅 Windows），无需安装扩展。登录会话仅在验证成功后加密保存在本机，不进入快照、通知或日志。",
                    "muted",
                ));
            }
            items.push(action_item(
                "quota_open_doubao_quota",
                None,
                "打开豆包额度页",
                "在默认浏览器打开豆包官网会员额度页，可先确认登录与当前额度。",
                "打开豆包额度页",
                "",
                locked,
            ));
            let mode_ok = if cfg!(windows) { matches!(form.login_mode.as_str(), "browser" | "local" | "cookie") } else { form.login_mode == "cookie" };
            let can_start = mode_ok && if form.login_mode == "cookie" { !form.doubao_cookie.trim().is_empty() } else { true };
            let (label, sub, desc) = match form.login_mode.as_str() {
                "local" => (if form.target.is_some() { "从本机客户端重连豆包" } else { "从本机客户端导入豆包" }, "验证并连接", "读取本机豆包客户端登录并验证额度；成功后添加账号或替换原账号凭据。"),
                "browser" => (if form.target.is_some() { "浏览器登录并重连豆包" } else { "浏览器登录并连接豆包" }, "浏览器登录", "打开独立窗口等待豆包官网登录；成功后自动添加账号或重连。"),
                _ => (if form.target.is_some() { "验证 Cookie 并重连豆包" } else { "验证 Cookie 并连接豆包" }, "验证并连接", "用填写的完整 Cookie 请求头验证豆包登录；验证成功才保存。"),
            };
            items.push(action_item("quota_connect_start", None, label, desc, sub, "primary", locked || !can_start));
        } else if provider == Provider::GrokBot {
            items.push(note_item(
                "Grok Bot 支持浏览器 OAuth 或导入本机/其他登录文件。浏览器登录由默认浏览器打开官方授权页，应用后台轮询官方授权状态，不接收本机回环回调，也不读取其他浏览器 Cookie；验证成功后自动添加或重连。等待期间可取消，取消或离开设置页后不会保存新授权。已有 Grok Build 账号也可继续使用，浏览器授权支持自动续期。",
                "muted",
            ));
            items.push(action_item(
                "quota_login_browser",
                None,
                "浏览器登录（OAuth）",
                "打开默认浏览器完成 Grok Bot 授权，并在本机等待回调；成功后自动添加或重连账号。浏览器未自动打开时，本次动作返回的授权地址会交由系统浏览器打开，请检查默认浏览器设置后重试。",
                "浏览器登录",
                "primary",
                locked,
            ));
            items.push(action_item(
                "quota_import_local",
                None,
                "从本机导入",
                "只从默认 Grok Bot 安装读取已登录账号；不会使用下方路径。请先安装 Grok Bot 并登录。",
                "导入本机账号",
                "",
                locked,
            ));
            let default_path = quota::grok::native_path().map(|path| path.to_string_lossy().into_owned()).unwrap_or_default();
            items.push(text_item(
                "quota_form_file_path",
                "登录文件路径（可选）",
                "仅“导入登录文件”使用：填写其他 Grok Bot 登录 JSON 的完整路径；要从默认安装导入请点上方“从本机导入”。",
                &form.file_path,
                if default_path.is_empty() { "留空时由“从本机导入”探测默认安装目录" } else { default_path.as_str() },
                4096,
                locked,
            ));
            items.push(action_item(
                "quota_import_file",
                None,
                "导入登录文件",
                if form.target.is_some() {
                    "读取上方路径对应的 Grok Bot 登录 JSON 并核验原账号身份；仅更新原账号的登录来源，不新增账号。身份不一致或无法核验时不改动配置。"
                } else {
                    "读取上方路径对应的 Grok Bot 登录 JSON 并验证账号；成功后按身份去重导入，不修改其他账号。"
                },
                "验证并导入",
                "",
                locked || form.file_path.trim().is_empty(),
            ));
        } else if provider == Provider::Kiro {
            items.push(note_item(
                "只读识别 Kiro 登录缓存并核验用户身份，显示套餐、有效试用、赠送/加购点数与单独的超额上限。不会自动续期；登录过期请在 Kiro 重新登录后再次连接。",
                "muted",
            ));
            items.push(action_item(
                "quota_connect_mode",
                Some("local"),
                "连接本机 Kiro",
                "查找默认 Kiro 登录目录并只读核验账号与额度；即使下方填了路径也会使用本机默认登录。",
                "连接本机 Kiro",
                "primary",
                locked,
            ));
            items.push(text_item(
                "quota_form_file_path",
                "Kiro 登录 JSON 路径",
                "导入其他登录文件时填写完整路径；重连时默认预填该账号原登录路径。",
                &form.file_path,
                "例如 C:\\Users\\you\\.kiro\\kiro-auth-token.json",
                4096,
                locked,
            ));
            items.push(action_item(
                "quota_import_file",
                None,
                "从登录文件导入 Kiro",
                "读取上方路径的登录 JSON；核验用户身份并检查同一用户不重复添加，成功后读取额度。",
                "验证并导入",
                "",
                locked || form.file_path.trim().is_empty(),
            ));
        } else if provider == Provider::Antigravity {
            items.push(note_item(
                "读取当前 Antigravity CLI 登录账号的额度。请先安装官方 CLI 并在终端完成官方登录；连接本机 CLI 只读取现有登录，不需要 API Key，也不会在玻璃页保存额外凭据。",
                "muted",
            ));
            items.push(action_item(
                "quota_connect_antigravity",
                None,
                if form.target.is_some() { "重新连接本机 CLI" } else { "连接本机 CLI" },
                "重新探测官方 CLI 的当前登录并读出一次额度；失败不会改动已有账号，成功后会添加或重新绑定本机来源。",
                "连接本机 CLI",
                "primary",
                locked,
            ));
            items.push(action_item(
                "quota_open_antigravity_install",
                None,
                "安装或更新 Antigravity CLI",
                "在默认浏览器打开官方安装文档；安装并登录 CLI 后回到本页重新连接。",
                "打开安装文档",
                "",
                locked,
            ));
        } else if provider == Provider::Claude {
            items.push(note_item(
                "Claude 不向官方发送查询请求：可读取 Claude 桌面基本地用量记录，或为 Claude Code 启用官方状态栏本地采集（已有自定义状态栏不覆盖）。仅网页版没有本地记录，需要先在对应桌面版/CLI 使用，或导入本机用量 JSON。",
                "muted",
            ));
            items.push(action_item(
                "quota_import_claude",
                Some("desktop"),
                "读取 Claude 桌面版本地记录",
                "从本机 Claude 桌面版用量缓存读取额度与重置时间；缓存不可用时显示未知。",
                "读取桌面版",
                "primary",
                locked,
            ));
            items.push(action_item(
                "quota_import_claude",
                Some("code"),
                "启用 Claude Code 本地采集",
                "配置 Claude Code 官方状态栏输出并在本机采集用量；以后使用 Claude Code 即更新。",
                "启用本地采集",
                "",
                locked,
            ));
            items.push(text_item(
                "quota_form_file_path",
                "本地用量 JSON 路径（可选）",
                "仅“导入本地用量 JSON”使用；从特定位置导入时填写完整路径。",
                &form.file_path,
                "例如 C:\\Users\\you\\.claude\\usage.json",
                4096,
                locked,
            ));
            items.push(action_item(
                "quota_import_file",
                None,
                "导入本地用量 JSON",
                if form.target.is_some() {
                    "读取上方路径并核验是否为原 Claude 账号的本地记录；仅更新原账号来源，不新增账号。无法确认身份时不改动配置。"
                } else {
                    "读取上方路径的本地用量记录；解析并校验账号身份后添加 Claude 账号，不修改其他账号。"
                },
                "验证并导入",
                "",
                locked || form.file_path.trim().is_empty(),
            ));
        } else if matches!(provider, Provider::Codex | Provider::Kimi) {
            let (service, hint) = if provider == Provider::Codex {
                ("Codex", "默认登录文件是 ~/.codex/auth.json（设置 CODEX_HOME 时位于其下 auth.json）。")
            } else {
                ("Kimi", "可填写 ~/.kimi/credentials/kimi-code.json 或 ~/.kimi-code/credentials/kimi-code.json；其他登录文件也可导入。")
            };
            items.push(note_item(
                &format!("{service} 只从本机登录 JSON 读取，不在玻璃页发起登录或保存新密钥。请先在 {service} CLI 完成登录，再填写登录文件路径并导入；也可用账号区的“识别本机账号”自动扫描默认位置。{hint}"),
                "muted",
            ));
            items.push(text_item(
                "quota_form_file_path",
                &format!("{service} 登录 JSON 路径"),
                "填写已有登录/凭据 JSON 的完整路径；重连时默认预填原账号路径。",
                &form.file_path,
                if provider == Provider::Codex { "例如 C:\\Users\\you\\.codex\\auth.json" } else { "例如 C:\\Users\\you\\.kimi\\credentials\\kimi-code.json" },
                4096,
                locked,
            ));
            items.push(action_item(
                "quota_import_file",
                None,
                &format!("导入 {service} 登录文件"),
                if form.target.is_some() {
                    "读取上方路径并核验新登录文件与原账号身份一致；仅更新原账号的登录来源，不新增账号。身份不一致或无法核验时不改动配置。"
                } else {
                    "读取上方路径的登录 JSON，按账号身份去重并添加；成功后立即读取一次额度。"
                },
                "验证并导入",
                "primary",
                locked || form.file_path.trim().is_empty(),
            ));
        } else {
            items.push(note_item("ZCode 旧版体验账号请在账号列表点“重连”，由智谱 GLM Coding Plan API Key 完成后续连接。", "muted"));
        }

        if connecting {
            items.push(action_item(
                "quota_connect_cancel",
                None,
                "正在验证或等待授权",
                "可以取消本次连接。取消会立即结束本页等待、清空草稿凭据并丢弃后台迟到回执；不会写入或删除任何已保存凭据。",
                "取消连接",
                "danger",
                false,
            ));
        } else {
            items.push(action_item(
                "quota_connect_reset",
                None,
                "清空表单",
                "清空未提交的凭据与字段；重连时恢复原账号预填信息，不会改动已保存凭据。",
                "重置",
                "",
                false,
            ));
            items.push(action_item(
                "quota_connect_close",
                None,
                "收起表单",
                "关闭并丢弃草稿凭据；不会删除已有账号。",
                "收起",
                "",
                false,
            ));
        }
        if let Some(status) = form.status.as_deref() {
            let tone = if form.status_tone == "error" { "danger" } else if form.status_tone == "ok" { "ok" } else if form.status_tone == "warn" { "warn" } else { "info" };
            items.push(note_item(status, tone));
        }
    }

    json!({"id":"ai","title":"AI 额度","subtitle":"管理岛上的余额与额度账号；所有连接、授权、导入和重连都在玻璃设置内完成。","sections":[
        {"id":"quota-account-section","title":"额度账号","items":account_items},
        {"id":"quota-connect-section","title":"连接或重连账号","hint":"凭据只写不回显，不进入页面快照、日志或通知。","items":items},
        {"id":"quota-appearance","title":"岛上显示","items":[
            {"kind":"switch","key":"quota_compact","label":"紧凑额度显示","desc":"收缩岛上额度区域的文字和间距。","value":app.quota.config.compact,"disabled":!on}
        ]}
    ]})
}

/// 处理 `quota_form_*` 草稿字段，以及服务选择键。只返回是否变更，不回传或记录字段值。
pub fn glass_patch(app: &mut App, key: &str, value: &Value) -> Result<bool, String> {
    if !key.starts_with("quota_form_") && key != "quota_form_provider" {
        return Err("不支持这个额度表单字段".into());
    }
    is_checked(app)?;
    let clean = text(value)?;
    let target_provider = app.quota.glass.target.as_deref()
        .and_then(|id| app.quota.config.accounts.iter().find(|account| account.id == id))
        .map(|account| account.provider);
    let form = &mut app.quota.glass;
    let mut changed = false;
    match key {
        "quota_form_provider" => {
            if form.target.is_some() {
                return Err("重连时不能更换服务类型；请收起表单后重新添加".into());
            }
            let Some(provider) = quota_glass::provider_from_key(clean) else {
                return Err("不支持这个服务类型".into());
            };
            if provider == Provider::ZCode {
                return Err(quota::ZCODE_RECONNECT.into());
            }
            if form.provider != provider {
                form.provider = provider;
                form.relay_mode = "auto".into();
                form.region = "cn".into();
                form.login_mode = default_login_mode(provider).into();
                form.source.clear();
                form.user_id.clear();
                form.file_path.clear();
                form.gemini_email.clear();
                form.clear_secrets();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_relay_mode" => {
            if form.provider != Provider::NewApi {
                return Err("只有中转站账号需要选择站点类型与认证方式".into());
            }
            if !matches!(clean, "auto" | "newapi" | "oneapi" | "sub2api" | "general" | "user_token" | "custom") {
                return Err("不支持的中转站认证方式".into());
            }
            if let Some(old) = target_provider {
                if old != Provider::NewApi && clean != quota_glass::relay_key(old).unwrap_or("auto") {
                    return Err("重连时不能更改旧站点类型；需要其他站点类型请重新添加账号".into());
                }
            }
            if form.relay_mode != clean {
                form.relay_mode = clean.into();
                form.user_id.clear();
                form.clear_secrets();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_region" => {
            if !matches!(form.provider, Provider::MiniMax | Provider::Glm) {
                return Err("只有 MiniMax 和智谱账号需要选择区域".into());
            }
            if !matches!(clean, "cn" | "global") {
                return Err("不支持的区域".into());
            }
            if form.region != clean {
                form.region = clean.into();
                form.secret.clear();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_login_mode" => {
            let provider = form.provider;
            let allowed: &[&str] = match provider {
                Provider::GrokBot => &["browser", "file"],
                Provider::WorkBuddy => if cfg!(windows) { &["auto", "local", "browser"] } else { &["local"] },
                Provider::Gemini => if cfg!(windows) { &["browser", "cookie"] } else { &["cookie"] },
                Provider::Doubao => if cfg!(windows) { &["browser", "local", "cookie"] } else { &["cookie"] },
                _ => return Err("当前服务不需要选择连接方式".into()),
            };
            if !allowed.contains(&clean) {
                return Err("当前平台不支持这个连接方式；请选择本平台可用的方式或手动 Cookie".into());
            }
            if form.login_mode != clean {
                form.login_mode = clean.into();
                form.clear_secrets();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_source" => {
            if form.provider != Provider::NewApi {
                return Err("只有中转站账号需要站点地址".into());
            }
            let source = clean.trim();
            if source.len() > 2048 {
                return Err("站点地址不能超过 2048 字节".into());
            }
            if source.chars().any(|c| c.is_whitespace() || c.is_control()) {
                return Err("站点地址不能包含空白或控制字符".into());
            }
            if target_provider.is_some_and(|old| old != Provider::NewApi) && form.source != source {
                return Err("重连沿用该账号原来的站点地址；更换站点请重新添加账号".into());
            }
            if form.source != source {
                form.source = source.into();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_user_id" => {
            let uid = clean.trim();
            if form.provider != Provider::NewApi {
                return Err("只有中转站账号需要填写用户 ID".into());
            }
            if form.relay_mode == "user_token" {
                if uid.is_empty() || uid.len() > 32 || !uid.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err("用户 ID 应为不超过 32 位的纯数字".into());
                }
            } else if form.relay_mode == "custom" {
                if uid.chars().count() > 256 || uid.chars().any(char::is_control) {
                    return Err("脚本用户 ID 不能超过 256 个字符，也不能包含控制字符".into());
                }
            } else {
                return Err("当前中转认证方式不使用用户 ID".into());
            }
            if form.user_id != uid {
                form.user_id = uid.into();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_alias" => {
            let alias = clean.trim();
            if alias.chars().count() > 48 {
                return Err("账号别名不能超过 48 个字符".into());
            }
            if alias.chars().any(char::is_control) {
                return Err("账号别名不能包含控制字符".into());
            }
            if form.alias != alias {
                form.alias = alias.into();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_secret" => {
            if !form.provider.api_key() && form.provider != Provider::NewApi {
                return Err("当前服务不使用 API Key 或访问令牌输入框".into());
            }
            if clean.is_empty() {
                return Err("请填写 API Key 或访问令牌".into());
            }
            if clean.len() > 8192 || clean.chars().any(|c| c.is_whitespace() || c.is_control()) {
                return Err("凭据格式无效，请检查是否包含空白或控制字符".into());
            }
            form.secret = clean.into();
            form.set_info("凭据已暂存到内存；点击验证按钮后才会提交，页面不会回显。");
            changed = true;
        }
        "quota_form_access_token" => {
            if form.provider != Provider::NewApi || form.relay_mode != "custom" {
                return Err("只有自定义中转脚本使用访问令牌输入框".into());
            }
            if clean.is_empty() {
                return Err("请粘贴访问令牌；重连要沿用已保存值时请保持留空".into());
            }
            if clean.len() > 8192 || clean.chars().any(|c| c.is_whitespace() || c.is_control()) {
                return Err("访问令牌格式无效，请检查是否包含空白或控制字符".into());
            }
            form.access_token = clean.into();
            form.set_info("访问令牌已暂存到内存；点击验证按钮后才会提交，页面不会回显。");
            changed = true;
        }
        "quota_form_script" => {
            if form.provider != Provider::NewApi || form.relay_mode != "custom" {
                return Err("只有自定义中转脚本使用查询脚本输入框".into());
            }
            if clean.trim().is_empty() {
                return Err("查询脚本不能为空；新账号留空会使用内置默认脚本，无需填写占位内容".into());
            }
            if clean.len() > 65536 || clean.contains('\0') {
                return Err("查询脚本不能超过 65536 字节，也不能包含 NUL 字符".into());
            }
            form.script = clean.into();
            form.set_info("查询脚本已暂存到内存；正文不会回显，也不会进入快照、通知或日志。");
            changed = true;
        }
        "quota_form_gemini_email" => {
            if form.provider != Provider::Gemini {
                return Err("只有 Gemini 需要填写 Google 邮箱".into());
            }
            let email = clean.trim();
            if email.len() > 320 || email.chars().any(char::is_control) {
                return Err("Google 邮箱格式无效".into());
            }
            if form.gemini_email != email {
                form.gemini_email = email.into();
                form.clear_status();
                changed = true;
            }
        }
        "quota_form_gemini_cookie" => {
            if form.provider != Provider::Gemini {
                return Err("当前服务不使用 Gemini Cookie".into());
            }
            let header = clean.trim();
            if header.is_empty() || header.len() > 32768 || header.bytes().any(|byte| byte < 0x20 || byte == 0x7f) {
                return Err("Cookie 请求头格式无效，请粘贴完整的一行内容，不要包含换行或控制字符".into());
            }
            form.gemini_cookie = header.into();
            form.set_info("Gemini Cookie 已暂存到内存；正文不会回显，也不会进入快照、通知或日志。点击验证按钮后才会提交。");
            changed = true;
        }
        "quota_form_doubao_cookie" => {
            if form.provider != Provider::Doubao {
                return Err("当前服务不使用豆包 Cookie".into());
            }
            let header = clean.trim();
            if header.is_empty() || header.len() > 32768 || header.bytes().any(|byte| byte < 0x20 || byte == 0x7f) {
                return Err("Cookie 请求头格式无效，请粘贴完整的一行内容，不要包含换行或控制字符".into());
            }
            form.doubao_cookie = header.into();
            form.set_info("豆包 Cookie 已暂存到内存；正文不会回显，也不会进入快照、通知或日志。点击验证按钮后才会提交。");
            changed = true;
        }
        "quota_form_file_path" => {
            if !matches!(form.provider, Provider::GrokBot | Provider::Kiro | Provider::Claude | Provider::Codex | Provider::Kimi) {
                return Err("当前服务不使用登录或用量文件路径".into());
            }
            let path = clean.trim();
            if path.len() > 4096 || path.chars().any(char::is_control) {
                return Err("登录文件路径格式无效，不能超过 4096 字节或包含控制字符".into());
            }
            if form.file_path != path {
                form.file_path = path.into();
                form.clear_status();
                changed = true;
            }
        }
        _ => return Err("不支持这个额度表单字段".into()),
    }
    Ok(changed)
}

fn open_checked(app: &mut App, provider: Provider, url: &str) -> Result<Option<String>, String> {
    if !app.module_on(crate::app::QUOTA_PAGE) {
        return Err("AI 额度模块已关闭".into());
    }
    if !app.quota.glass.open || app.quota.glass.provider != provider {
        return Err("当前表单不是对应的服务".into());
    }
    app.pending.push(Cmd::OpenUrl(url.into()));
    Ok(None)
}

/// AI 额度页动作入口。错误只含校验或服务端安全文案，不包含提交的凭据。
pub fn glass_action(app: &mut App, action: &str, value: Option<&str>) -> Result<Option<String>, String> {
    match action {
        "quota_connect_open" => {
            app.glass_quota_open(value.map(str::trim).filter(|item| !item.is_empty()))?;
            Ok(None)
        }
        "quota_connect_close" => {
            app.glass_quota_close()?;
            Ok(None)
        }
        "quota_connect_reset" => {
            app.glass_quota_reset_form()?;
            Ok(None)
        }
        "quota_connect_start" => app.glass_quota_start().map(Some),
        "quota_connect_mode" => {
            let mode = value.ok_or_else(|| String::from("缺少连接方式"))?.trim();
            let provider = app.quota.glass.provider;
            let allowed = match provider {
                Provider::Kiro => matches!(mode, "local" | "file"),
                Provider::WorkBuddy => matches!(mode, "auto" | "local" | "browser"),
                Provider::Gemini => matches!(mode, "browser" | "cookie"),
                Provider::Doubao => matches!(mode, "browser" | "local" | "cookie"),
                _ => false,
            };
            if !allowed {
                return Err("当前服务不支持这个连接方式".into());
            }
            app.glass_quota_start_mode(Some(mode)).map(Some)
        }
        "quota_connect_cancel" => {
            app.glass_quota_cancel()?;
            Ok(None)
        }
        "quota_connect_antigravity" => app.glass_quota_connect_antigravity().map(Some),
        "quota_import_claude" => {
            let kind = value.ok_or_else(|| String::from("缺少 Claude 本机读取方式"))?;
            app.glass_quota_import_claude(kind).map(Some)
        }
        "quota_import_file" => app.glass_quota_import_file().map(Some),
        "quota_import_local" => app.glass_quota_import_local_grok().map(Some),
        "quota_login_browser" => app.glass_quota_login_browser().map(Some),
        "quota_open_glm_console" => {
            let global = app.quota.glass.region == "global";
            let url = if global { "https://z.ai/manage-apikey/apikey-list" } else { "https://bigmodel.cn/coding-plan/personal/overview" };
            open_checked(app, Provider::Glm, url)
        }
        "quota_open_gemini_usage" => open_checked(app, Provider::Gemini, "https://gemini.google.com/usage"),
        "quota_open_doubao_quota" => open_checked(app, Provider::Doubao, "https://www.doubao.com/member/quota-management"),
        "quota_open_workbuddy_usage" => open_checked(app, Provider::WorkBuddy, "https://www.codebuddy.cn/profile/usage"),
        "quota_open_antigravity_install" => open_checked(app, Provider::Antigravity, quota::antigravity::INSTALL_URL),
        "quota_refresh" => {
            if !app.module_on(crate::app::QUOTA_PAGE) {
                return Err("AI 额度已关闭".into());
            }
            if app.quota.glass.is_busy() {
                return Err("正在验证凭据，请等待连接完成或先取消".into());
            }
            if !app.quota.busy.is_empty() {
                return Err("额度正在更新，请稍候".into());
            }
            #[cfg(feature = "sdk-js")]
            app.plugins.refresh_quota();
            app.pending.push(Cmd::QuotaRefresh);
            Ok(Some("正在刷新额度…".into()))
        }
        "quota_discover" => {
            if !app.module_on(crate::app::QUOTA_PAGE) {
                return Err("AI 额度已关闭".into());
            }
            if app.quota.glass.is_busy() {
                return Err("正在验证凭据，请等待连接完成或先取消".into());
            }
            let mut next = app.quota.config.clone();
            let message = next.discover().message();
            next.save_checked()?;
            app.quota.config = next;
            app.quota.note = message.clone();
            Ok(Some(message))
        }
        "quota_enable" | "quota_pin" => {
            if app.quota.glass.is_busy() {
                return Err("正在验证凭据，请等待连接完成或先取消".into());
            }
            let id = value.ok_or_else(|| String::from("缺少额度账号"))?;
            let mut next = app.quota.config.clone();
            let Some(account) = next.accounts.iter_mut().find(|account| account.id == id) else {
                return Err("这个额度账号已不存在".into());
            };
            let enabled = if action == "quota_enable" {
                account.enabled = !account.enabled;
                account.enabled
            } else {
                account.pinned = !account.pinned;
                account.enabled
            };
            let name = if account.alias.trim().is_empty() { account.provider.display_name().into() } else { account.alias.clone() };
            next.save_checked()?;
            app.quota.config = next;
            let suffix = if action == "quota_enable" {
                if enabled { "已恢复监控" } else { "已暂停监控" }
            } else if enabled {
                "已常驻岛上"
            } else {
                "已取消常驻"
            };
            Ok(Some(format!("{}：{}", name, suffix)))
        }
        "quota_select" => {
            if app.quota.glass.is_busy() {
                return Err("正在验证凭据，请等待连接完成或先取消".into());
            }
            let id = value.ok_or_else(|| String::from("缺少额度账号"))?;
            let Some(account) = app.quota.config.accounts.iter().find(|account| account.id == id && account.enabled) else {
                return Err("只能选择已启用且存在的账号".into());
            };
            let name = if account.alias.trim().is_empty() { account.provider.display_name().into() } else { account.alias.clone() };
            let mut next = app.quota.config.clone();
            next.selected = account.id.clone();
            next.save_checked()?;
            app.quota.config = next;
            Ok(Some(format!("当前额度账号已切换为 {name}")))
        }
        "quota_remove" => {
            let id = value.ok_or_else(|| String::from("缺少额度账号"))?;
            if app.quota.glass.is_busy() {
                return Err("正在验证凭据，请等待连接完成或先取消".into());
            }
            if !app.quota.config.accounts.iter().any(|account| account.id == id) {
                return Err("这个额度账号已不存在".into());
            }
            Ok(Some(app.glass_quota_remove(id)?))
        }
        _ => Err("不支持的额度动作".into()),
    }
}
