//! Signed updates. The check and the install both run in Rust, so the webview
//! can only ask for them, never choose what gets installed.

use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, ipc::Channel};

#[cfg(mobile)]
use crate::error::AppError;
use crate::error::CommandResult;

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub notes: Option<String>,
}

/// Percent downloaded, or `None` when the server does not send the size.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub percent: Option<u8>,
}

/// Off in development and until a public key is set in `tauri.conf.json`.
pub fn enabled(app: &AppHandle) -> bool {
    !tauri::is_dev() && cfg!(desktop) && has_public_key(app)
}

fn has_public_key(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|c| c.get("pubkey"))
        .and_then(|k| k.as_str())
        .is_some_and(|k| !k.is_empty())
}

#[cfg(desktop)]
mod imp {
    use tauri::{AppHandle, Manager};
    use tauri_plugin_updater::{Update, UpdaterExt};
    use tokio::sync::Mutex;

    use super::{UpdateProgress, enabled};
    use crate::error::{AppError, AppResult};

    /// The update the user was shown, so that exact one gets installed.
    #[derive(Default)]
    pub struct PendingUpdate(Mutex<Option<Update>>);

    fn failed(e: impl std::fmt::Display) -> AppError {
        AppError::Update(e.to_string())
    }

    pub async fn check(app: &AppHandle) -> AppResult<Option<(String, Option<String>)>> {
        if !enabled(app) {
            return Err(AppError::UpdaterDisabled);
        }
        let update = app
            .updater()
            .map_err(failed)?
            .check()
            .await
            .map_err(failed)?;
        let info = update.as_ref().map(|u| (u.version.clone(), u.body.clone()));
        *app.state::<PendingUpdate>().0.lock().await = update;
        Ok(info)
    }

    pub async fn install(
        app: &AppHandle,
        on_progress: impl Fn(UpdateProgress) + Send,
    ) -> AppResult<()> {
        let pending = app.state::<PendingUpdate>();
        let slot = pending.0.lock().await;
        let update = slot.as_ref().ok_or_else(|| failed("nothing to install"))?;
        let mut downloaded = 0u64;
        let mut last = None;
        update
            .download_and_install(
                |chunk, total| {
                    downloaded += chunk as u64;
                    let percent = total
                        .filter(|t| *t > 0)
                        .and_then(|t| u8::try_from((downloaded * 100 / t).min(100)).ok());
                    // One message per percent, not one per network chunk.
                    if percent != last {
                        last = percent;
                        on_progress(UpdateProgress { percent });
                    }
                },
                || {},
            )
            .await
            .map_err(failed)?;
        log::info!("update installed, restarting");
        app.restart()
    }
}

#[cfg(desktop)]
pub use imp::PendingUpdate;

/// Returns the available update, or nothing when this is the latest version.
#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> CommandResult<Option<UpdateInfo>> {
    #[cfg(desktop)]
    return Ok(imp::check(&app)
        .await?
        .map(|(version, notes)| UpdateInfo { version, notes }));
    #[cfg(mobile)]
    {
        let _ = app;
        Err(AppError::UpdaterDisabled.into())
    }
}

/// Installs the update found by the last check and restarts the app.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    on_progress: Channel<UpdateProgress>,
) -> CommandResult<()> {
    #[cfg(desktop)]
    return Ok(imp::install(&app, move |p| {
        let _ = on_progress.send(p);
    })
    .await?);
    #[cfg(mobile)]
    {
        let _ = (app, on_progress);
        Err(AppError::UpdaterDisabled.into())
    }
}
