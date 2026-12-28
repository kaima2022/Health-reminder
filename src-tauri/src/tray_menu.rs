use super::{
    get_countdowns, get_task_display_title, get_timer_state, get_tray_text, CountdownInfo,
    LanguageState, TaskConfig, TimerState,
};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::menu::{IsMenuItem, Menu, MenuItem, Submenu};
use tauri::{AppHandle, Manager, Wry};

#[derive(Default)]
pub(super) struct MenuState(Mutex<Items>);
pub(super) struct NativeMenu(pub(super) Menu<Wry>);

#[derive(Default)]
struct Items {
    hints: HashMap<String, String>,
    pause: Option<MenuItem<Wry>>,
    tasks: HashMap<String, TaskItem>,
}

struct TaskItem {
    item: MenuItem<Wry>,
    title: String,
    suffix: String,
    last: String,
}

pub(super) fn enabled_tasks(state: &TimerState) -> Vec<TaskConfig> {
    state
        .task_order
        .iter()
        .filter_map(|id| state.tasks.get(id))
        .filter(|timer| timer.config.enabled)
        .map(|timer| timer.config.clone())
        .collect()
}

fn suffix(hints: &HashMap<String, String>, action: &str, hold: bool, lang: &str) -> String {
    let Some(key) = hints.get(action) else {
        return String::new();
    };
    match (lang, hold) {
        ("en-US", true) => format!(" (hold {key} for 3s)"),
        ("en-US", false) => format!(" ({key})"),
        (_, true) => format!("（长按 {key} 3 秒）"),
        (_, false) => format!("（{key}）"),
    }
}

fn remaining(seconds: u64) -> String {
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    }
}

pub(super) fn set_hints(app: &AppHandle, hints: HashMap<String, String>) {
    let state = app.state::<MenuState>();
    {
        let mut items = state.0.lock().unwrap();
        if items.hints == hints {
            return;
        }
        items.hints = hints;
    }
    rebuild(app);
}

pub(super) fn update_pause(app: &AppHandle, paused: bool) {
    let lang = app.state::<LanguageState>().0.lock().unwrap().clone();
    let state = app.state::<MenuState>();
    let items = state.0.lock().unwrap();
    if let Some(item) = items.pause.as_ref() {
        let text = get_tray_text(if paused { "resume" } else { "pause" }, &lang);
        let _ = item.set_text(format!(
            "{text}{}",
            suffix(&items.hints, "toggle", false, &lang)
        ));
    }
}

// Only change the visible text. Replacing the submenu on every tick would
// dismiss an open menu and repeatedly allocate native menu handles.
pub(super) fn update_countdowns(app: &AppHandle, countdowns: &[CountdownInfo]) {
    let state = app.state::<MenuState>();
    let mut items = state.0.lock().unwrap();
    for time in countdowns {
        if let Some(task) = items.tasks.get_mut(&time.id) {
            let label = format!(
                "{} · {}{}",
                task.title,
                remaining(time.remaining),
                task.suffix
            );
            if task.last != label && task.item.set_text(&label).is_ok() {
                task.last = label;
            }
        }
    }
}

pub(super) fn rebuild(app: &AppHandle) {
    if let Err(error) = try_rebuild(app) {
        eprintln!("Tray menu update failed: {error}");
    }
}

fn try_rebuild(app: &AppHandle) -> tauri::Result<()> {
    let (tasks, paused) = {
        let timers = get_timer_state().lock().unwrap();
        (enabled_tasks(&timers), timers.paused)
    };
    let lang = app.state::<LanguageState>().0.lock().unwrap().clone();
    let state = app.state::<MenuState>();
    let hints = state.0.lock().unwrap().hints.clone();
    let item = |id: &str, label: &str, key: &str, hold: bool| {
        let title = format!(
            "{}{}",
            get_tray_text(label, &lang),
            suffix(&hints, key, hold, &lang)
        );
        MenuItem::with_id(app, id, title, true, None::<&str>)
    };
    let show = item("show", "show", "main", false)?;
    let floating = item("floating", "floating", "floating", false)?;
    let pause = item(
        "pause",
        if paused { "resume" } else { "pause" },
        "toggle",
        false,
    )?;
    let reset = item("reset", "reset", "toggle", true)?;
    let restart = item("restart", "restart", "", false)?;
    let quit = item("quit", "quit", "", false)?;
    let mut entries = Vec::new();
    for task in tasks {
        let title = get_task_display_title(&task.id, &task.title, &lang).replace('&', "&&");
        let key = format!("task:{}", task.id);
        let item = MenuItem::with_id(
            app,
            format!("reset_task_{}", task.id),
            &title,
            true,
            None::<&str>,
        )?;
        entries.push((
            task.id,
            TaskItem {
                item,
                title,
                suffix: suffix(&hints, &key, true, &lang),
                last: String::new(),
            },
        ));
    }
    let refs: Vec<&dyn IsMenuItem<Wry>> = entries
        .iter()
        .map(|(_, task)| &task.item as &dyn IsMenuItem<Wry>)
        .collect();
    let submenu = Submenu::with_items(
        app,
        get_tray_text("reset_submenu", &lang),
        !refs.is_empty(),
        &refs,
    )?;
    // On Linux an attached menu can be edited but cannot be replaced.
    let native = app.state::<NativeMenu>();
    for item in native.0.items()? {
        native.0.remove(&item)?;
    }
    native
        .0
        .append_items(&[&show, &floating, &pause, &reset, &submenu, &restart, &quit])?;
    let mut items = state.0.lock().unwrap();
    items.tasks = entries.into_iter().collect();
    items.pause = Some(pause);
    drop(items);
    update_countdowns(app, &get_countdowns());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_and_shortcut_labels_distinguish_short_and_long_press() {
        assert_eq!(remaining(5), "00:05");
        assert_eq!(remaining(3662), "1:01:02");
        let hints = HashMap::from([("toggle".into(), "Ctrl + P".into())]);
        assert_eq!(suffix(&hints, "toggle", false, "zh-CN"), "（Ctrl + P）");
        assert_eq!(
            suffix(&hints, "toggle", true, "en-US"),
            " (hold Ctrl + P for 3s)"
        );
        assert_eq!(suffix(&hints, "main", false, "en-US"), "");
    }
}
