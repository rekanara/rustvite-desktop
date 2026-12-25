/// Listing the commands makes each one need an explicit permission; without
/// this, Tauri lets every window call every command.
const COMMANDS: &[&str] = &[
    "app_info",
    "open_data_folder",
    "backup_database",
    "restore_database",
    "report_frontend_error",
    "get_settings",
    "update_settings",
    "list_notes",
    "note_stats",
    "create_note",
    "update_note",
    "delete_note",
    "restore_note",
    "export_notes",
    "check_for_update",
    "install_update",
];

fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-env-changed=SENTRY_DSN");

    let mut attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS));

    // tauri-build only embeds the Windows manifest in the app itself. Test
    // binaries need it too (Common Controls v6), or they fail to start.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/windows-app-manifest.xml");
        println!("cargo:rerun-if-changed={manifest}");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{manifest}");
        attributes = attributes
            .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
    }

    if let Err(e) = tauri_build::try_build(attributes) {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}
