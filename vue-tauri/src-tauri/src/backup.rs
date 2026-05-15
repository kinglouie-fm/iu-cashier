use crate::settings::{self, AppSettings};
use crate::time;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// Result returned after a manual or automatic backup attempt.
#[derive(Serialize)]
pub struct BackupResult {
    pub created: bool,
    pub label: String,
    pub backup_path: String,
    pub database_path: String,
    pub pdfs_path: String,
    pub created_at: String,
}

/// Paths and latest backup information shown in Settings.
#[derive(Serialize)]
pub struct BackupStatus {
    pub backups_dir: String,
    pub default_backups_dir: String,
    pub custom_backups_dir: Option<String>,
    pub database_path: String,
    pub pdfs_path: String,
    pub latest_backup: Option<String>,
}

/// Create a backup containing the SQLite database and generated PDF folder.
///
/// Manual backups receive a timestamped folder name. Automatic backups use stable labels
/// such as `auto_midday`, making repeated scheduler checks idempotent for a given day.
pub fn create_backup(app: &AppHandle, label: Option<String>) -> Result<BackupResult, String> {
    migrate_legacy_runtime_files(app)?;
    let paths = backup_paths(app)?;
    fs::create_dir_all(&paths.backups_dir)
        .map_err(|e| format!("Failed to create backup directory: {}", e))?;

    let backup_label = sanitize_label(
        label
            .unwrap_or_else(|| "manual".to_string())
            .trim()
            .to_string(),
    );
    let created_at = time::timestamp_minutes();
    let day = time::now().format("%Y-%m-%d").to_string();
    let timestamp = time::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    // Automatic labels are stable per slot so repeated scheduler checks stay idempotent.
    let unique_label = if backup_label.starts_with("auto_") {
        backup_label.clone()
    } else {
        format!("{}_{}", backup_label, timestamp)
    };
    let backup_dir = paths.backups_dir.join(day).join(unique_label);

    if backup_dir.exists() {
        return Ok(BackupResult {
            created: false,
            label: backup_label,
            backup_path: backup_dir.to_string_lossy().to_string(),
            database_path: paths.database_path.to_string_lossy().to_string(),
            pdfs_path: paths.pdfs_path.to_string_lossy().to_string(),
            created_at,
        });
    }

    fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Failed to create backup folder: {}", e))?;

    let database_backup = backup_dir.join("database.sqlite");
    fs::copy(&paths.database_path, &database_backup)
        .map_err(|e| format!("Failed to copy database: {}", e))?;

    let pdfs_backup = backup_dir.join("generated_pdfs");
    if paths.pdfs_path.exists() {
        copy_dir_recursive(&paths.pdfs_path, &pdfs_backup)
            .map_err(|e| format!("Failed to copy generated PDFs: {}", e))?;
    } else {
        fs::create_dir_all(&pdfs_backup)
            .map_err(|e| format!("Failed to create empty PDF backup folder: {}", e))?;
    }

    Ok(BackupResult {
        created: true,
        label: backup_label,
        backup_path: backup_dir.to_string_lossy().to_string(),
        database_path: paths.database_path.to_string_lossy().to_string(),
        pdfs_path: paths.pdfs_path.to_string_lossy().to_string(),
        created_at,
    })
}

/// Return current backup paths and the most recently modified backup folder.
pub fn backup_status(app: &AppHandle) -> Result<BackupStatus, String> {
    migrate_legacy_runtime_files(app)?;
    ensure_runtime_dirs(app)?;
    let paths = backup_paths(app)?;
    let latest_backup = find_latest_backup(&paths.backups_dir);

    Ok(BackupStatus {
        backups_dir: paths.backups_dir.to_string_lossy().to_string(),
        default_backups_dir: paths.default_backups_dir.to_string_lossy().to_string(),
        custom_backups_dir: paths
            .custom_backups_dir
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        database_path: paths.database_path.to_string_lossy().to_string(),
        pdfs_path: paths.pdfs_path.to_string_lossy().to_string(),
        latest_backup,
    })
}

/// Store a custom backup destination selected in Settings.
///
/// The folder is created immediately so configuration errors are reported before the
/// scheduler or manual backup needs the path.
pub fn set_backup_folder(app: &AppHandle, folder_path: String) -> Result<BackupStatus, String> {
    let trimmed = folder_path.trim();
    if trimmed.is_empty() {
        return Err("Backup folder path cannot be empty".to_string());
    }

    let folder = PathBuf::from(trimmed);
    fs::create_dir_all(&folder)
        .map_err(|e| format!("Failed to create selected backup folder: {}", e))?;

    let mut settings = read_settings(app)?;
    settings.backups_dir = Some(folder.to_string_lossy().to_string());
    write_settings(app, &settings)?;
    backup_status(app)
}

/// Remove the custom backup destination and return to the app-managed default folder.
pub fn reset_backup_folder(app: &AppHandle) -> Result<BackupStatus, String> {
    let mut settings = read_settings(app)?;
    settings.backups_dir = None;
    write_settings(app, &settings)?;
    backup_status(app)
}

/// Create app-managed folders used by the database, PDFs, and default backups.
pub fn ensure_runtime_dirs(app: &AppHandle) -> Result<(), String> {
    let paths = backup_paths(app)?;
    fs::create_dir_all(&paths.backups_dir)
        .map_err(|e| format!("Failed to create backup directory: {}", e))?;
    fs::create_dir_all(&paths.pdfs_path)
        .map_err(|e| format!("Failed to create generated PDFs directory: {}", e))?;
    Ok(())
}

/// Internal path bundle used so backup code resolves paths in one place.
struct BackupPaths {
    backups_dir: PathBuf,
    default_backups_dir: PathBuf,
    custom_backups_dir: Option<PathBuf>,
    database_path: PathBuf,
    pdfs_path: PathBuf,
}

/// Resolve all runtime paths needed for backup creation and status display.
fn backup_paths(app: &AppHandle) -> Result<BackupPaths, String> {
    let app_data_dir = app_data_dir(app)?;
    let database_path = app_data_dir.join("database.sqlite");

    let default_backups_dir = app_data_dir.join("backups");
    let settings = read_settings(app)?;
    let custom_backups_dir = settings.backups_dir.as_ref().map(PathBuf::from);
    let backups_dir = custom_backups_dir
        .clone()
        .unwrap_or_else(|| default_backups_dir.clone());

    Ok(BackupPaths {
        backups_dir,
        default_backups_dir,
        custom_backups_dir,
        database_path,
        pdfs_path: app_data_dir.join("generated_pdfs"),
    })
}

/// Read shared app settings used by backup configuration.
fn read_settings(app: &AppHandle) -> Result<AppSettings, String> {
    settings::read_settings(app)
}

/// Write shared app settings used by backup configuration.
fn write_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    settings::write_settings(app, settings)
}

/// Copy old runtime files from the former config directory into the app data directory.
///
/// Migration is best-effort and non-destructive: existing files in the new location are
/// preserved, so repeated startup calls are safe.
pub fn migrate_legacy_runtime_files(app: &AppHandle) -> Result<(), String> {
    let app_data_dir = app_data_dir(app)?;
    fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;

    let Some(config_dir) = dirs::config_dir() else {
        return Ok(());
    };
    let legacy_dir = config_dir.join("vue-tauri");

    // Best-effort migration keeps existing installs working after the runtime path change.
    copy_legacy_file(
        &legacy_dir.join("backup_settings.json"),
        &app_data_dir.join("backup_settings.json"),
    )?;
    copy_legacy_dir(
        &legacy_dir.join("generated_pdfs"),
        &app_data_dir.join("generated_pdfs"),
    )?;
    copy_legacy_dir(&legacy_dir.join("backups"), &app_data_dir.join("backups"))?;

    Ok(())
}

/// Resolve Tauri's app data directory with a project-specific error message.
fn app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {}", e))
}

/// Copy a single legacy file only when the destination does not already exist.
fn copy_legacy_file(source: &Path, destination: &Path) -> Result<(), String> {
    if !source.exists() || destination.exists() {
        return Ok(());
    }

    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create migration directory: {}", e))?;
    }
    fs::copy(source, destination)
        .map(|_| ())
        .map_err(|e| format!("Failed to migrate legacy file {:?}: {}", source, e))
}

/// Copy a legacy directory only when the destination does not already exist.
fn copy_legacy_dir(source: &Path, destination: &Path) -> Result<(), String> {
    if !source.exists() || destination.exists() {
        return Ok(());
    }

    copy_dir_recursive(source, destination)
        .map_err(|e| format!("Failed to migrate legacy directory {:?}: {}", source, e))
}

/// Recursively copy a directory tree, preserving file names and subfolders.
fn copy_dir_recursive(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        if source_path.is_dir() {
            copy_dir_recursive(&source_path, &destination_path)?;
        } else {
            fs::copy(&source_path, &destination_path)?;
        }
    }
    Ok(())
}

/// Find the latest backup folder by modification time.
fn find_latest_backup(backups_dir: &Path) -> Option<String> {
    let mut latest: Option<(std::time::SystemTime, PathBuf)> = None;
    collect_backup_dirs(backups_dir, &mut latest);
    latest.map(|(_, path)| path.to_string_lossy().to_string())
}

/// Recursively scan backup folders and keep the newest directory containing a database copy.
fn collect_backup_dirs(dir: &Path, latest: &mut Option<(std::time::SystemTime, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        if path.join("database.sqlite").exists() {
            let modified = entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            match latest {
                Some((current, _)) if *current >= modified => {}
                _ => *latest = Some((modified, path.clone())),
            }
        }

        collect_backup_dirs(&path, latest);
    }
}

/// Convert a user/system label into a filesystem-safe folder name.
fn sanitize_label(label: String) -> String {
    let sanitized: String = label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();

    if sanitized.is_empty() {
        "manual".to_string()
    } else {
        sanitized
    }
}
