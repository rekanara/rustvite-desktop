//! Native file dialogs. They are opened from Rust only, so the webview never
//! handles paths and needs no file or dialog permission.

use std::path::PathBuf;

use tauri::AppHandle;
#[cfg(desktop)]
use tauri::Manager;
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder, FilePath};
use tokio::sync::oneshot;

use crate::error::{AppError, AppResult};

fn dialog(app: &AppHandle) -> FileDialogBuilder<tauri::Wry> {
    let dialog = app.dialog().file();
    #[cfg(desktop)]
    if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW) {
        return dialog.set_parent(&window);
    }
    dialog
}

async fn answer(picked: oneshot::Receiver<Option<FilePath>>) -> AppResult<Option<PathBuf>> {
    // Android returns content:// URIs, which are not paths; see "Mobile" in the README.
    picked
        .await
        .map_err(AppError::unexpected)?
        .map(|path| path.into_path().map_err(AppError::unexpected))
        .transpose()
}

/// Asks where to save. `None` means the user cancelled.
pub async fn save(app: &AppHandle, name: &str, extension: &str) -> AppResult<Option<PathBuf>> {
    let (tx, rx) = oneshot::channel();
    dialog(app)
        .set_file_name(name)
        .add_filter(extension.to_uppercase(), &[extension])
        .save_file(move |path| {
            let _ = tx.send(path);
        });
    answer(rx).await
}

/// Asks for an existing file. `None` means the user cancelled.
pub async fn open(app: &AppHandle, extension: &str) -> AppResult<Option<PathBuf>> {
    let (tx, rx) = oneshot::channel();
    dialog(app)
        .add_filter(extension.to_uppercase(), &[extension])
        .pick_file(move |path| {
            let _ = tx.send(path);
        });
    answer(rx).await
}
