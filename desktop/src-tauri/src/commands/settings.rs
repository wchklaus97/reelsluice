use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use super::home_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopSettings {
    pub download_dir: String,
    pub default_referer: String,
    pub manifest_scan_dir: String,
    #[serde(default)]
    pub ingest_after_download: bool,
    #[serde(default)]
    pub ui_locale: String,
    #[serde(default = "default_theme")]
    pub ui_theme: String,
    #[serde(default)]
    pub welcome_completed: bool,
}

fn default_theme() -> String {
    "dark".to_string()
}

impl Default for DesktopSettings {
    fn default() -> Self {
        let home = home_dir();
        Self {
            download_dir: home.join("Downloads").display().to_string(),
            default_referer: String::new(),
            manifest_scan_dir: home.join("Downloads").display().to_string(),
            ingest_after_download: true,
            ui_locale: "en".to_string(),
            ui_theme: default_theme(),
            welcome_completed: false,
        }
    }
}

fn settings_path() -> PathBuf {
    home_dir().join(".reelsluice/desktop.json")
}

#[tauri::command]
pub fn load_desktop_settings() -> Result<DesktopSettings, String> {
    let path = settings_path();
    if !path.is_file() {
        let defaults = DesktopSettings::default();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        return Ok(defaults);
    }
    let data = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_desktop_settings(settings: DesktopSettings) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    fs::write(path, body).map_err(|e| e.to_string())
}
