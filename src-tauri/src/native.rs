//! The native shell around the webview: window, menu bar and tray. Everything
//! desktop-only sits behind `cfg(desktop)`, so mobile targets still compile.

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, Url, WebviewWindowBuilder};
use tauri_specta::Event;

use crate::MAIN_WINDOW;
use crate::error::{AppError, AppResult};
use crate::settings::{Settings, Theme};

/// Asks the frontend to open a page (sent by the native menu).
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct Navigate {
    pub to: String,
}

/// Only the bundled app (or the dev server) may load in the window.
fn is_app_url(url: &Url, dev_url: Option<&Url>) -> bool {
    match url.scheme() {
        "tauri" => true,
        "http" | "https" => {
            url.host_str() == Some("tauri.localhost")
                || (tauri::is_dev() && dev_url.is_some_and(|dev| dev.origin() == url.origin()))
        }
        _ => false,
    }
}

/// Built here instead of from the config, so the saved theme is applied and the
/// managed state exists before the page can ask for anything.
pub fn open_main_window(app: &AppHandle) -> tauri::Result<()> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == MAIN_WINDOW)
        .ok_or(tauri::Error::WindowNotFound)?;
    let dev_url = app.config().build.dev_url.clone();
    WebviewWindowBuilder::from_config(app, config)?
        .on_navigation(move |url| is_app_url(url, dev_url.as_ref()))
        // The window starts hidden and appears once painted, without a flash.
        .on_page_load(|window, page| {
            if page.event() == PageLoadEvent::Finished {
                show(window.app_handle());
            }
        })
        .build()?;
    Ok(())
}

pub fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    #[cfg(desktop)]
    let _ = window.unminimize();
    #[cfg(desktop)]
    let _ = window.show();
    let _ = window.set_focus();
}

/// Applies the preferences that native surfaces depend on.
pub fn apply_settings(app: &AppHandle, settings: Settings) {
    #[cfg(desktop)]
    {
        app.set_theme(match settings.theme {
            Theme::Light => Some(tauri::Theme::Light),
            Theme::Dark => Some(tauri::Theme::Dark),
            Theme::System => None,
        });
        if let Err(e) = desktop::set_language(app, settings.language) {
            log::warn!("cannot update the native menus: {e}");
        }
    }
    #[cfg(mobile)]
    let _ = (app, settings, Theme::System);
}

#[cfg(desktop)]
pub fn open_folder(path: &std::path::Path) -> AppResult<()> {
    tauri_plugin_opener::open_path(path, None::<&str>).map_err(AppError::unexpected)
}

#[cfg(mobile)]
pub fn open_folder(_: &std::path::Path) -> AppResult<()> {
    Err(AppError::unexpected("folders cannot be opened on mobile"))
}

#[cfg(desktop)]
pub mod desktop {
    use tauri::menu::{Menu, MenuBuilder, MenuItem, MenuItemBuilder, SubmenuBuilder};
    use tauri::tray::TrayIconBuilder;
    use tauri::{AppHandle, Manager, Window, WindowEvent, Wry};
    use tauri_specta::Event;

    use super::{Navigate, open_folder, show};
    use crate::db::Database;
    use crate::i18n::t;
    use crate::settings::Language;

    const TRAY: &str = "main";
    const SHOW: &str = "show";
    const SETTINGS: &str = "settings";
    const DATA_FOLDER: &str = "data-folder";
    const QUIT: &str = "quit";

    fn settings_item(app: &AppHandle, language: Language) -> tauri::Result<MenuItem<Wry>> {
        MenuItemBuilder::with_id(SETTINGS, t(language, "native.menu.settings"))
            .accelerator("CmdOrCtrl+,")
            .build(app)
    }

    fn quit_item(app: &AppHandle, language: Language) -> tauri::Result<MenuItem<Wry>> {
        MenuItemBuilder::with_id(QUIT, t(language, "native.menu.quit"))
            .accelerator("CmdOrCtrl+Q")
            .build(app)
    }

    fn app_menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
        let label = |key| t(language, key);
        // macOS puts these under the app's name, other systems under File.
        #[cfg(target_os = "macos")]
        let first = SubmenuBuilder::new(app, &app.package_info().name)
            .about_with_text(label("native.menu.about"), None)
            .separator()
            .item(&settings_item(app, language)?)
            .separator()
            .hide_with_text(label("native.menu.hide"))
            .hide_others_with_text(label("native.menu.hideOthers"))
            .show_all_with_text(label("native.menu.showAll"))
            .separator()
            .item(&quit_item(app, language)?)
            .build()?;
        #[cfg(not(target_os = "macos"))]
        let first = SubmenuBuilder::new(app, label("native.menu.file"))
            .item(&settings_item(app, language)?)
            .separator()
            .item(&quit_item(app, language)?)
            .build()?;
        // macOS routes the clipboard shortcuts through this menu.
        let edit = SubmenuBuilder::new(app, label("native.menu.edit"))
            .undo_with_text(label("native.menu.undo"))
            .redo_with_text(label("native.menu.redo"))
            .separator()
            .cut_with_text(label("native.menu.cut"))
            .copy_with_text(label("native.menu.copy"))
            .paste_with_text(label("native.menu.paste"))
            .select_all_with_text(label("native.menu.selectAll"))
            .build()?;
        let window = SubmenuBuilder::new(app, label("native.menu.window"))
            .minimize_with_text(label("native.menu.minimize"))
            .maximize_with_text(label("native.menu.zoom"))
            .separator()
            .close_window_with_text(label("native.menu.close"))
            .build()?;
        let help = SubmenuBuilder::new(app, label("native.menu.help"))
            .text(DATA_FOLDER, label("native.menu.dataFolder"))
            .build()?;
        MenuBuilder::new(app)
            .items(&[&first, &edit, &window, &help])
            .build()
    }

    fn tray_menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
        MenuBuilder::new(app)
            .text(SHOW, t(language, "native.tray.show"))
            .separator()
            .text(QUIT, t(language, "native.tray.quit"))
            .build()
    }

    pub fn set_language(app: &AppHandle, language: Language) -> tauri::Result<()> {
        app.set_menu(app_menu(app, language)?)?;
        if let Some(tray) = app.tray_by_id(TRAY) {
            tray.set_menu(Some(tray_menu(app, language)?))?;
        }
        Ok(())
    }

    pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
        TrayIconBuilder::with_id(TRAY)
            // macOS recolours a template icon to fit the menu bar.
            .icon_templated(tauri::include_image!("icons/tray.png"))
            .tooltip(&app.package_info().name)
            .build(app)?;
        Ok(())
    }

    /// Handles both the menu bar and the tray menu.
    pub fn on_menu(app: &AppHandle, id: &str) {
        match id {
            SHOW => show(app),
            QUIT => app.exit(0),
            SETTINGS => {
                show(app);
                let to = "/settings".into();
                if let Err(e) = (Navigate { to }).emit(app) {
                    log::warn!("cannot open settings: {e}");
                }
            }
            DATA_FOLDER => {
                let dir = app.state::<Database>().dir().to_owned();
                tauri::async_runtime::spawn_blocking(move || {
                    if let Err(e) = open_folder(&dir) {
                        log::warn!("cannot open the data folder: {e}");
                    }
                });
            }
            _ => {}
        }
    }

    /// Closing the window keeps the app in the tray. Without a tray there would
    /// be no way back, so then it quits.
    pub fn on_window_event(window: &Window, event: &WindowEvent) {
        if let WindowEvent::CloseRequested { api, .. } = event
            && window.app_handle().tray_by_id(TRAY).is_some()
        {
            api.prevent_close();
            // Hiding a full-screen window on macOS leaves an empty black space.
            #[cfg(target_os = "macos")]
            if window.is_fullscreen().unwrap_or(false) {
                let _ = window.set_fullscreen(false);
                return;
            }
            let _ = window.hide();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_never_leaves_the_app() {
        let allowed = |url: &str| is_app_url(&url.parse().unwrap(), None);
        assert!(allowed("tauri://localhost/notes"));
        assert!(allowed("http://tauri.localhost/"));
        for url in [
            "https://example.com",
            "https://tauri.localhost.evil.com",
            "file:///etc/passwd",
            "data:text/html,x",
        ] {
            assert!(!allowed(url), "{url}");
        }
    }
}
