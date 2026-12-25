use tauri::{AppHandle, State};

use super::{Settings, service};
use crate::db::Database;
use crate::error::CommandResult;
use crate::native;

#[tauri::command]
pub async fn get_settings(db: State<'_, Database>) -> CommandResult<Settings> {
    Ok(service::get(&*db.pool().await?).await?)
}

/// Saves, then applies them to the native side (title bar, menus, tray).
#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    db: State<'_, Database>,
    settings: Settings,
) -> CommandResult<Settings> {
    let saved = service::update(&*db.pool().await?, settings).await?;
    native::apply_settings(&app, saved);
    Ok(saved)
}
