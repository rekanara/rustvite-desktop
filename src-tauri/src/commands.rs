//! App-level commands: info, data folder, backup and error reports.

use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, State};

use crate::db::Database;
use crate::error::{AppError, CommandResult, ErrorCode};
use crate::i18n::t;
use crate::kernel::file_stamp;
use crate::{backup, dialogs, native, settings, updater};

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub log_dir: String,
    pub updater_enabled: bool,
    /// Set when the database cannot be used; the UI then offers a restore.
    pub database_error: Option<ErrorCode>,
}

#[tauri::command]
pub async fn app_info(app: AppHandle, db: State<'_, Database>) -> CommandResult<AppInfo> {
    let log_dir = app.path().app_log_dir().map_err(AppError::unexpected)?;
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: db.dir().display().to_string(),
        log_dir: log_dir.display().to_string(),
        updater_enabled: updater::enabled(&app),
        database_error: db.status().await,
    })
}

#[tauri::command]
pub async fn open_data_folder(db: State<'_, Database>) -> CommandResult<()> {
    let dir = db.dir().to_owned();
    tauri::async_runtime::spawn_blocking(move || native::open_folder(&dir))
        .await
        .map_err(AppError::unexpected)??;
    Ok(())
}

/// Asks where to save, then writes a backup. Returns the path, or nothing if
/// cancelled.
#[tauri::command]
pub async fn backup_database(
    app: AppHandle,
    db: State<'_, Database>,
) -> CommandResult<Option<String>> {
    let language = settings::service::language(&db).await;
    let name = format!(
        "{}-{}.db",
        t(language, "native.backup.fileName"),
        file_stamp()
    );
    let Some(path) = dialogs::save(&app, &name, "db").await? else {
        return Ok(None);
    };
    backup::backup(&db, &path).await?;
    log::info!("database backed up");
    Ok(Some(path.display().to_string()))
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    /// Where the data from before the restore was kept.
    pub safety_copy: Option<String>,
}

/// Asks for a backup and replaces all data with it. Returns nothing if cancelled.
#[tauri::command]
pub async fn restore_database(
    app: AppHandle,
    db: State<'_, Database>,
) -> CommandResult<Option<RestoreResult>> {
    let Some(path) = dialogs::open(&app, "db").await? else {
        return Ok(None);
    };
    let safety_copy = backup::restore(&db, &path).await?;
    log::info!("database restored from a backup");
    native::apply_settings(&app, settings::service::get_or_default(&db).await);
    Ok(Some(RestoreResult {
        safety_copy: safety_copy.map(|p| p.display().to_string()),
    }))
}

const MAX_REPORT: usize = 4_000;

/// Records a frontend crash in the log file (and Sentry, when enabled).
#[tauri::command]
pub fn report_frontend_error(message: String) {
    let message: String = message.chars().take(MAX_REPORT).collect();
    log::error!(target: "webview", "{message}");
    sentry::capture_message(&message, sentry::Level::Error);
}
