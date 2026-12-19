//! 玻璃设置的三期窄接口：把待办账户等仍由旧界面承载的流程接入 WebView。
//! 这里只做输入校验、调用已有 App 连接流程和读取安全投影，不保存或回显凭据。
use crate::app::{App, Cmd, TODO_PAGE};
use crate::calendar::{self, Provider};
use serde_json::Value;

fn value_text(value: &Value, name: &str) -> Result<String, String> {
    value.as_str().map(str::to_owned).ok_or_else(|| format!("{name}必须是文本。"))
}

fn todo_provider(key: &str) -> Option<Provider> {
    match key {
        "custom" => Some(Provider::Custom),
        "icloud" => Some(Provider::ICloud),
        "feishu" => Some(Provider::Feishu),
        "dingtalk" => Some(Provider::DingTalk),
        _ => None,
    }
}

/// 当前专用或共享待办账号的安全状态行；不包含任何密码或凭据句柄。
pub fn todo_account_rows(app: &App) -> Vec<(String, String, String)> {
    let dedicated_account = app.task_calendar.account.clone();
    let dedicated = app.task_calendar_is_dedicated();
    let mut rows = Vec::new();
    for config in app.task_calendar_accounts() {
        let label = format!("{} · {}", config.provider.label(), config.username);
        let state = app.task_calendar.feed(config);
        let status = if !app.settings.calendar_read_tasks {
            if dedicated && dedicated_account.as_ref() == Some(config) { String::from("专用账号已保存 · 待办同步未开启") }
            else { String::from("日历账号可用 · 待办同步未开启") }
        } else if app.task_calendar_testing() {
            String::from("正在验证并读取待办…")
        } else if let Some(batch) = state.and_then(|s| s.batch.as_ref()) {
            let issue = state.filter(|s| !s.error.is_empty()).map_or(batch.warning.as_str(), |s| s.error.as_str());
            if issue.is_empty() { format!("已读取 {} 条待办", batch.tasks.len()) }
            else { format!("已读取 {} 条待办 · {}", batch.tasks.len(), issue) }
        } else if let Some(error) = state.map(|s| s.error.as_str()).filter(|e| !e.is_empty()) {
            error.to_owned()
        } else { String::from("正在读取待办…") };
        rows.push((label, status, if batch_has_partial(state) { String::from("warn") } else if state.is_some_and(|s| !s.error.is_empty()) { String::from("error") } else { String::from("muted") }));
    }
    rows
}

fn batch_has_partial(state: Option<&crate::app::TaskCalendarFeed>) -> bool {
    state.and_then(|s| s.batch.as_ref()).is_some_and(|b| b.partial || !b.warning.is_empty())
}

impl App {
    /// 待办表单字段只写内存草稿；提交时才交给原有 TaskCalendarTest 流程。
    pub fn glass_todo_patch(&mut self, key: &str, value: &Value) -> Result<bool, String> {
        if self.task_calendar_testing() { return Err(String::from("正在连接待办账号，请等待本次验证完成或先取消。")); }
        if !self.task_calendar.form.open { return Err(String::from("请先打开待办账号表单。")); }
        match key {
            "todo_form_provider" => {
                let key = value_text(value, "账号平台")?;
                let provider = todo_provider(&key).ok_or_else(|| String::from("该平台不支持待办同步，请选择 CalDAV、iCloud、飞书或钉钉。"))?;
                let changed = self.task_calendar.form.provider != provider;
                if changed {
                    let form = &mut self.task_calendar.form;
                    form.provider = provider;
                    form.server.clear();
                    form.username.clear();
                    form.password.clear();
                    form.show = false;
                    self.task_calendar.note.clear();
                    self.task_calendar.note_error = false;
                }
                Ok(changed)
            }
            "todo_form_server" => {
                let text = value_text(value, "服务器地址")?;
                if self.task_calendar.form.provider != Provider::Custom { return Err(String::from("只有 CalDAV 账号需要填写服务器地址。")); }
                let text = text.trim();
                if text.len() > 2048 { return Err(String::from("服务器地址过长。")); }
                if text.chars().any(|c| c.is_control() || c.is_whitespace()) { return Err(String::from("服务器地址不能包含空白或控制字符。")); }
                let changed = self.task_calendar.form.server != text;
                self.task_calendar.form.server.clear();
                self.task_calendar.form.server.push_str(text);
                Ok(changed)
            }
            "todo_form_username" => {
                let raw = value_text(value, "用户名")?;
                if raw.len() > 2048 { return Err(String::from("用户名或粘贴内容过长。")); }
                if raw.chars().any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t') { return Err(String::from("用户名包含不支持的控制字符。")); }
                let form = &mut self.task_calendar.form;
                if let Some((username, secret)) = calendar::parse_paste(&raw) {
                    if username.len() > 512 || secret.len() > 2048 { return Err(String::from("粘贴的账号信息过长。")); }
                    let changed = form.username != username || form.password != secret;
                    form.username = username;
                    form.password = secret;
                    self.task_calendar.note = String::from("已从粘贴内容中识别用户名和密码；密码只保留在本次连接的内存草稿中。");
                    self.task_calendar.note_error = false;
                    return Ok(changed);
                }
                let username = raw.trim();
                if username.len() > 512 { return Err(String::from("用户名不能超过 512 个字符。")); }
                if username.chars().any(char::is_control) { return Err(String::from("用户名不能包含控制字符。")); }
                let changed = form.username != username;
                form.username.clear();
                form.username.push_str(username);
                Ok(changed)
            }
            "todo_form_password" => {
                let secret = value_text(value, "密码")?;
                if secret.len() > 2048 { return Err(String::from("密码或访问令牌不能超过 2048 个字符。")); }
                if secret.chars().any(char::is_control) { return Err(String::from("密码不能包含换行或其他控制字符。")); }
                let changed = self.task_calendar.form.password != secret;
                self.task_calendar.form.password.clear();
                self.task_calendar.form.password.push_str(&secret);
                self.task_calendar.note.clear();
                self.task_calendar.note_error = false;
                Ok(changed)
            }
            _ => Err(String::from("未知的待办表单字段。")),
        }
    }

    /// 待办表单的打开/取消/重置、测试保存和断开。返回值只含可展示的结果提示。
    pub fn glass_todo_action(&mut self, action: &str, _value: Option<&str>) -> Result<Option<String>, String> {
        match action {
            "todo_form_open" => {
                if !self.module_on(TODO_PAGE) { return Err(String::from("待办模块已关闭，请先启用待办。")); }
                if self.task_calendar_testing() { return Err(String::from("正在连接待办账号，请等待本次验证完成或先取消。")); }
                self.open_task_calendar_form();
                Ok(None)
            }
            "todo_form_close" => {
                let was_busy = self.task_calendar_testing();
                self.close_task_calendar_form();
                self.task_calendar.note.clear();
                self.task_calendar.note_error = false;
                Ok(if was_busy { Some(String::from("已取消待办连接，未保存本次凭据。")) } else { None })
            }
            "todo_form_reset" => {
                if self.task_calendar_testing() { return Err(String::from("正在连接待办账号，请先取消后再重置。")); }
                if !self.task_calendar.form.open { return Err(String::from("待办账号表单尚未打开。")); }
                let form = &mut self.task_calendar.form;
                form.server.clear();
                form.username.clear();
                form.password.clear();
                form.show = false;
                form.close_after_save = false;
                self.task_calendar.note.clear();
                self.task_calendar.note_error = false;
                Ok(None)
            }
            "todo_form_test" => {
                if self.task_calendar_testing() { return Err(String::from("上次待办验证尚未结束，请稍候。")); }
                if !self.module_on(TODO_PAGE) { return Err(String::from("待办模块已关闭，请先启用待办。")); }
                if !self.task_calendar.form.open { return Err(String::from("请先打开待办账号表单。")); }
                let form = &self.task_calendar.form;
                let server = if form.provider.custom_server() {
                    let normalized = calendar::normalize_server(&form.server).ok_or_else(|| String::from("请填写有效的 CalDAV 服务器地址（以 https:// 开头；本机回环地址允许 http://）。"))?;
                    Some(normalized)
                } else { None };
                let username = form.username.trim();
                if username.is_empty() { return Err(String::from("请先填写用户名，或粘贴平台提供的账号信息。")); }
                if username.chars().any(char::is_control) || username.len() > 512 { return Err(String::from("用户名格式不正确。")); }
                if form.password.is_empty() { return Err(String::from("请先填写平台生成的密码或访问令牌。")); }
                let config = calendar::Config { provider: form.provider, username: username.to_owned(), href: None, server };
                let secret = self.task_calendar.form.password.clone();
                self.task_calendar.form.password.clear();
                self.test_task_calendar(config, secret);
                Ok(Some(String::from("正在测试并保存待办账号，请稍候…")))
            }
            "todo_disconnect" => {
                if self.task_calendar_testing() { return Err(String::from("正在连接待办账号，请先取消本次验证。")); }
                if self.task_calendar.account.is_none() { return Err(String::from("当前没有待办专用账号可断开。")); }
                self.disconnect_task_calendar();
                if self.task_calendar.note_error {
                    let error = self.task_calendar.note.clone();
                    self.task_calendar.note.clear();
                    self.task_calendar.note_error = false;
                    return Err(if error.is_empty() { String::from("断开待办账号失败，请稍后重试。") } else { error });
                }
                Ok(Some(String::from("待办专用账号已断开；若仍有日历账号，将继续按其同步待办。")))
            }
            "todo_sync" => {
                if self.task_calendar_testing() { return Err(String::from("正在连接待办账号，请稍候再同步。")); }
                if self.task_calendar_accounts().next().is_none() { return Err(String::from("还没有可同步的待办账号。")); }
                if !self.settings.calendar_read_tasks { return Err(String::from("请先开启同步待办。")); }
                self.pending.push(Cmd::TaskCalendarSync);
                Ok(Some(String::from("正在重新读取已连接账号的待办…")))
            }
            _ => Err(String::from("未知的待办账号操作。")),
        }
    }
}
