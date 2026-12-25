//! `pnpm gen:bindings`: writes the typed IPC client for the frontend.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/lib/bindings.ts");
    rustvite_desktop_lib::export_bindings(&path)
}
