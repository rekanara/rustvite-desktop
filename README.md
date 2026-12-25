# rustvite-desktop

English | [Bahasa Indonesia](README.id.md)

A template for desktop apps that run entirely on the user's computer: no server, no login. Built with Tauri 2 (Rust), SQLite, and Vite + React + TypeScript. For macOS and Windows.

| Light                                                           | Dark                                                          |
| --------------------------------------------------------------- | ------------------------------------------------------------- |
| ![Dashboard, light theme](docs/screenshots/dashboard-light.png) | ![Dashboard, dark theme](docs/screenshots/dashboard-dark.png) |
| ![Notes, light theme](docs/screenshots/notes-light.png)         | ![Notes, dark theme](docs/screenshots/notes-dark.png)         |
| ![Settings, light theme](docs/screenshots/settings-light.png)   | ![Settings, dark theme](docs/screenshots/settings-dark.png)   |

What you get:

- Dashboard, sidebar, command palette (Cmd/Ctrl+K), light/dark/system theme, Indonesian (default) and English.
- One complete CRUD example (Notes): search, filter, sort, paging, validation on both sides, delete and restore.
- Database backup and restore, CSV and XLSX export.
- Signed automatic updates, log files, optional Sentry.
- Single instance, remembered window position, tray icon, native menus, a `rustvite://` deep link scheme.

## Getting started

You need Node 22.18+ (or 24), pnpm, Rust (the version in `src-tauri/rust-toolchain.toml` is installed automatically), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # run
pnpm tauri build    # build an installer into src-tauri/target/release/bundle
```

Checks:

```sh
pnpm build && pnpm lint && pnpm typecheck && pnpm test && pnpm audit
cd src-tauri
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cargo deny check && cargo audit
```

## Starting a new product

Replace these values. The identifier decides where data is stored, so don't change it after the first release.

| What                                                                             | Where                                                                            |
| -------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `productName`, `identifier`, `title`, `copyright`, deep link scheme, `endpoints` | `src-tauri/tauri.conf.json`                                                      |
| Package name and version (the versions must match)                               | `package.json`, `src-tauri/Cargo.toml`                                           |
| Name in the sidebar and `<title>`                                                | `src/features/shell/app-sidebar.tsx`, `index.html`                               |
| `native.menu.about`, `native.backup.fileName`                                    | `src/locales/*.json`                                                             |
| Icon                                                                             | edit `src-tauri/icons/icon.svg`, then `pnpm tauri icon src-tauri/icons/icon.svg` |
| Colors                                                                           | `src/styles/theme.css`                                                           |

## Layout

```
src/                    frontend
  routes/               routes (thin)
  features/<name>/      pages and hooks per feature
  components/ui/        shadcn components
  lib/bindings.ts       typed IPC client, generated from Rust
  locales/              id.json, en.json
src-tauri/
  src/lib.rs            entry point, command list, setup
  src/notes/            example feature: commands -> service -> repo
  src/db.rs, backup.rs  database, backup, restore
  migrations/           SQL schema
  capabilities/         window permissions
e2e/                    tests the real app through WebDriver
```

## Adding a feature

Example: `tasks`, by copying `notes`.

1. Create `src-tauri/migrations/0002_tasks.sql`. Keep `id`, `created_at`, `updated_at` and `deleted_at`.
2. Copy `src-tauri/src/notes/` to `src-tauri/src/tasks/` and adapt `model`, `repo`, `service` and `commands`.
3. Register the commands in `ipc()` (`lib.rs`), `COMMANDS` (`build.rs`) and `capabilities/default.json`. A test fails if one is missing.
4. Run `pnpm db:prepare`, then `pnpm gen:bindings`. The first one needs `cargo install sqlx-cli --version 0.9.1 --no-default-features --features sqlite`.
5. Copy `src/features/notes/` to `src/features/tasks/`, create `src/routes/tasks.tsx`, and add a menu item in `src/features/shell/nav.tsx`.
6. Add the texts to `src/locales/id.json` and `en.json`.

The schema is ready for sync (UUIDv7, update times, soft delete, a repo layer), but there is deliberately no sync engine.

## User data

|      | macOS                                                        | Windows                                            |
| ---- | ------------------------------------------------------------ | -------------------------------------------------- |
| Data | `~/Library/Application Support/id.rekanara.rustvite-desktop` | `%APPDATA%\id.rekanara.rustvite-desktop`           |
| Logs | `~/Library/Logs/id.rekanara.rustvite-desktop`                | `%LOCALAPPDATA%\id.rekanara.rustvite-desktop\logs` |

`app.db` is the database. The Settings page shows its location too. Logs rotate every 5 MB and the last 5 files are kept. The database is not encrypted: anyone who can open that computer account can read it.

### Backup and restore

- **Backup** writes one complete `.db` file and is safe while the app is in use.
- **Restore** replaces all data, including theme and language. The file is first checked on a copy: integrity, version, schema and relations. Backups from older versions are upgraded automatically; those from newer versions are refused.
- Before the swap, the old database is copied to `safety-copies/` in the data folder. These copies can be restored like any backup and are never deleted automatically.
- If the database is damaged, the app still opens and offers a restore.

## Release

1. Set the same version in `package.json` and `src-tauri/Cargo.toml`, then commit.
2. `git tag v1.2.3 && git push origin v1.2.3`.
3. `release.yml` builds the macOS (universal) and Windows installers and fills a **draft** release.
4. Test the installers, then publish the draft. Users only see the update once it is published.

Signing steps whose secrets are missing are skipped with a warning.

### Update key

Updates are off until the public key is set. Create one key per product:

```sh
pnpm tauri signer generate -w ~/.tauri/product-name.key
```

1. Put the contents of the `.key.pub` file in `plugins.updater.pubkey` in `tauri.conf.json`.
2. Store the contents of the `.key` file in the `TAURI_SIGNING_PRIVATE_KEY` secret and its password in `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
3. Keep a backup of the private key somewhere safe. If it is lost, installed apps can no longer be updated.

The app reads `latest.json` without logging in, so the GitHub release must be public. For a private repo, put `latest.json` and the installers on public hosting, then change `endpoints` and the download URLs inside `latest.json`.

### macOS signing and notarization

You need an Apple Developer account and a "Developer ID Application" certificate.

| Secret                                        | Contents                                                   |
| --------------------------------------------- | ---------------------------------------------------------- |
| `APPLE_CERTIFICATE`                           | the `.p12` file in base64: `base64 -i certificate.p12`     |
| `APPLE_CERTIFICATE_PASSWORD`                  | the `.p12` password                                        |
| `APPLE_SIGNING_IDENTITY`                      | for example `Developer ID Application: Name (TEAMID)`      |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | for notarization; the password is an app-specific password |

Without these secrets the app is only signed ad hoc. macOS blocks it the first time it is opened, and the user has to allow it in System Settings > Privacy & Security.

### Windows signing

| Secret                         | Contents                  |
| ------------------------------ | ------------------------- |
| `WINDOWS_CERTIFICATE`          | the `.pfx` file in base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | the `.pfx` password       |

New certificates usually live in an HSM and can't be exported to `.pfx`. Use [`signCommand`](https://v2.tauri.app/distribute/sign/windows/) for those, for example with Azure Trusted Signing. Without a signature, SmartScreen shows a warning.

### Sentry

Set the `SENTRY_DSN` secret. It is embedded at build time; without it Sentry is off. The computer name is not sent.

## Security

- The window can only call the commands listed in `capabilities/default.json`. It has no file, dialog or shell permission; Rust does all of that.
- The CSP blocks all outside content, and the window can't navigate to another address. `style-src` uses `'unsafe-inline'` because Radix and Sonner add styles at runtime.
- Never commit a private key. Git already ignores `*.key`.

## Linux

CI compiles the app on Linux, tests it and runs the end-to-end tests there. To release for Linux, add `ubuntu-latest` to the `build` and `publish` matrices; this produces a `.deb`, an `.rpm` and an AppImage. If the desktop has no tray, the app quits when its window is closed.

## Mobile

The entry point is ready (`run()` in `lib.rs`), and the desktop-only plugins (`updater`, `single-instance`, `window-state`, `opener`) are not compiled in. The steps:

1. `pnpm tauri android init` or `pnpm tauri ios init`. Git currently ignores `src-tauri/gen`; remove that line from `src-tauri/.gitignore` so the mobile project is kept.
2. Add `plugins.deep-link.mobile` to `tauri.conf.json`.
3. Adapt `dialogs.rs`: Android returns a `content://` address instead of a path, so backup and export have to write through `tauri-plugin-fs`.
4. Updates go through the app stores.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities through [SECURITY.md](SECURITY.md), not a public issue.

## License

[MIT](LICENSE)
