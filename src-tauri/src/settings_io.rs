use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use tauri::WebviewWindow;
use tauri_plugin_dialog::DialogExt;

const MAX_BYTES: u64 = 2 * 1024 * 1024;

pub(crate) fn write_json(path: &Path, data: &str) -> Result<(), String> {
    let parent = path.parent().ok_or("Invalid destination")?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    file.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
    file.as_file().sync_all().map_err(|e| e.to_string())?;
    file.persist(path).map_err(|e| e.error.to_string())?;
    Ok(())
}

fn read_json(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Expected a file".into());
    }
    let mut text = String::new();
    file.take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() as u64 > MAX_BYTES {
        return Err("too_large".into());
    }
    Ok(text)
}

// The file path comes only from the OS picker, never from the webview.
#[tauri::command]
pub(crate) async fn import_settings(window: WebviewWindow) -> Result<Option<String>, String> {
    if window.label() != "main" {
        return Err("main window required".into());
    }
    let file = window
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("JSON", &["json"])
        .blocking_pick_file();
    file.map(|f| read_json(&f.into_path().map_err(|e| e.to_string())?))
        .transpose()
}

#[tauri::command]
pub(crate) async fn export_settings(window: WebviewWindow, data: String) -> Result<bool, String> {
    if window.label() != "main" {
        return Err("main window required".into());
    }
    if data.len() as u64 > MAX_BYTES {
        return Err("too_large".into());
    }
    let Some(file) = window
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("JSON", &["json"])
        .set_file_name("health-reminder.json")
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    if path
        .canonicalize()
        .is_ok_and(|p| Some(p) == super::get_settings_path().canonicalize().ok())
    {
        return Err("active_settings".into());
    }
    write_json(&path, &data)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_files_roundtrip_unicode_and_replace_without_trailing_data() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("提醒 备份.json");
        let json = r#"{"title":"午间散步"}"#;
        write_json(&file, json).unwrap();
        assert_eq!(read_json(&file).unwrap(), json);
        write_json(&file, "{}").unwrap();
        assert_eq!(read_json(&file).unwrap(), "{}");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn rejects_non_files_invalid_utf8_and_oversize_input() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.json");
        assert!(read_json(dir.path()).is_err());
        std::fs::write(&file, [0xff]).unwrap();
        assert!(read_json(&file).is_err());
        File::create(&file).unwrap().set_len(MAX_BYTES + 1).unwrap();
        assert_eq!(read_json(&file).unwrap_err(), "too_large");
    }
}
