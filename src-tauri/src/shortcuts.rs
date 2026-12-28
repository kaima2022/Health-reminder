use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[derive(Default)]
pub(crate) struct RegisteredShortcuts(Mutex<HashSet<Shortcut>>);

fn parse_shortcuts(keys: Vec<String>) -> Result<HashSet<Shortcut>, String> {
    let mut result = HashSet::new();
    for key in keys {
        let shortcut = key.parse::<Shortcut>().map_err(|_| key.clone())?;
        if !shortcut
            .mods
            .intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER)
            || shortcut.to_string() != key
            || !result.insert(shortcut)
        {
            return Err(key);
        }
    }
    Ok(result)
}

// Reserve additions first. A conflict must leave the previous bindings usable.
fn replace_shortcuts(
    current: &mut HashSet<Shortcut>,
    wanted: HashSet<Shortcut>,
    register: impl Fn(Shortcut) -> bool,
    unregister: impl Fn(Shortcut) -> bool,
) -> Result<(), String> {
    let previous = current.clone();
    let mut apply = |target: &HashSet<Shortcut>| {
        for &key in target {
            if !current.contains(&key) {
                if !register(key) {
                    return Err(key.to_string());
                }
                current.insert(key);
            }
        }
        for key in current.difference(target).copied().collect::<Vec<_>>() {
            if !unregister(key) {
                return Err(key.to_string());
            }
            current.remove(&key);
        }
        Ok(())
    };
    if let Err(error) = apply(&wanted) {
        let _ = apply(&previous);
        return Err(error);
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn set_global_shortcuts(
    window: WebviewWindow,
    app: AppHandle,
    state: State<RegisteredShortcuts>,
    shortcuts: Vec<String>,
    hints: Option<HashMap<String, String>>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("main window required".into());
    }
    let wanted = parse_shortcuts(shortcuts)?;
    register_keys(&app, &state, wanted)?;
    super::tray_menu::set_hints(&app, hints.unwrap_or_default());
    Ok(())
}

fn register_keys(
    app: &AppHandle,
    state: &RegisteredShortcuts,
    wanted: HashSet<Shortcut>,
) -> Result<(), String> {
    let mut current = state.0.lock().unwrap();
    if *current == wanted {
        return Ok(());
    }
    // Initialize on first use. An unavailable desktop hotkey service must not
    // prevent the reminder from starting.
    if app
        .try_state::<tauri_plugin_global_shortcut::GlobalShortcut<tauri::Wry>>()
        .is_none()
    {
        let plugin = tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, shortcut, event| {
                let _ = app.emit_to(
                    "main",
                    "global-shortcut",
                    serde_json::json!({
                        "key": shortcut.to_string(),
                        "pressed": event.state == ShortcutState::Pressed,
                    }),
                );
            })
            .build();
        app.plugin(plugin).map_err(|e| e.to_string())?;
    }
    let manager = app.global_shortcut();
    replace_shortcuts(
        &mut current,
        wanted,
        |key| manager.register(key).is_ok(),
        |key| manager.unregister(key).is_ok(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn rejects_plain_keys_and_duplicate_bindings() {
        for key in ["KeyA", "shift+KeyB", "control+Bogus"] {
            assert!(parse_shortcuts(vec![key.into()]).is_err());
        }
        assert!(parse_shortcuts(vec!["alt+KeyP".into(); 2]).is_err());
        assert!(parse_shortcuts(vec![
            "control+alt+KeyP".into(),
            "shift+super+Digit1".into(),
            "alt+F8".into()
        ])
        .is_ok());
    }

    #[test]
    fn conflict_rolls_back_additions_and_disabling_releases_keys() {
        let old = parse_shortcuts(vec!["control+alt+KeyP".into()]).unwrap();
        let mut current = old.clone();
        let os = RefCell::new(old.clone());
        let wanted = parse_shortcuts(vec!["alt+KeyA".into(), "alt+KeyB".into()]).unwrap();
        let unregister = |key: Shortcut| os.borrow_mut().remove(&key);
        let result = replace_shortcuts(
            &mut current,
            wanted,
            |key| {
                let mut keys = os.borrow_mut();
                keys.len() < 2 && keys.insert(key)
            },
            unregister,
        );
        assert!(result.is_err());
        assert_eq!(current, old);
        assert_eq!(*os.borrow(), old);
        assert!(
            replace_shortcuts(&mut current, HashSet::new(), |_| unreachable!(), |_| false).is_err()
        );
        assert_eq!(current, old);
        replace_shortcuts(&mut current, HashSet::new(), |_| unreachable!(), unregister).unwrap();
        assert!(os.borrow().is_empty());
    }
}
