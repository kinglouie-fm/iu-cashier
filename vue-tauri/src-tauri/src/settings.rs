use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// App-wide settings stored as JSON in the app data directory.
#[derive(Clone, Deserialize, Serialize, Default)]
pub struct AppSettings {
    /// Optional custom backup destination chosen in Settings.
    pub backups_dir: Option<String>,
}

/// Read app settings, returning defaults when the settings file does not exist yet.
pub fn read_settings(app: &AppHandle) -> Result<AppSettings, String> {
    let path = settings_path(app)?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let content =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read app settings: {}", e))?;
    serde_json::from_str(&content).map_err(|e| format!("Failed to parse app settings: {}", e))
}

/// Persist app settings as pretty JSON in the shared app data directory.
pub fn write_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app)?;
    let content = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize app settings: {}", e))?;
    fs::write(path, content).map_err(|e| format!("Failed to write app settings: {}", e))
}

/// Path to the JSON settings file used by backup.
pub fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {}", e))?;
    fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    Ok(app_data_dir.join("backup_settings.json"))
}
