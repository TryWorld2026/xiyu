//! 玻璃设置页的宿主：一个独立的无边框 Win32 窗口，内嵌 wry（WebView2）。
//!
//! 页面是 `settings-web` 构建出的单文件 HTML（含字体和液态玻璃引擎），由
//! `build.rs` 拷进 OUT_DIR 后 `include_str!`。页面只通过 `window.ipc.postMessage`
//! 发 JSON 指令，宿主只通过 `evaluate_script` 调 `window.xiyuBoot` /
//! `window.xiyuReceive` 推送状态，二者都不暴露任意求值接口。

use std::cell::Cell;
use std::num::NonZeroIsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};

use serde::Serialize;
use serde_json::Value;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWM_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::WindowsAndMessaging::*;
use wry::raw_window_handle::{
    HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};

const CLASS_NAME: PCWSTR = w!("DaozaiSettingsWeb");
const WINDOW_TITLE: PCWSTR = w!("汐屿设置");
const WINDOW_WIDTH: f64 = 880.0;
const WINDOW_HEIGHT: f64 = 660.0;

type Notify = Arc<dyn Fn() + Send + Sync + 'static>;

static NOTIFY: OnceLock<Mutex<Option<Notify>>> = OnceLock::new();
static CLOSE_REQUESTED: AtomicBool = AtomicBool::new(false);

fn notifier() -> &'static Mutex<Option<Notify>> {
    NOTIFY.get_or_init(|| Mutex::new(None))
}

fn notify_host() {
    if let Some(callback) = notifier().lock().ok().and_then(|slot| slot.clone()) {
        callback();
    }
}

/// 从页面收到的 JSON 指令。所有字段都按不可信输入处理：只识别白名单动作，
/// 真正的状态校验和副作用由宿主（`main.rs`）执行。
#[derive(Clone, Debug, PartialEq)]
pub enum WebEvent {
    Ready,
    Patch { id: Option<u64>, changes: Value },
    Action { action: String, value: Option<String>, id: Option<u64> },
    Window { action: String },
}

/// 页面期望的状态快照。字段名直接对应前端 `Snapshot` 接口（蛇形命名）。
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Snapshot {
    pub theme: &'static str,
    pub preference: &'static str,
    pub show_tray_shortcut: bool,
    pub island_hotkey_enabled: bool,
    pub island_hotkey: String,
    pub island_hotkey_error: bool,
    pub mouse_passthrough_enabled: bool,
    pub mouse_passthrough_key: String,
    pub mouse_passthrough_choices: Vec<&'static str>,
    pub hidden_busy: bool,
    pub hidden_error: Option<String>,
    pub hotkey_reply: Option<HotkeyReply>,
    /// 所有已迁移到玻璃界面的页面描述（由 daozai::settings_schema 投影真实状态）。
    pub pages: serde_json::Value,
    /// 宿主主动请求打开哪个玻璃页面。stamp 每次递增；页面只在新 stamp 时切换，
    /// 不会覆盖用户在宿主两次请求之间自己点选的导航。
    pub route: Option<RouteSnapshot>,
    /// 最近一次页面写入/动作的确认结果，送达后的下一拍清空。
    pub notice: Option<serde_json::Value>,
    /// 首次启动或迁移后的一次性品牌说明，由玻璃界面自身展示。
    pub welcome: Option<WelcomeSnapshot>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RouteSnapshot {
    pub page: String,
    pub stamp: u64,
    /// 从岛内某一具体插件进入时，在玻璃插件页中展开该插件详情。
    pub plugin: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WelcomeSnapshot {
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HotkeyReply {
    pub id: u64,
    pub ok: bool,
}

fn parse_event(message: &str) -> Option<WebEvent> {
    let value: Value = serde_json::from_str(message).ok()?;
    let kind = value.get("type")?.as_str()?;
    let id = value.get("id").and_then(Value::as_u64);
    match kind {
        "ready" => Some(WebEvent::Ready),
        "patch" => Some(WebEvent::Patch {
            id,
            changes: value.get("changes").cloned().unwrap_or(Value::Null),
        }),
        "action" => Some(WebEvent::Action {
            action: value.get("action")?.as_str()?.to_owned(),
            value: value.get("value").and_then(Value::as_str).map(str::to_owned),
            id,
        }),
        "window" => Some(WebEvent::Window {
            action: value.get("action")?.as_str()?.to_owned(),
        }),
        _ => None,
    }
}

/// 把 HWND 包装成 raw-window-handle，供 wry 作为子 WebView 的父窗口。
struct ParentWindow(HWND);

impl HasWindowHandle for ParentWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, wry::raw_window_handle::HandleError> {
        let handle = Win32WindowHandle::new(NonZeroIsize::new(self.0 .0 as isize).unwrap());
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CLOSE => {
            // 关闭按钮只藏起窗口，下次打开仍然秒开；页面状态由下一次推送刷新。
            let _ = ShowWindow(hwnd, SW_HIDE);
            CLOSE_REQUESTED.store(true, Ordering::SeqCst);
            notify_host();
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        // 固定大小；不让 DefWindowProc 把无边框窗口当普通窗格擦成白色。
        WM_NCCALCSIZE if wparam.0 != 0 => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn register_class() -> windows::core::Result<()> {
    use std::sync::Once;
    static REGISTER: Once = Once::new();
    REGISTER.call_once(|| unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let class = WNDCLASSW {
            style: WNDCLASS_STYLES(CS_HREDRAW.0 | CS_VREDRAW.0 | 0x0002_0000),
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(None, IDI_APPLICATION).unwrap_or_default(),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        RegisterClassW(&class);
    });
    Ok(())
}

fn work_area() -> RECT {
    unsafe {
        let mut cursor = windows::Win32::Foundation::POINT::default();
        let _ = GetCursorPos(&mut cursor);
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            return info.rcWork;
        }
        RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        }
    }
}

pub struct WebSettings {
    hwnd: HWND,
    webview: wry::WebView,
    rx: mpsc::Receiver<WebEvent>,
    visible: Cell<bool>,
    ready: Cell<bool>,
    theme_dark: Cell<bool>,
}

impl WebSettings {
    pub fn create(
        html: &'static str,
        dark: bool,
        notify: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        register_class().map_err(|error| format!("注册设置窗口类失败：{error}"))?;
        if let Ok(mut slot) = notifier().lock() {
            *slot = Some(Arc::new(notify));
        }
        CLOSE_REQUESTED.store(false, Ordering::SeqCst);
        unsafe {
            let instance = GetModuleHandleW(None).map_err(|e| format!("取得模块句柄失败：{e}"))?;
            let dpi = (GetDpiForSystem() as f64 / 96.0).max(1.0);
            let width = (WINDOW_WIDTH * dpi).round() as i32;
            let height = (WINDOW_HEIGHT * dpi).round() as i32;
            let work = work_area();
            let x = work.left + ((work.right - work.left - width) / 2).max(0);
            let y = work.top + ((work.bottom - work.top - height) / 2).max(0);
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW,
                CLASS_NAME,
                WINDOW_TITLE,
                WS_POPUP | WS_CLIPCHILDREN,
                x,
                y,
                width,
                height,
                None,
                None,
                instance,
                None,
            )
            .map_err(|error| format!("创建设置窗口失败：{error}"))?;

            // 圆角只交给 DWM 合成器裁切。不要再用 SetWindowRgn：GDI 区域只有 1-bit
            // 轮廓，22px 的半径又和 DWM 自己的圆角不一致，真实桌面上会露出灰色系统
            // 边框、白色月牙缝和阶梯状锯齿。DWM 的圆角带抗锯齿，WebView 内容直接
            // 铺到被裁切的边缘即可。
            let preference = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&preference as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
                std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            );
            // 无边框窗仍会沿系统圆角画一圈默认描边；明确关闭，保留干净的内容边缘。
            let border = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                (&border as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );

            let (tx, rx) = mpsc::channel::<WebEvent>();
            let background = if dark { (20, 24, 36, 255) } else { (238, 242, 250, 255) };
            let parent = ParentWindow(hwnd);
            let webview = wry::WebViewBuilder::new()
                .with_html(html.to_owned())
                .with_background_color(background)
                .with_bounds(wry::Rect {
                    position: wry::dpi::LogicalPosition::new(0.0, 0.0).into(),
                    size: wry::dpi::LogicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                })
                .with_visible(true)
                .with_devtools(cfg!(debug_assertions))
                .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
                .with_ipc_handler(move |request| {
                    let Some(event) = parse_event(request.body()) else { return };
                    if tx.send(event).is_ok() {
                        notify_host();
                    }
                })
                .build_as_child(&parent)
                .map_err(|error| {
                    let _ = DestroyWindow(hwnd);
                    format!("创建 WebView2 失败：{error}")
                })?;

            Ok(Self {
                hwnd,
                webview,
                rx,
                visible: Cell::new(false),
                ready: Cell::new(false),
                theme_dark: Cell::new(dark),
            })
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn is_visible(&self) -> bool {
        self.visible.get()
    }

    pub fn is_ready(&self) -> bool {
        self.ready.get()
    }

    pub fn mark_ready(&self) {
        self.ready.set(true);
    }

    /// 页面挂载完成后先写主题，让首帧就是正确的玻璃底色；随后再推状态。
    pub fn boot(&self, dark: bool) {
        self.theme_dark.set(dark);
        let _ = self.webview.evaluate_script(&format!(
            "window.xiyuBoot && window.xiyuBoot('{}')",
            if dark { "dark" } else { "cobalt" }
        ));
    }

    pub fn push(&self, snapshot: &Snapshot) -> Result<(), String> {
        let json = serde_json::to_string(snapshot).map_err(|error| error.to_string())?;
        self.webview
            .evaluate_script(&format!("window.xiyuReceive && window.xiyuReceive({json})"))
            .map_err(|error| error.to_string())
    }

    pub fn show(&self) {
        self.visible.set(true);
        let _ = self.webview.set_visible(true);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = BringWindowToTop(self.hwnd);
        }
        let _ = self.webview.focus();
    }

    pub fn hide(&self) {
        self.visible.set(false);
        let _ = self.webview.set_visible(false);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn minimize(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
        }
    }

    pub fn focus(&self) {
        self.visible.set(true);
        let _ = self.webview.set_visible(true);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
        }
        let _ = self.webview.focus();
    }

    /// 由页面顶栏 pointerdown 触发：把这次按下交给系统标题栏拖动循环。
    pub fn begin_drag(&self) {
        unsafe {
            let _ = ReleaseCapture();
            SendMessageW(
                self.hwnd,
                WM_NCLBUTTONDOWN,
                WPARAM(HTCAPTION as usize),
                LPARAM(0),
            );
        }
    }

    pub fn poll(&self) -> Vec<WebEvent> {
        let mut events = Vec::new();
        if CLOSE_REQUESTED.swap(false, Ordering::SeqCst) {
            events.push(WebEvent::Window { action: "native_close".into() });
        }
        while let Ok(event) = self.rx.try_recv() {
            events.push(event);
        }
        events
    }
}

impl Drop for WebSettings {
    fn drop(&mut self) {
        let _ = self.webview.set_visible(false);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

/// 服务端复核页面传来的快捷键：只接受仓库既有规则（至少一个 Alt/Ctrl/Shift，
/// 主键为 A-Z/0-9/F1-F12/空格，拒绝 F12 与 Alt+F4）。
pub fn valid_island_hotkey(value: &str) -> bool {
    crate::model::KeyCombination::parse_island(value).is_some()
}

/// 鼠标穿透按键名 -> 模型值；未知名字返回 None 而不是回退默认值。
pub fn parse_passthrough_key(value: &str) -> Option<crate::model::MousePassthroughKey> {
    let wanted = value.trim();
    crate::model::MousePassthroughKey::CHOICES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(wanted))
        .map(|(_, key)| *key)
}

pub fn passthrough_key_choices() -> Vec<&'static str> {
    crate::model::MousePassthroughKey::CHOICES.iter().map(|(name, _)| *name).collect()
}

/// 当前鼠标穿透按键的界面名称（与 CHOICES 同一张表）。
pub fn passthrough_key_name(key: crate::model::MousePassthroughKey) -> &'static str {
    key.name()
}
