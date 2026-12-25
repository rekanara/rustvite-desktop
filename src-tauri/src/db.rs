//! Owns the SQLite file: opening, migrating and swapping it during a restore.

use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use tokio::sync::{RwLock, RwLockReadGuard};

use crate::error::{AppError, AppResult, ErrorCode};
use crate::kernel;

/// Embedded in the binary and applied at startup.
pub static MIGRATOR: Migrator = sqlx::migrate!();

const DB_FILE: &str = "app.db";
const SAFETY_DIR: &str = "safety-copies";

pub struct Database {
    dir: PathBuf,
    /// Commands hold the read lock while they run, so a restore (write lock)
    /// waits for them and nothing sees a half-swapped file.
    pool: RwLock<Result<SqlitePool, ErrorCode>>,
}

impl Database {
    /// Never fails: a database that cannot be opened is reported by `status`,
    /// so the app still starts and can offer a restore.
    pub async fn open(dir: &Path) -> Self {
        let pool = connect(&dir.join(DB_FILE)).await;
        Self {
            dir: dir.to_owned(),
            pool: RwLock::new(pool.map_err(|e| {
                log::error!("cannot open the database: {e}");
                startup_code(&e)
            })),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(DB_FILE)
    }

    /// Why the database is unusable, if it is.
    pub async fn status(&self) -> Option<ErrorCode> {
        self.pool.read().await.as_ref().err().copied()
    }

    /// The pool, for the duration of one command. Take it once per command:
    /// asking again while holding it can deadlock with a waiting restore.
    pub async fn pool(&self) -> AppResult<RwLockReadGuard<'_, SqlitePool>> {
        RwLockReadGuard::try_map(self.pool.read().await, |p| p.as_ref().ok()).map_err(
            |p| match *p {
                Err(ErrorCode::DatabaseTooNew) => AppError::DatabaseTooNew,
                _ => AppError::DatabaseUnavailable,
            },
        )
    }

    pub async fn close(&self) {
        if let Ok(pool) = &*self.pool.read().await {
            pool.close().await;
        }
    }

    /// Rejects the live database (and its side files) as an export target or
    /// restore source: writing over it would destroy the user's data.
    pub fn ensure_not_live(&self, path: &Path) -> AppResult<()> {
        // Follow a link that points at the live file.
        let resolved = path.canonicalize();
        let path = resolved.as_deref().unwrap_or(path);
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(AppError::LiveDatabaseFile);
        };
        let same_dir = match (parent.canonicalize(), self.dir.canonicalize()) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        // Case-insensitive because the default macOS and Windows file systems are.
        if same_dir && name.to_string_lossy().to_lowercase().starts_with(DB_FILE) {
            return Err(AppError::LiveDatabaseFile);
        }
        Ok(())
    }

    /// Replaces the live file with `staged` (same folder, already validated)
    /// and returns where the previous database was kept.
    ///
    /// The old file is copied byte for byte, not dumped, so this also works when
    /// it is corrupt. The swap itself is one atomic rename: a crash at any point
    /// leaves either the old or the new database in place, never none.
    pub async fn replace_with(&self, staged: &Path) -> AppResult<Option<PathBuf>> {
        let mut slot = self.pool.write().await;
        if let Ok(pool) = &*slot {
            pool.close().await;
        }

        let live = self.path();
        let safety = self.safety_path();
        let mut has_safety = false;
        let result = async {
            if live.exists() {
                let (from, to) = (live.clone(), safety.clone());
                tauri::async_runtime::spawn_blocking(move || copy_database(&from, &to))
                    .await
                    .map_err(AppError::unexpected)??;
                has_safety = true;
            }
            remove_side_files(&live)?;
            std::fs::rename(staged, &live)?;
            connect(&live).await
        }
        .await;

        match result {
            Ok(pool) => {
                *slot = Ok(pool);
                Ok(has_safety.then_some(safety))
            }
            Err(e) => {
                log::error!("restore failed, putting the previous database back: {e}");
                if has_safety && let Err(e) = put_back(&safety, &live) {
                    log::error!("cannot put it back, it is still at {safety:?}: {e}");
                }
                // Always replaced: the old pool is closed.
                *slot = connect(&live).await.map_err(|e| startup_code(&e));
                Err(e)
            }
        }
    }

    fn safety_path(&self) -> PathBuf {
        // The id suffix keeps two restores in the same second apart.
        let id = kernel::new_id();
        let suffix = id.rsplit('-').next().unwrap_or_default();
        self.dir.join(SAFETY_DIR).join(format!(
            "before-restore-{}-{suffix}.db",
            kernel::file_stamp()
        ))
    }
}

const fn startup_code(e: &AppError) -> ErrorCode {
    match e {
        AppError::DatabaseTooNew => ErrorCode::DatabaseTooNew,
        _ => ErrorCode::DatabaseUnavailable,
    }
}

/// Opens (creating if needed) and migrates a database file.
pub async fn connect(path: &Path) -> AppResult<SqlitePool> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await?;
    match MIGRATOR.run(&pool).await {
        Ok(()) => Ok(pool),
        Err(e) => {
            pool.close().await;
            Err(match e {
                MigrateError::VersionMissing(_) => AppError::DatabaseTooNew,
                e => e.into(),
            })
        }
    }
}

/// SQLite may keep committed data in `-wal`, so the two files always go together.
fn side_file(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn copy_database(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir)?;
    }
    for suffix in ["", "-wal"] {
        let source = side_file(from, suffix);
        if suffix.is_empty() || source.exists() {
            let target = side_file(to, suffix);
            std::fs::copy(source, &target)?;
            // On disk before the original is replaced.
            std::fs::OpenOptions::new()
                .write(true)
                .open(target)?
                .sync_all()?;
        }
    }
    Ok(())
}

fn put_back(safety: &Path, live: &Path) -> std::io::Result<()> {
    remove_side_files(live)?;
    std::fs::rename(safety, live)?;
    let wal = side_file(safety, "-wal");
    if wal.exists() {
        std::fs::rename(wal, side_file(live, "-wal"))?;
    }
    Ok(())
}

fn remove_side_files(path: &Path) -> std::io::Result<()> {
    remove_if_exists(&side_file(path, "-wal"))?;
    remove_if_exists(&side_file(path, "-shm"))
}

pub fn remove_if_exists(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn every_table_is_ready_for_sync() {
        let dir = tempfile::tempdir().unwrap();
        let pool = connect(&dir.path().join("t.db")).await.unwrap();
        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM sqlite_schema WHERE type = 'table'
             AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '_sqlx_%'",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        assert!(!tables.is_empty());
        for table in tables {
            let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
                .bind(&table)
                .fetch_all(&pool)
                .await
                .unwrap();
            for required in ["id", "created_at", "updated_at", "deleted_at"] {
                assert!(
                    columns.iter().any(|c| c == required),
                    "{table} has no {required}"
                );
            }
        }
    }

    #[tokio::test]
    async fn an_unreadable_database_does_not_stop_startup() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(DB_FILE), "not a database, just text").unwrap();
        let db = Database::open(dir.path()).await;
        assert_eq!(db.status().await, Some(ErrorCode::DatabaseUnavailable));
        assert!(matches!(
            db.pool().await,
            Err(AppError::DatabaseUnavailable)
        ));
    }

    #[tokio::test]
    async fn a_database_from_a_newer_version_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let pool = connect(&dir.path().join(DB_FILE)).await.unwrap();
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (9999, 'future', 1, x'00', 0)",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;
        let db = Database::open(dir.path()).await;
        assert_eq!(db.status().await, Some(ErrorCode::DatabaseTooNew));
    }

    #[tokio::test]
    async fn a_failed_swap_puts_the_old_database_back() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path()).await;
        sqlx::query("INSERT INTO notes VALUES (?, 'keep', '', 'work', 0, 'a', 'a', NULL)")
            .bind(kernel::new_id())
            .execute(&*db.pool().await.unwrap())
            .await
            .unwrap();
        let bad = dir.path().join("staged.db");
        std::fs::write(&bad, "garbage that sqlite cannot open").unwrap();

        assert!(db.replace_with(&bad).await.is_err());
        let title: String = sqlx::query_scalar("SELECT title FROM notes")
            .fetch_one(&*db.pool().await.unwrap())
            .await
            .unwrap();
        assert_eq!(title, "keep");
    }

    #[tokio::test]
    async fn the_live_file_is_never_a_target() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path()).await;
        for name in ["app.db", "APP.db", "app.db-wal"] {
            assert!(
                db.ensure_not_live(&dir.path().join(name)).is_err(),
                "{name}"
            );
        }
        assert!(db.ensure_not_live(&dir.path().join("backup.db")).is_ok());
        assert!(db.ensure_not_live(Path::new("/elsewhere/app.db")).is_ok());
    }
}
