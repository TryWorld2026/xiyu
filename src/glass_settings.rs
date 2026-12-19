//! `settings-web` 特性启用时，由这个模块把玻璃设置页接到 `Shell` 上。
//!
//! 边界：页面只传 JSON 意图（patch/action/window），快捷键、开关、持久化、
//! 原生注册和托盘动作全部在这里复核并执行；状态只通过快照回推。

use super::Shell;
use daozai::settings_web::{self, HotkeyReply, Snapshot, WebEvent, WebSettings};
use eframe::egui;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const SETTINGS_HTML: &str = include_str!(concat!(env!("OUT_DIR"), "/settings_web.html"));
/// 页面收到状态后留一点时间完成首次玻璃渲染，再把窗口显示出来，避免闪白。
const FIRST_PAINT_DELAY: Duration = Duration::from_millis(140);

#[derive(Default)]
pub struct State {
    pub panel: Option<WebSettings>,
    pub show_at: Option<Instant>,
    pub last: Option<Snapshot>,
    pub reply: Option<HotkeyReply>,
    /// 页面保存成功后带回的确认；下一帧随快照送达后清空。
    pub notice: Option<Value>,
    /// 「通用」页的宿主临时状态：选择器、开机启动确认与最近一次反馈。
    pub general: daozai::general_glass::GeneralState,
    /// 「无线设备」页的兼容包与电量增强组件状态；真正的安装由插件宿主管理。
    pub wireless: daozai::wireless_glass::WirelessState,
}

fn log_failure(message: &str) {
    let dir = daozai::model::config_dir().join("diagnostics");
    daozai::resources::append_log(&dir, "settings-web", message);
}

impl Shell {
    fn web_snapshot(&mut self, ctx: &egui::Context, reply: Option<HotkeyReply>) -> Snapshot {
        let system_dark = daozai::settings_theme::system_dark(ctx);
        let theme = self.app.settings.settings_theme;
        let dark = theme.dark(system_dark);
        let (hidden_busy, hidden_error) = daozai::hidden_icons_status(ctx);
        let general = daozai::general_glass::page(&self.app, &mut self.glass.general);
        let wireless = daozai::wireless_glass::page(&self.app, &mut self.glass.wireless, ctx);
        let mut pages = daozai::settings_schema::pages_scoped(&self.app, None);
        if let Value::Array(ref mut list) = pages {
            if let Some(position) = list.iter().position(|page| page["id"] == "general") {
                list[position] = general;
            } else {
                list.insert(0, general);
            }
            // 市场插件提供的 HaloBattery 兼容设置原先只存在于旧界面；玻璃页使用同一后端。
            if let Some(position) = list.iter().position(|page| page["id"] == "wireless") {
                list[position] = wireless;
            }
        }
        Snapshot {
            theme: if dark { "dark" } else { "light" },
            preference: theme.key(),
            show_tray_shortcut: self.app.settings.show_tray_shortcut,
            island_hotkey_enabled: self.app.settings.island_hotkey_enabled,
            island_hotkey: self.app.settings.island_hotkey.clone(),
            island_hotkey_error: self.app.island_hotkey_error,
            mouse_passthrough_enabled: self.app.active_mouse_passthrough_key().is_some(),
            mouse_passthrough_key: settings_web::passthrough_key_name(self.app.settings.mouse_passthrough_key).to_owned(),
            mouse_passthrough_choices: settings_web::passthrough_key_choices(),
            hidden_busy,
            hidden_error: hidden_error.map(str::to_owned),
            hotkey_reply: reply,
            pages,
            route: self.app.glass_route_snapshot(),
            notice: self.glass.notice.clone(),
            welcome: self.app.welcome_banner(),
        }
    }

    fn web_hide(&mut self) {
        if let Some(panel) = self.glass.panel.as_ref() {
            if panel.is_visible() {
                panel.hide();
            }
        }
        self.glass.last = None;
        self.glass.show_at = None;
    }

    fn apply_hotkey_reply(&mut self, id: Option<u64>, ok: bool) {
        if let Some(id) = id {
            self.glass.reply = Some(HotkeyReply { id, ok });
        }
    }

    fn handle_web_event(&mut self, ctx: &egui::Context, event: WebEvent) {
        match event {
            WebEvent::Ready => {
                let system_dark = daozai::settings_theme::system_dark(ctx);
                let dark = self.app.settings.settings_theme.dark(system_dark);
                if let Some(panel) = self.glass.panel.as_ref() {
                    panel.mark_ready();
                    panel.boot(dark);
                }
                self.glass.last = None;
                self.glass.show_at = Some(Instant::now() + FIRST_PAINT_DELAY);
                ctx.request_repaint_after(FIRST_PAINT_DELAY);
            }
            WebEvent::Patch { id, changes } => {
                let Some(map) = changes.as_object() else { return };
                let mut schema_notice: Option<Value> = None;
                if let Some(value) = map.get("settings_theme").and_then(Value::as_str) {
                    let theme = match value {
                        "system" => Some(daozai::settings_theme::SettingsTheme::System),
                        "light" => Some(daozai::settings_theme::SettingsTheme::Light),
                        "dark" => Some(daozai::settings_theme::SettingsTheme::Dark),
                        _ => None,
                    };
                    if let Some(theme) = theme {
                        if self.app.settings.settings_theme != theme {
                            self.app.settings.settings_theme = theme;
                            self.app.settings.save();
                        }
                    }
                    schema_notice = Some(match theme {
                        Some(_) => json!({"id": id.unwrap_or(0), "ok": true, "key": "settings_theme", "message": null}),
                        None => json!({"id": id.unwrap_or(0), "ok": false, "key": "settings_theme", "message": "不支持的设置页主题"}),
                    });
                }
                if let Some(value) = map.get("show_tray_shortcut").and_then(Value::as_bool) {
                    if self.app.settings.show_tray_shortcut != value {
                        self.app.settings.show_tray_shortcut = value;
                        self.app.settings.save();
                        ctx.request_repaint();
                    }
                }
                if let Some(enabled) = map.get("island_hotkey_enabled").and_then(Value::as_bool) {
                    let applied = self.native.as_ref().is_some_and(|window| {
                        window.set_island_hotkey(enabled.then_some(self.app.settings.island_hotkey.as_str()))
                    });
                    self.app.island_hotkey_error = !applied;
                    if applied && self.app.settings.island_hotkey_enabled != enabled {
                        self.app.settings.island_hotkey_enabled = enabled;
                        self.app.settings.save();
                    }
                    self.apply_hotkey_reply(id, applied);
                }
                if let Some(enabled) = map.get("mouse_passthrough_enabled").and_then(Value::as_bool) {
                    self.app.set_mouse_passthrough_enabled(enabled);
                }
                if let Some(value) = map.get("mouse_passthrough_key").and_then(Value::as_str) {
                    if let Some(key) = settings_web::parse_passthrough_key(value) {
                        if self.app.settings.mouse_passthrough_key != key {
                            self.app.settings.mouse_passthrough_key = key;
                            self.app.settings.save();
                        }
                    }
                }
                // 页面 schema 的键各自独立，由库内白名单逐项校验；一次只确认一个。
                for (key, value) in map {
                    if matches!(key.as_str(), "settings_theme" | "show_tray_shortcut" | "island_hotkey_enabled" | "mouse_passthrough_enabled" | "mouse_passthrough_key") { continue; }
                    if key.starts_with("wireless_glass.") {
                        let result = daozai::wireless_glass::apply_patch(&mut self.app, &mut self.glass.wireless, ctx, &key, &value);
                        schema_notice = Some(match result {
                            Ok(save) => {
                                if save { self.app.settings.save(); }
                                json!({"id": id.unwrap_or(0), "ok": true, "key": key, "message": null})
                            }
                            Err(message) => {
                                log_failure(&format!("无线设备设置写入被拒绝 [{key}]：{message}"));
                                json!({"id": id.unwrap_or(0), "ok": false, "key": key, "message": message})
                            }
                        });
                    } else if key.starts_with("general.") {
                        let result = daozai::general_glass::apply_patch(&mut self.app, &mut self.glass.general, ctx, key, value);
                        schema_notice = Some(match result {
                            Ok(save) => {
                                if save { self.app.settings.save(); }
                                json!({"id": id.unwrap_or(0), "ok": true, "key": key, "message": null})
                            }
                            Err(message) => {
                                log_failure(&format!("通用设置写入被拒绝 [{key}]：{message}"));
                                json!({"id": id.unwrap_or(0), "ok": false, "key": key, "message": message})
                            }
                        });
                    } else {
                        let result = daozai::settings_schema::apply_patch(&mut self.app, key, value);
                        schema_notice = Some(match result {
                            Ok(changed) => {
                                if changed { self.app.settings.save(); }
                                json!({"id": id.unwrap_or(0), "ok": true, "key": key, "message": null})
                            }
                            Err(message) => {
                                log_failure(&format!("玻璃设置页写入被拒绝 [{key}]：{message}"));
                                json!({"id": id.unwrap_or(0), "ok": false, "key": key, "message": message})
                            }
                        });
                    }
                }
                if let Some(notice) = schema_notice { self.glass.notice = Some(notice); }
                ctx.request_repaint();
            }
            WebEvent::Action { action, value, id } => match action.as_str() {
                "apply_hotkey" => {
                    let value = value.unwrap_or_default().trim().to_owned();
                    let applied = settings_web::valid_island_hotkey(&value)
                        && self.native.as_ref().is_some_and(|window| window.set_island_hotkey(Some(value.as_str())));
                    self.app.island_hotkey_error = !applied;
                    if applied {
                        self.app.settings.island_hotkey = value;
                        self.app.settings.save();
                    }
                    self.apply_hotkey_reply(id, applied);
                }
                "open_hidden_icons" => daozai::hidden_icons_start(ctx),
                "welcome_get_started" => {
                    self.app.dismiss_brand_welcome();
                    self.web_hide();
                    self.app.finish_settings();
                    self.app.glass_quota_abandon();
                    daozai::general_glass::close(&mut self.app, &mut self.glass.general);
                    daozai::wireless_glass::close(&mut self.glass.wireless);
                    self.glass.notice = None;
                    ctx.request_repaint();
                }
                _ => {
                    let result = if action.starts_with("wireless_glass.") {
                        daozai::wireless_glass::apply_action(&mut self.app, &mut self.glass.wireless, ctx, &action, value.as_deref())
                    } else if action.starts_with("general.") {
                        daozai::general_glass::apply_action(&mut self.app, &mut self.glass.general, ctx, &action, value.as_deref())
                            .map(|save| { if save { self.app.settings.save(); } None })
                    } else {
                        daozai::settings_schema::apply_action(&mut self.app, ctx, &action, value.as_deref())
                    };
                    self.glass.notice = Some(match result {
                        Ok(message) => {
                            self.app.settings.save();
                            json!({"id": id.unwrap_or(0), "ok": true, "key": null, "message": message})
                        }
                        Err(message) => {
                            log_failure(&format!("玻璃设置页动作被拒绝 [{action}]：{message}"));
                            json!({"id": id.unwrap_or(0), "ok": false, "key": null, "message": message})
                        }
                    });
                    ctx.request_repaint();
                }
            },
            WebEvent::Window { action } => match action.as_str() {
                "close" | "native_close" => {
                    self.web_hide();
                    self.app.finish_settings();
                }
                "minimize" => {
                    if let Some(panel) = self.glass.panel.as_ref() {
                        panel.minimize();
                    }
                }
                "drag" => {
                    if let Some(panel) = self.glass.panel.as_ref() {
                        panel.begin_drag();
                    }
                }
                _ => {}
            },
        }
    }

    /// 代替旧 `settings_ui` 的入口；返回 true 表示这一帧设置窗口已由 WebView 接管。
    pub fn glass_settings_ui(&mut self, ctx: &egui::Context) -> bool {
        if !self.app.settings_open {
            self.app.glass_quota_abandon();
            daozai::general_glass::close(&mut self.app, &mut self.glass.general);
            daozai::wireless_glass::close(&mut self.glass.wireless);
            self.web_hide();
            return false;
        }

        if self.glass.panel.is_none() {
            let system_dark = daozai::settings_theme::system_dark(ctx);
            let dark = self.app.settings.settings_theme.dark(system_dark);
            let repaint_ctx = ctx.clone();
            match WebSettings::create(SETTINGS_HTML, dark, move || repaint_ctx.request_repaint()) {
                Ok(panel) => self.glass.panel = Some(panel),
                Err(error) => {
                    log_failure(&format!("WebView2 设置页创建失败：{error}"));
                    self.app.say(daozai::tr!(
                        "玻璃设置页不可用，请确认已安装 Microsoft Edge WebView2 Runtime 后重试。",
                        "The glass settings page is unavailable. Make sure Microsoft Edge WebView2 Runtime is installed, then try again."
                    ));
                    self.app.finish_settings();
                    return true;
                }
            }
        }

        let events = self
            .glass
            .panel
            .as_ref()
            .map(|panel| panel.poll())
            .unwrap_or_default();
        for event in events {
            self.handle_web_event(ctx, event);
            if !self.app.settings_open {
                break;
            }
        }
        if !self.app.settings_open {
            self.app.glass_quota_abandon();
            daozai::general_glass::close(&mut self.app, &mut self.glass.general);
            daozai::wireless_glass::close(&mut self.glass.wireless);
            return false;
        }
        // 验证线程的结果只在玻璃设置仍打开时落盘；关闭或取消后，
        // 句柄被丢弃并置取消标记，迟到的结果不会写入凭据或配置。
        self.app.glass_quota_poll();
        if self.app.glass_quota_is_busy() {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
        let plugin_working = daozai::settings_schema::poll_plugins(&mut self.app);
        if plugin_working {
            ctx.request_repaint_after(Duration::from_millis(280));
        }
        if daozai::general_glass::poll(&self.app, &mut self.glass.general, ctx) {
            ctx.request_repaint_after(Duration::from_millis(140));
        }
        if daozai::wireless_glass::poll(&self.app, &mut self.glass.wireless, ctx) {
            ctx.request_repaint_after(Duration::from_millis(140));
        }

        let now = Instant::now();
        let mut pushed_reply = false;
        let snapshot_ready = self.glass.panel.as_ref().map(|panel| panel.is_ready()).unwrap_or(false);
        let next_snapshot = if snapshot_ready {
            let reply = self.glass.reply.take();
            Some((self.web_snapshot(ctx, reply.clone()), reply))
        } else {
            None
        };
        if let Some((snapshot, reply)) = next_snapshot {
            let had_notice = snapshot.notice.is_some();
            if self.glass.last.as_ref() != Some(&snapshot) {
                let pushed = match self.glass.panel.as_ref() {
                    Some(panel) => panel.push(&snapshot),
                    None => return false,
                };
                match pushed {
                    Ok(()) => {
                        self.glass.last = Some(snapshot);
                        self.glass.notice = None;
                        pushed_reply = reply.is_some() || had_notice;
                    }
                    Err(error) => {
                        log_failure(&format!("推送设置状态失败：{error}"));
                        if let Some(reply) = reply {
                            if self.glass.reply.is_none() {
                                self.glass.reply = Some(reply);
                            }
                        }
                    }
                }
            } else if reply.is_some() {
                // 与上次快照完全相同但带回了新回执：下一帧强制重发一次（正常不会走到这里）。
                ctx.request_repaint_after(Duration::from_millis(40));
            }
        }
        if pushed_reply {
            // 回执送达后下一帧再推一份不带回执的快照，让页面清掉回执槽。
            ctx.request_repaint();
        }

        let (ready, visible) = self
            .glass
            .panel
            .as_ref()
            .map(|panel| (panel.is_ready(), panel.is_visible()))
            .unwrap_or((false, false));
        if ready {
            let focus_requested = self.app.take_settings_focus_request();
            if let Some(show_at) = self.glass.show_at {
                if now >= show_at {
                    if let Some(panel) = self.glass.panel.as_ref() {
                        panel.show();
                    }
                    self.glass.show_at = None;
                } else {
                    ctx.request_repaint_after(show_at.duration_since(now));
                }
            } else if !visible {
                if let Some(panel) = self.glass.panel.as_ref() {
                    panel.show();
                }
            } else if focus_requested {
                if let Some(panel) = self.glass.panel.as_ref() {
                    panel.focus();
                }
            }
        }
        true
    }
}
