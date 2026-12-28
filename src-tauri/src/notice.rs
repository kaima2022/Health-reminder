use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

const LABEL: &str = "shortcut-notice";

#[derive(Default, Clone, serde::Serialize)]
pub(super) struct Notice {
    serial: u64,
    text: String,
}

#[derive(Default)]
pub(super) struct NoticeState(Mutex<Notice>);

// Creating a WebView2 window from a synchronous IPC callback can deadlock.
// Serialize creation on the async side, independently of the notice payload.
static CREATE: Mutex<()> = Mutex::new(());

#[tauri::command]
pub(super) async fn show_shortcut_notice(
    app: AppHandle,
    window: WebviewWindow,
    text: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("main window required".into());
    }
    let current = {
        let state = app.state::<NoticeState>();
        let mut latest = state.0.lock().unwrap();
        latest.serial += 1;
        latest.text = text.chars().take(240).collect();
        latest.clone()
    };
    let _creating = CREATE.lock().unwrap();
    if app.get_webview_window(LABEL).is_none() {
        let builder = WebviewWindowBuilder::new(
            &app,
            LABEL,
            WebviewUrl::App("index.html?mode=shortcut-notice".into()),
        )
        .title("Health Reminder")
        .inner_size(368.0, 64.0)
        .decorations(false)
        .resizable(false)
        .visible(false)
        .focused(false)
        .focusable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false);
        #[cfg(not(target_os = "macos"))]
        let builder = builder
            .transparent(true)
            .background_color(tauri::utils::config::Color(0, 0, 0, 0));
        let toast = builder.build().map_err(|e| e.to_string())?;
        let _ = toast.set_ignore_cursor_events(true);
    }
    app.emit_to(LABEL, "shortcut-notice", current)
        .map_err(|e| e.to_string())
}

// The initial event may precede the new webview's first listener.
#[tauri::command]
pub(super) fn current_shortcut_notice(
    window: WebviewWindow,
    state: State<NoticeState>,
) -> Result<Notice, String> {
    if window.label() != LABEL {
        return Err("notice window required".into());
    }
    Ok(state.0.lock().unwrap().clone())
}

#[tauri::command]
pub(super) fn set_notice_visible(
    window: WebviewWindow,
    state: State<NoticeState>,
    serial: u64,
    visible: bool,
) -> Result<(), String> {
    if window.label() != LABEL || serial != state.0.lock().unwrap().serial {
        return Ok(());
    }
    if !visible {
        return window.hide().map_err(|e| e.to_string());
    }
    let monitor = window
        .cursor_position()
        .ok()
        .and_then(|point| window.monitor_from_point(point.x, point.y).ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let area = monitor.work_area();
        let size = window.outer_size().map_err(|e| e.to_string())?;
        let x = area.position.x + area.size.width.saturating_sub(size.width) as i32 / 2;
        let y =
            area.position.y + (area.size.height.saturating_sub(size.height) as f64 * 0.78) as i32;
        window
            .set_position(PhysicalPosition::new(x, y))
            .map_err(|e| e.to_string())?;
    }
    window.show().map_err(|e| e.to_string())
}
