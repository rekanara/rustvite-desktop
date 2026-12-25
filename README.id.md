# rustvite-desktop

[English](README.md) | Bahasa Indonesia

Template aplikasi desktop yang berjalan sepenuhnya di komputer pengguna: tanpa server, tanpa login. Dibuat dengan Tauri 2 (Rust), SQLite, dan Vite + React + TypeScript. Tampilannya sekeluarga dengan `govite-fullstack`.

| Terang                                                          | Gelap                                                         |
| --------------------------------------------------------------- | ------------------------------------------------------------- |
| ![Dasbor, tema terang](docs/screenshots/dashboard-light.png)    | ![Dasbor, tema gelap](docs/screenshots/dashboard-dark.png)    |
| ![Catatan, tema terang](docs/screenshots/notes-light.png)       | ![Catatan, tema gelap](docs/screenshots/notes-dark.png)       |
| ![Pengaturan, tema terang](docs/screenshots/settings-light.png) | ![Pengaturan, tema gelap](docs/screenshots/settings-dark.png) |

Isinya:

- Dasbor, menu samping, palet perintah (Cmd/Ctrl+K), tema terang/gelap/sistem, bahasa Indonesia dan Inggris.
- Satu contoh CRUD lengkap (Catatan): cari, saring, urut, halaman, validasi di dua sisi, hapus dan pulihkan.
- Cadangan dan pemulihan database, ekspor CSV dan XLSX.
- Pembaruan otomatis bertanda tangan, log ke berkas, Sentry opsional.
- Satu instans, posisi jendela diingat, ikon tray, menu native, skema deep link `rustvite://`.

## Mulai

Perlu Node 22.18+ (atau 24), pnpm, Rust (versinya dipasang otomatis dari `src-tauri/rust-toolchain.toml`), dan [prasyarat Tauri](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # jalankan
pnpm tauri build    # buat installer di src-tauri/target/release/bundle
```

Pemeriksaan:

```sh
pnpm build && pnpm lint && pnpm typecheck && pnpm test && pnpm audit
cd src-tauri
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cargo deny check && cargo audit
```

## Memulai produk baru

Ganti nilai berikut. Identifier menentukan lokasi data, jadi jangan diubah setelah rilis pertama.

| Yang diganti                                                                    | Tempat                                                                           |
| ------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `productName`, `identifier`, `title`, `copyright`, skema deep link, `endpoints` | `src-tauri/tauri.conf.json`                                                      |
| Nama paket dan versi (keduanya harus sama)                                      | `package.json`, `src-tauri/Cargo.toml`                                           |
| Nama di menu samping dan `<title>`                                              | `src/features/shell/app-sidebar.tsx`, `index.html`                               |
| `native.menu.about`, `native.backup.fileName`                                   | `src/locales/*.json`                                                             |
| Ikon                                                                            | ubah `src-tauri/icons/icon.svg`, lalu `pnpm tauri icon src-tauri/icons/icon.svg` |
| Warna                                                                           | `src/styles/theme.css`                                                           |

## Susunan

```
src/                    frontend
  routes/               rute (tipis)
  features/<nama>/      halaman dan hook per fitur
  components/ui/        komponen shadcn
  lib/bindings.ts       klien IPC bertipe, dibuat dari Rust
  locales/              id.json, en.json
src-tauri/
  src/lib.rs            titik masuk, daftar command, setup
  src/notes/            contoh fitur: commands -> service -> repo
  src/db.rs, backup.rs  database, cadangan, pemulihan
  migrations/           skema SQL
  capabilities/         izin jendela
e2e/                    uji aplikasi asli lewat WebDriver
```

## Menambah fitur baru

Contoh: `tasks`, dengan menyalin `notes`.

1. Buat `src-tauri/migrations/0002_tasks.sql`. Pertahankan `id`, `created_at`, `updated_at`, `deleted_at`.
2. Salin `src-tauri/src/notes/` ke `src-tauri/src/tasks/`, sesuaikan `model`, `repo`, `service`, `commands`.
3. Daftarkan command di `ipc()` (`lib.rs`), `COMMANDS` (`build.rs`), dan `capabilities/default.json`. Ada tes yang gagal bila salah satu terlewat.
4. Jalankan `pnpm db:prepare`, lalu `pnpm gen:bindings`. Perintah pertama perlu `cargo install sqlx-cli --version 0.9.1 --no-default-features --features sqlite`.
5. Salin `src/features/notes/` ke `src/features/tasks/`, buat `src/routes/tasks.tsx`, dan tambahkan menu di `src/features/shell/nav.tsx`.
6. Tambahkan teks di `src/locales/id.json` dan `en.json`.

Skema sudah siap untuk sinkronisasi (UUIDv7, waktu ubah, hapus lunak, lapisan repo), tetapi mesin sinkronisasinya memang belum ada.

## Data pengguna

|      | macOS                                                        | Windows                                            |
| ---- | ------------------------------------------------------------ | -------------------------------------------------- |
| Data | `~/Library/Application Support/id.rekanara.rustvite-desktop` | `%APPDATA%\id.rekanara.rustvite-desktop`           |
| Log  | `~/Library/Logs/id.rekanara.rustvite-desktop`                | `%LOCALAPPDATA%\id.rekanara.rustvite-desktop\logs` |

`app.db` adalah databasenya. Lokasinya juga tampil di halaman Pengaturan. Log berganti berkas tiap 5 MB dan menyimpan 5 berkas terakhir. Database tidak dienkripsi: siapa pun yang bisa membuka akun komputer itu bisa membacanya.

### Cadangan dan pemulihan

- **Cadangan** membuat satu berkas `.db` yang utuh, aman dilakukan saat aplikasi dipakai.
- **Pemulihan** mengganti semua data, termasuk tema dan bahasa. Berkas diperiksa dulu pada salinan: keutuhan, versi, skema, dan relasi. Cadangan dari versi lama dinaikkan otomatis; dari versi lebih baru ditolak.
- Sebelum diganti, database lama disalin ke `safety-copies/` di folder data. Salinan ini bisa dipulihkan seperti cadangan biasa dan tidak pernah dihapus otomatis.
- Bila database rusak, aplikasi tetap terbuka dan menawarkan pemulihan.

## Rilis

1. Samakan versi di `package.json` dan `src-tauri/Cargo.toml`, lalu commit.
2. `git tag v1.2.3 && git push origin v1.2.3`.
3. `release.yml` membuat installer macOS (universal) dan Windows, lalu mengisi rilis **draf**.
4. Uji installernya, lalu terbitkan draf itu. Pengguna baru melihat pembaruan setelah diterbitkan.

Tahap tanda tangan yang secret-nya belum ada akan dilewati dengan peringatan.

### Kunci pembaruan otomatis

Pembaruan mati sampai kunci publik diisi. Buat sekali per produk:

```sh
pnpm tauri signer generate -w ~/.tauri/nama-produk.key
```

1. Isi `plugins.updater.pubkey` di `tauri.conf.json` dengan isi berkas `.key.pub`.
2. Simpan isi berkas `.key` di secret `TAURI_SIGNING_PRIVATE_KEY` dan sandinya di `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
3. Simpan cadangan kunci privat di tempat aman. Bila hilang, aplikasi yang sudah terpasang tidak bisa diperbarui lagi.

Aplikasi membaca `latest.json` tanpa login, jadi rilis GitHub harus publik. Untuk repo privat, taruh `latest.json` dan installer di hosting publik, lalu ubah `endpoints` dan alamat unduhan di dalam `latest.json`.

### Tanda tangan macOS dan notarisasi

Perlu akun Apple Developer dan sertifikat "Developer ID Application".

| Secret                                        | Isi                                                    |
| --------------------------------------------- | ------------------------------------------------------ |
| `APPLE_CERTIFICATE`                           | berkas `.p12` dalam base64: `base64 -i sertifikat.p12` |
| `APPLE_CERTIFICATE_PASSWORD`                  | sandi `.p12`                                           |
| `APPLE_SIGNING_IDENTITY`                      | misalnya `Developer ID Application: Nama (TEAMID)`     |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | untuk notarisasi; sandinya app-specific password       |

Tanpa secret ini aplikasi hanya ditandatangani ad-hoc. macOS akan memblokirnya saat pertama dibuka; pengguna harus mengizinkannya di System Settings > Privacy & Security.

### Tanda tangan Windows

| Secret                         | Isi                        |
| ------------------------------ | -------------------------- |
| `WINDOWS_CERTIFICATE`          | berkas `.pfx` dalam base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | sandi `.pfx`               |

Sertifikat baru biasanya disimpan di HSM dan tidak bisa diekspor ke `.pfx`. Untuk itu pakai [`signCommand`](https://v2.tauri.app/distribute/sign/windows/), misalnya dengan Azure Trusted Signing. Tanpa tanda tangan, SmartScreen menampilkan peringatan.

### Sentry

Isi secret `SENTRY_DSN`. Nilainya ditanam saat build; tanpa itu Sentry mati. Nama komputer tidak ikut dikirim.

## Keamanan

- Jendela hanya boleh memanggil command yang tercantum di `capabilities/default.json`. Tidak ada izin berkas, dialog, atau shell; semuanya dilakukan Rust.
- CSP melarang semua konten dari luar, dan jendela tidak bisa berpindah ke alamat lain. `style-src` memakai `'unsafe-inline'` karena Radix dan Sonner memasang gaya saat berjalan.
- Jangan commit kunci privat. `*.key` sudah diabaikan git.

## Linux

CI sudah mengompilasi, menguji, dan menjalankan e2e aplikasi ini di Linux. Untuk merilisnya, tambahkan `ubuntu-latest` ke matrix `build` dan `publish`; hasilnya `.deb`, `.rpm`, dan AppImage. Bila desktop tidak punya tray, aplikasi keluar saat jendela ditutup.

## Mobile

Titik masuknya sudah sesuai (`run()` di `lib.rs`), dan plugin khusus desktop (`updater`, `single-instance`, `window-state`, `opener`) tidak ikut dikompilasi. Langkahnya:

1. `pnpm tauri android init` atau `pnpm tauri ios init`. Folder `src-tauri/gen` saat ini diabaikan git; hapus barisnya dari `src-tauri/.gitignore` agar proyek mobile tersimpan.
2. Tambahkan `plugins.deep-link.mobile` di `tauri.conf.json`.
3. Sesuaikan `dialogs.rs`: Android memberi alamat `content://`, bukan path, sehingga cadangan dan ekspor perlu menulis lewat `tauri-plugin-fs`.
4. Pembaruan dilakukan lewat toko aplikasi.

## Berkontribusi

Lihat [CONTRIBUTING.md](CONTRIBUTING.md). Laporkan celah keamanan lewat [SECURITY.md](SECURITY.md), bukan issue publik.

## Lisensi

[MIT](LICENSE)
