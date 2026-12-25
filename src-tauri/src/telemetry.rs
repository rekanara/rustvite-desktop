//! Log files and optional crash reports.

use tauri::plugin::TauriPlugin;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

const MAX_LOG_BYTES: u128 = 5 * 1024 * 1024;
const KEPT_LOG_FILES: usize = 5;

/// Logs to the OS log folder, and to the terminal in development.
pub fn log_plugin() -> TauriPlugin<tauri::Wry> {
    let mut targets = vec![Target::new(TargetKind::LogDir { file_name: None })];
    if cfg!(debug_assertions) {
        targets.push(Target::new(TargetKind::Stdout));
    }
    tauri_plugin_log::Builder::new()
        .targets(targets)
        .level(log::LevelFilter::Info)
        // Query text can carry user data.
        .level_for("sqlx", log::LevelFilter::Warn)
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .max_file_size(MAX_LOG_BYTES)
        .rotation_strategy(RotationStrategy::KeepSome(KEPT_LOG_FILES))
        .build()
}

/// Off unless `SENTRY_DSN` was set when the app was built. Keep the guard alive.
pub fn init_sentry() -> Option<sentry::ClientInitGuard> {
    let dsn = option_env!("SENTRY_DSN").filter(|dsn| !dsn.is_empty())?;
    // A typo in the build setting must not stop the app from starting.
    let dsn = dsn.parse::<sentry::types::Dsn>().ok()?;
    Some(sentry::init(
        sentry::ClientOptions::new()
            .dsn(&dsn.to_string())
            .release(concat!(
                env!("CARGO_PKG_NAME"),
                "@",
                env!("CARGO_PKG_VERSION")
            ))
            .send_default_pii(false)
            .before_send(|mut event| {
                // The host name often contains the user's name.
                event.server_name = None;
                Some(event)
            }),
    ))
}

/// Release builds have no console, so panics must reach the log file.
pub fn log_panics() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("{info}");
        previous(info);
    }));
}
