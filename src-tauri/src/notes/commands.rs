use tauri::{AppHandle, State};
use uuid::Uuid;

use super::{Note, NoteFilter, NoteInput, NoteStats, service};
use crate::db::Database;
use crate::dialogs;
use crate::error::{AppError, CommandResult};
use crate::export::{self, ExportFormat};
use crate::i18n::t;
use crate::kernel::{Page, PageRequest, file_stamp};
use crate::settings;

/// Ids are parsed at the boundary, so nothing below handles malformed ones.
fn parse_id(id: &str) -> Result<String, AppError> {
    Uuid::parse_str(id)
        .map(|id| id.to_string())
        .map_err(|_| AppError::NotFound)
}

#[tauri::command]
pub async fn list_notes(
    db: State<'_, Database>,
    filter: NoteFilter,
    page: PageRequest,
) -> CommandResult<Page<Note>> {
    Ok(service::list(&*db.pool().await?, &filter, page).await?)
}

#[tauri::command]
pub async fn note_stats(db: State<'_, Database>) -> CommandResult<NoteStats> {
    Ok(service::stats(&*db.pool().await?).await?)
}

#[tauri::command]
pub async fn create_note(db: State<'_, Database>, input: NoteInput) -> CommandResult<Note> {
    Ok(service::create(&*db.pool().await?, input).await?)
}

#[tauri::command]
pub async fn update_note(
    db: State<'_, Database>,
    id: String,
    input: NoteInput,
) -> CommandResult<Note> {
    Ok(service::update(&*db.pool().await?, &parse_id(&id)?, input).await?)
}

#[tauri::command]
pub async fn delete_note(db: State<'_, Database>, id: String) -> CommandResult<()> {
    Ok(service::delete(&*db.pool().await?, &parse_id(&id)?).await?)
}

#[tauri::command]
pub async fn restore_note(db: State<'_, Database>, id: String) -> CommandResult<()> {
    Ok(service::restore(&*db.pool().await?, &parse_id(&id)?).await?)
}

/// Asks where to save, then exports. Returns the path, or nothing if cancelled.
#[tauri::command]
pub async fn export_notes(
    app: AppHandle,
    db: State<'_, Database>,
    filter: NoteFilter,
    format: ExportFormat,
) -> CommandResult<Option<String>> {
    let language = settings::service::language(&db).await;
    let extension = format.extension();
    let name = format!(
        "{}-{}.{extension}",
        t(language, "native.export.fileName"),
        file_stamp()
    );
    let Some(path) = dialogs::save(&app, &name, extension).await? else {
        return Ok(None);
    };
    db.ensure_not_live(&path)?;
    let table = service::export_table(&*db.pool().await?, &filter, language).await?;
    let target = path.clone();
    tauri::async_runtime::spawn_blocking(move || export::write(&table, format, &target))
        .await
        .map_err(AppError::unexpected)??;
    Ok(Some(path.display().to_string()))
}
