//! 无线设备玻璃设置中的兼容包与 HaloBattery 采集组件。
//!
//! 只投影真实后端状态，动作后重新读取状态，不乐观翻转开关。
//! `sections` 可追加到现有无线页；`page` 保留现有无线页字段并追加这些段落。

use serde_json::{json, Value};

#[cfg(all(windows, feature = "sdk-js"))]
use eframe::egui;
#[cfg(all(windows, feature = "sdk-js"))]
use crate::sdk_spike::local::WirelessGlassReceivers;
#[cfg(all(windows, feature = "sdk-js"))]
use crate::app::{App, BLUETOOTH_PAGE};
#[cfg(not(all(windows, feature = "sdk-js")))]
use crate::app::App;

const WIRELESS_GLASS_PLUGIN_ID: &str = "daozai.wireless-receivers";
const WIRELESS_GLASS_FEEDBACK_URL: &str =
    "https://github.com/Renly1994/xiaotang-daozai/issues/267";

#[derive(Default)]
pub struct WirelessState {
    #[cfg(all(windows, feature = "sdk-js"))]
    last_status: Option<StatusFingerprint>,
}

#[cfg(all(windows, feature = "sdk-js"))]
#[derive(Clone, PartialEq, Eq)]
struct StatusFingerprint {
    enabled: bool,
    busy: bool,
    installed: bool,
    verified_install: Option<Option<[u32; 3]>>,
    error: Option<String>,
    update_message: Option<&'static str>,
}

#[cfg(all(windows, feature = "sdk-js"))]
impl StatusFingerprint {
    fn read(component: &crate::bt::halo_component::Component) -> Self {
        let status = component.status();
        Self {
            enabled: status.enabled,
            busy: status.busy,
            installed: status.installed,
            verified_install: status.verified_install,
            error: status.error,
            update_message: status.update_message,
        }
    }
}

#[cfg(all(windows, feature = "sdk-js"))]
fn component_hint(component: &crate::bt::halo_component::Component) -> String {
    if component.status().busy {
        let status = component.status();
        return if status.installed {
            String::from("正在检查 HaloBattery 采集组件更新…")
        } else {
            String::from("正在准备 HaloBattery 采集组件…")
        };
    }
    String::from("HaloBattery：自动读取兼容无线鼠标的型号、电量与充电状态。")
}

#[cfg(all(windows, feature = "sdk-js"))]
fn device_section(app: &App, info: &crate::sdk_spike::local::WirelessGlassInfo) -> Value {
    let wireless_on = app.module_on(BLUETOOTH_PAGE);
    let can_start = wireless_on && info.enabled;
    let component = &app.wireless_enhancement;
    let status = component.status();
    let mut items = vec![
        json!({
            "kind": "switch",
            "key": "wireless_glass.compat_enabled",
            "label": "启用设备兼容",
            "desc": format!("{} v{}", info.name, info.version),
            "value": info.enabled,
        }),
        json!({
            "kind": "switch",
            "key": "wireless_glass.enhancement_enabled",
            "label": "电量增强（HaloBattery）",
            "desc": component_hint(component),
            "value": can_start && status.enabled,
            "disabled": !can_start,
        }),
    ];
    if !can_start {
        let reason = if !wireless_on && !info.enabled {
            "请先开启「启用无线设备」并启用设备兼容包，电量增强才可开启。"
        } else if !wireless_on {
            "请先开启「启用无线设备」，电量增强才可开启。"
        } else {
            "请先启用「启用设备兼容」，电量增强才可开启。"
        };
        items.push(json!({
            "kind": "note", "tone": "muted", "text": reason
        }));
    }
    if can_start && status.enabled {
        if let Some(error) = status.error.as_ref() {
            items.push(json!({
                "kind": "note", "tone": "danger", "text": format!("电量增强：{error}")
            }));
        }
        if status.busy {
            items.push(json!({
                "kind": "note", "tone": "info", "text": component_hint(component)
            }));
        } else {
            let retry = !status.installed;
            items.push(json!({
                "kind": "action",
                "action": "wireless_glass.component_refresh",
                "label": if retry { "重试准备 HaloBattery" } else { "检查 HaloBattery 更新" },
                "desc": if retry {
                    "上次准备或安装未完成。点击后重新提取并校验组件。"
                } else {
                    "向组件发布端检查是否有更新；只有下载并校验成功的版本才会替换当前组件。"
                },
                "button": if retry { "重试" } else { "检查更新" },
                "tone": if retry { "primary" } else { "subtle" },
            }));
            if let Some(message) = status.update_message.as_ref() {
                items.push(json!({
                    "kind": "note", "tone": "info", "text": message
                }));
            }
        }
    }
    items.push(json!({
        "kind": "action",
        "action": "wireless_glass.feedback",
        "label": "反馈设备适配",
        "desc": "遇到鼠标型号或电量显示不准？告诉我们设备型号，帮助完善兼容清单。",
        "button": "反馈设备适配",
        "tone": "subtle",
    }));
    json!({
        "id": "wireless-compat",
        "title": "设备兼容",
        "items": items,
    })
}

#[cfg(all(windows, feature = "sdk-js"))]
fn receiver_section(info: &crate::sdk_spike::local::WirelessGlassInfo) -> Value {
    let items = match &info.receivers {
        WirelessGlassReceivers::Available(receivers) => {
            let rows: Vec<Value> = receivers
                .iter()
                .enumerate()
                .map(|(index, ((vid, pid), name))| {
                    json!({
                        "id": format!("receiver-{index}-{vid:04X}:{pid:04X}"),
                        "title": name,
                        "subtitle": "2.4G USB 接收器",
                        "meta": format!("{vid:04X}:{pid:04X}"),
                        "tone": "muted",
                    })
                })
                .collect();
            vec![json!({
                "kind": "list",
                "label": format!("兼容接收器 · 共 {} 个", receivers.len()),
                "desc": "只有使用这些接收器的设备才会显示电量增强数据。",
                "rows": rows,
                "empty": "兼容包未列出接收器。",
            })]
        }
        WirelessGlassReceivers::Unreadable => vec![json!({
            "kind": "note",
            "tone": "warn",
            "text": "兼容包内的接收器清单无法读取。请检查包是否完整，或从插件页更新/重新安装兼容包。",
        })],
    };
    json!({
        "id": "wireless-compat-receivers",
        "title": "兼容接收器",
        "items": items,
    })
}

/// 追加到已有无线页的段落。没有市场来源且带完整包的兼容记录时不产生任何段落，
/// 与旧设置隐藏整张卡的行为一致。
pub fn sections(
    app: &App,
    _state: &mut WirelessState,
    _ctx: &eframe::egui::Context,
) -> Vec<Value> {
    #[cfg(all(windows, feature = "sdk-js"))]
    {
        let Some(info) = app.plugins.wireless_glass_info() else {
            return Vec::new();
        };
        let mut output = vec![device_section(app, &info)];
        if !info.has_settings_info {
            output.push(receiver_section(&info));
        }
        output
    }
    #[cfg(not(all(windows, feature = "sdk-js")))]
    {
        let _ = (app, _state, _ctx);
        Vec::new()
    }
}

/// 现有无线页的无损基线，再追加设备兼容与接收器段落。
pub fn page(app: &App, state: &mut WirelessState, ctx: &eframe::egui::Context) -> Value {
    let s = &app.settings;
    let on = app.module_on(crate::app::BLUETOOTH_PAGE);
    let active = on && s.show_bluetooth;
    let mut items = vec![
        json!({"kind":"switch","key":format!("page_visible:{}",crate::app::BLUETOOTH_PAGE),"label":"启用无线设备","desc":"查看蓝牙电量和 2.4G 接收器状态；关闭后停止读取设备电量。","value":on}),
        json!({"kind":"switch","key":"show_bluetooth","label":"无线设备电量","desc":"收起时显示耳机、鼠标等设备的电量，最多两台。台式机也可用。","value":s.show_bluetooth,"disabled":!on}),
        json!({"kind":"segmented","key":"bluetooth_resident_style","label":"常驻样式","value":if s.bluetooth_resident_style==0 {"ring"} else {"minimal"},"options":[{"value":"ring","label":"环 + 读数"},{"value":"minimal","label":"只显示环"}],"desc":if s.bluetooth_resident_style==0 {"显示电量环和读数。"} else {"电量偏低或充电时显示读数。"},"disabled":!active}),
        json!({"kind":"segmented","key":"bluetooth_resident_custom","label":"常驻设备","value":if s.bluetooth_resident_custom {"custom"} else {"auto"},"options":[{"value":"auto","label":"自动"},{"value":"custom","label":"自定义"}],"desc":if s.bluetooth_resident_custom {"优先显示所选设备中电量较低的设备。"} else {"自动挑电量最低的设备常驻。"},"disabled":!active})
    ];
    if active && s.bluetooth_resident_custom {
        let eligible: Vec<_> = app
            .wireless_devices
            .iter()
            .filter(|d| crate::bluetooth_ui::wireless_resident_eligible(d))
            .collect();
        if eligible.is_empty() {
            items.push(json!({"kind":"note","text":"连接可常驻的无线设备后，可以在这里勾选希望显示在岛上的设备。"}));
        } else {
            let rows: Vec<Value> = eligible
                .iter()
                .map(|d| {
                    let pinned = s.bluetooth_pinned.contains(&d.id);
                    json!({"id":d.id,"title":d.summary(),"subtitle":"自定义常驻设备","meta":if pinned {"已固定"} else {"未固定"},"tone":if pinned {"ok"} else {"muted"},"actions":[{"action":"wireless_pin_toggle","value":d.id,"label":if pinned {"取消常驻"} else {"常驻显示"}}]})
                })
                .collect();
            items.push(json!({"kind":"list","label":"可常驻的无线设备","desc":"仅列出当前可显示电量的设备。","rows":rows,"empty":"连接可常驻的无线设备后可以在这里勾选"}));
        }
    }
    items.push(json!({"kind":"stats","items":[{"label":"当前设备","value":format!("{} 台",app.wireless_devices.len()),"tone":"muted"}]}));
    items.push(json!({"kind":"switch","key":"bluetooth_battery_notifications","label":"岛上提示","desc":"接上电源、充满或电量偏低时提醒。","value":s.bluetooth_battery_notifications,"disabled":!on}));
    items.push(json!({"kind":"action","action":"open_wireless_page","label":"打开无线设备页","desc":"收起设置并在岛上查看当前无线设备及电量详情。","button":"打开","disabled":!on}));
    if !on {
        items.push(json!({"kind":"note","tone":"warn","text":"无线设备模块已关闭。开启后才会读取设备并显示电量。"}));
    }
    let mut output = vec![json!({
        "id": "wireless-battery",
        "title": "无线设备电量",
        "items": items,
    })];
    output.extend(sections(app, state, ctx));
    json!({
        "id": "wireless",
        "title": "无线设备",
        "subtitle": "看看耳机、鼠标和接收器的电量，不必把每件外设都点开一遍。",
        "sections": output,
    })
}

/// 组件在展示中发生变化或正在忙时返回 true，宿主据此触发下一次快照。
pub fn poll(
    app: &App,
    state: &mut WirelessState,
    ctx: &eframe::egui::Context,
) -> bool {
    #[cfg(all(windows, feature = "sdk-js"))]
    {
        if app.plugins.wireless_glass_info().is_none() {
            state.last_status = None;
            return false;
        }
        let current = StatusFingerprint::read(&app.wireless_enhancement);
        let busy = current.busy;
        let changed = state.last_status.as_ref() != Some(&current);
        state.last_status = Some(current);
        if busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(140));
        }
        changed || busy
    }
    #[cfg(not(all(windows, feature = "sdk-js")))]
    {
        let _ = (app, ctx);
        false
    }
}

/// 后台组件由 `App` 管理，不随玻璃页关闭而中止。
pub fn close(_state: &mut WirelessState) {}

#[cfg(all(windows, feature = "sdk-js"))]
fn set_compat(app: &mut App, desired: bool) -> Result<bool, String> {
    let before = app
        .plugins
        .wireless_glass_info()
        .ok_or_else(|| String::from("无线设备兼容包尚未就绪，请先在插件页安装市场来源的兼容包。"))?;
    if before.enabled == desired {
        return Ok(false);
    }
    app.plugins
        .enable(WIRELESS_GLASS_PLUGIN_ID, desired)
        .map_err(|error| error.to_string())?;
    let after = app
        .plugins
        .wireless_glass_info()
        .ok_or_else(|| String::from("保存后无法读取兼容包状态，请刷新后重试。"))?;
    if after.enabled != desired {
        return Err(String::from("兼容包启用状态没有保存成功，请重试。"));
    }
    Ok(true)
}

#[cfg(not(all(windows, feature = "sdk-js")))]
fn set_compat(_app: &mut App, _desired: bool) -> Result<bool, String> {
    Err(String::from("当前平台或构建不支持管理无线设备兼容包。"))
}

#[cfg(all(windows, feature = "sdk-js"))]
fn set_enhancement(app: &App, desired: bool, ctx: &eframe::egui::Context) -> Result<bool, String> {
    let info = app
        .plugins
        .wireless_glass_info()
        .ok_or_else(|| String::from("无线设备兼容包尚未就绪，无法切换电量增强。"))?;
    if !app.module_on(crate::app::BLUETOOTH_PAGE) {
        return Err(String::from("请先开启「启用无线设备」，再切换电量增强。"));
    }
    if !info.enabled {
        return Err(String::from("请先启用设备兼容包，再切换电量增强。"));
    }
    let component = &app.wireless_enhancement;
    let before = component.status();
    if before.enabled == desired {
        return Ok(false);
    }
    if desired && before.busy {
        return Err(String::from("HaloBattery 采集组件仍在准备中，请稍候。"));
    }
    let wake_ctx = ctx.clone();
    let wake = move || wake_ctx.request_repaint();
    if let Err(error) = component.set_enabled(desired, true, wake) {
        return Err(error);
    }
    let after = component.status();
    if after.enabled != desired {
        return Err(String::from("电量增强开关没有保存成功，请重试。"));
    }
    if let Some(error) = after.error {
        return Err(error);
    }
    Ok(true)
}

#[cfg(not(all(windows, feature = "sdk-js")))]
fn set_enhancement(_app: &App, _desired: bool, _ctx: &eframe::egui::Context) -> Result<bool, String> {
    Err(String::from("当前平台或构建不支持 HaloBattery 电量增强。"))
}

/// 仅接受 `wireless_glass.compat_enabled` 与 `wireless_glass.enhancement_enabled`。
pub fn apply_patch(
    app: &mut App,
    state: &mut WirelessState,
    ctx: &eframe::egui::Context,
    key: &str,
    value: &Value,
) -> Result<bool, String> {
    let _ = (&*state, ctx);
    let field = key
        .strip_prefix("wireless_glass.")
        .ok_or_else(|| format!("不是无线设备玻璃设置项：{key}"))?;
    let desired = value
        .as_bool()
        .ok_or_else(|| String::from("这个开关只接受布尔值。"))?;
    let changed = match field {
        "compat_enabled" => set_compat(app, desired)?,
        "enhancement_enabled" => set_enhancement(app, desired, ctx)?,
        _ => return Err(format!("未知的无线设备玻璃设置项：{field}")),
    };
    if changed {
        reset_state(state);
    }
    Ok(changed)
}

#[cfg(all(windows, feature = "sdk-js"))]
fn reset_state(state: &mut WirelessState) {
    state.last_status = None;
}

#[cfg(not(all(windows, feature = "sdk-js")))]
fn reset_state(_state: &mut WirelessState) {}

#[cfg(all(windows, feature = "sdk-js"))]
fn refresh_component(
    app: &App,
    state: &mut WirelessState,
    ctx: &eframe::egui::Context,
) -> Result<Option<String>, String> {
    let info = app
        .plugins
        .wireless_glass_info()
        .ok_or_else(|| String::from("无线设备兼容包尚未就绪，无法检查 HaloBattery 组件。"))?;
    if !app.module_on(crate::app::BLUETOOTH_PAGE) {
        return Err(String::from("请先开启「启用无线设备」，再检查 HaloBattery 组件。"));
    }
    if !info.enabled {
        return Err(String::from("请先启用设备兼容包，再检查 HaloBattery 组件。"));
    }
    let component = &app.wireless_enhancement;
    let before = component.status();
    if !before.enabled {
        return Err(String::from("请先开启电量增强，再准备或更新 HaloBattery 组件。"));
    }
    if before.busy {
        return Err(String::from("HaloBattery 采集组件仍在处理中，请稍候。"));
    }
    let installed = before.installed;
    let wake_ctx = ctx.clone();
    let wake = move || wake_ctx.request_repaint();
    if installed {
        component.check_update(wake);
    } else {
        component.retry(wake);
    }
    let after = component.status();
    state.last_status = None;
    if let Some(error) = after.error {
        return Err(error);
    }
    if after.busy {
        return Ok(Some(if installed {
            String::from("正在检查 HaloBattery 采集组件更新…")
        } else {
            String::from("正在重试准备 HaloBattery 采集组件…")
        }));
    }
    if let Some(message) = after.update_message {
        return Ok(Some(String::from(message)));
    }
    if after.verified_install.is_some() {
        return Ok(Some(String::from("HaloBattery 采集组件已就绪。")));
    }
    Ok(None)
}

#[cfg(not(all(windows, feature = "sdk-js")))]
fn refresh_component(
    _app: &App,
    _state: &mut WirelessState,
    _ctx: &eframe::egui::Context,
) -> Result<Option<String>, String> {
    Err(String::from("当前平台或构建不支持 HaloBattery 采集组件。"))
}

/// 仅供 `wireless_glass.` 动作：刷新/重试组件，或打开原有适配反馈链接。
pub fn apply_action(
    app: &mut App,
    state: &mut WirelessState,
    ctx: &eframe::egui::Context,
    action: &str,
    _value: Option<&str>,
) -> Result<Option<String>, String> {
    let name = action
        .strip_prefix("wireless_glass.")
        .ok_or_else(|| format!("不是无线设备玻璃动作：{action}"))?;
    match name {
        "component_refresh" => refresh_component(app, state, ctx),
        "feedback" => {
            ctx.open_url(egui::OpenUrl::new_tab(WIRELESS_GLASS_FEEDBACK_URL));
            Ok(Some(String::from("已请求浏览器打开设备适配反馈页面。")))
        }
        _ => Err(format!("未知的无线设备玻璃动作：{name}")),
    }
}
