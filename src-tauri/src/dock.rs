use tauri::{AppHandle, WebviewWindow};

#[cfg(any(target_os = "macos", test))]
fn parse_hide_dock_icon(content: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(content.trim_start_matches('\u{feff}'))
        .ok()
        .and_then(|value| value.get("hideDockIcon").and_then(|v| v.as_bool()))
        .unwrap_or(false)
}

#[cfg(any(target_os = "macos", test))]
fn should_show_dock_icon(hide_dock_icon: bool, lock_active: bool) -> bool {
    !hide_dock_icon || lock_active
}

#[cfg(target_os = "macos")]
mod macos {
    use super::{parse_hide_dock_icon, should_show_dock_icon, AppHandle};
    use crate::{load_settings, LockState, TrayState};
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy as Policy};
    use std::sync::atomic::{AtomicBool, Ordering};
    use tauri::{ActivationPolicy, App, Manager};

    struct HideDockIcon(AtomicBool);

    // Tao applies its launch policy before Tauri's setup callback. Choose it
    // before entering the event loop, including for a silent login launch.
    pub(crate) fn configure_startup(mut app: App) -> App {
        let hidden = parse_hide_dock_icon(&load_settings());
        app.manage(HideDockIcon(AtomicBool::new(hidden)));
        app.set_activation_policy(if hidden {
            ActivationPolicy::Accessory
        } else {
            ActivationPolicy::Regular
        });
        app
    }

    pub(super) fn apply(app: &AppHandle, requested: Option<bool>) -> Result<(), String> {
        dispatch2::run_on_main(|mtm| {
            let preference = app.state::<HideDockIcon>();
            let hidden = requested.unwrap_or_else(|| preference.0.load(Ordering::Relaxed));
            let locked = app.state::<LockState>().0.lock().unwrap().session.is_some();
            let policy = if should_show_dock_icon(hidden, locked) {
                Policy::Regular
            } else {
                Policy::Accessory
            };

            // Tauri's runtime setter only reports whether the event was
            // dispatched. Check AppKit's result before changing the preference.
            let application = NSApplication::sharedApplication(mtm);
            if application.activationPolicy() != policy {
                let focused = app
                    .webview_windows()
                    .into_values()
                    .find(|window| window.is_focused().unwrap_or(false));
                if !application.setActivationPolicy(policy) {
                    return Err("macOS rejected the Dock policy change".into());
                }
                if let Some(window) = focused {
                    let _ = window.set_focus();
                }
            }

            if requested.is_some() {
                // A macOS status menu opened on mouse-down can swallow the
                // mouse-up that reopens settings. Keep right-click for the menu.
                let tray = app.state::<TrayState>().0.lock().unwrap().clone();
                if let Some(tray) = tray {
                    let _ = tray.set_show_menu_on_left_click(!hidden);
                }
                preference.0.store(hidden, Ordering::Relaxed);
            }
            Ok(())
        })
    }
}

#[cfg(target_os = "macos")]
pub(crate) use macos::configure_startup;

#[cfg(target_os = "macos")]
pub(super) fn sync_for_lock(app: &AppHandle) {
    if let Err(error) = macos::apply(app, None) {
        eprintln!("Dock activation policy update failed: {error}");
    }
}

#[cfg(not(target_os = "macos"))]
pub(super) fn sync_for_lock(_app: &AppHandle) {}

#[tauri::command]
pub(super) fn supports_dock_icon_hiding() -> bool {
    cfg!(target_os = "macos")
}

#[tauri::command]
pub(super) fn set_dock_icon_hidden(
    window: WebviewWindow,
    app: AppHandle,
    hidden: bool,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("main window required".into());
    }
    #[cfg(target_os = "macos")]
    {
        macos::apply(&app, Some(hidden))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, hidden);
        Err("Dock preferences require macOS".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_icon_visibility_only_hides_when_requested_outside_lock_sessions() {
        assert!(should_show_dock_icon(false, false));
        assert!(should_show_dock_icon(false, true));
        assert!(!should_show_dock_icon(true, false));
        assert!(should_show_dock_icon(true, true));
    }

    #[test]
    fn hide_dock_icon_setting_requires_literal_boolean_true() {
        assert!(parse_hide_dock_icon(r#"{"hideDockIcon":true}"#));
        assert!(parse_hide_dock_icon("\u{feff}{\"hideDockIcon\":true}"));
        assert!(!parse_hide_dock_icon(r#"{"hideDockIcon":false}"#));
        assert!(!parse_hide_dock_icon(r#"{"hideDockIcon":"true"}"#));
        assert!(!parse_hide_dock_icon(r#"{}"#));
        assert!(!parse_hide_dock_icon(""));
        assert!(!parse_hide_dock_icon("not json"));
    }
}
