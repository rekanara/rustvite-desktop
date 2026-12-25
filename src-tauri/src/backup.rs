//! Database backup to a file and restore from one.

use std::path::{Path, PathBuf};

use sqlx::SqlitePool;
use sqlx::migrate::MigrateError;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

use crate::db::{Database, MIGRATOR, remove_if_exists};
use crate::error::{AppError, AppResult};

/// Writes a consistent snapshot to `target`, replacing it only once complete.
pub async fn backup(db: &Database, target: &Path) -> AppResult<()> {
    db.ensure_not_live(target)?;
    let mut partial = target.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    let Some(partial_str) = partial.to_str() else {
        return Err(AppError::Unexpected("the path is not valid UTF-8".into()));
    };

    remove_if_exists(&partial)?;
    let pool = db.pool().await?;
    let written = sqlx::query("VACUUM INTO ?")
        .bind(partial_str)
        .execute(&*pool)
        .await;
    drop(pool);
    let result = match written {
        Ok(_) => std::fs::rename(&partial, target).map_err(AppError::from),
        // SQLite reports a full disk or a read-only folder as its own error.
        Err(e) => Err(AppError::Io(std::io::Error::other(e))),
    };
    if result.is_err() {
        let _ = remove_if_exists(&partial);
    }
    result
}

/// Replaces all data with `source`. Returns where the previous database went.
pub async fn restore(db: &Database, source: &Path) -> AppResult<Option<PathBuf>> {
    db.ensure_not_live(source)?;
    // Everything risky happens on a copy; the live file is untouched until the
    // copy has passed every check.
    let staged = db.dir().join("restore-staging.db");
    remove_if_exists(&staged)?;
    let result = async {
        let (from, to) = (source.to_owned(), staged.clone());
        tauri::async_runtime::spawn_blocking(move || std::fs::copy(from, to))
            .await
            .map_err(AppError::unexpected)??;
        validate(&staged).await?;
        db.replace_with(&staged).await
    }
    .await;
    let _ = remove_if_exists(&staged);
    result
}

fn invalid(e: impl std::fmt::Display) -> AppError {
    AppError::BackupInvalid(e.to_string())
}

/// One connection, so in-memory databases and pragmas behave predictably.
async fn single(options: SqliteConnectOptions) -> sqlx::Result<SqlitePool> {
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
}

/// Accepts only an intact database of this app, upgrading older ones.
async fn validate(path: &Path) -> AppResult<()> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        // One self-contained file, so it can be renamed into place.
        .journal_mode(SqliteJournalMode::Delete);
    let staged = single(options).await.map_err(invalid)?;
    let checked = check(&staged).await;
    staged.close().await;
    checked
}

async fn check(staged: &SqlitePool) -> AppResult<()> {
    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check(1)")
        .fetch_one(staged)
        .await
        .map_err(invalid)?;
    if integrity != "ok" {
        return Err(invalid(integrity));
    }
    // Without this an empty SQLite file would migrate into a valid empty database.
    sqlx::query_scalar::<_, i64>("SELECT version FROM _sqlx_migrations LIMIT 1")
        .fetch_one(staged)
        .await
        .map_err(invalid)?;
    match MIGRATOR.run(staged).await {
        Ok(()) => {}
        Err(MigrateError::VersionMissing(_)) => return Err(AppError::BackupTooNew),
        Err(e) => return Err(invalid(e)),
    }
    // Same tables, indexes and constraints as a fresh database: rejects files
    // from other apps and smuggled triggers or views.
    let fresh = single(SqliteConnectOptions::new().in_memory(true)).await?;
    MIGRATOR.run(&fresh).await?;
    if schema(staged).await.map_err(invalid)? != schema(&fresh).await? {
        return Err(invalid("the schema does not match this app"));
    }
    let broken_links = sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(staged)
        .await
        .map_err(invalid)?;
    if !broken_links.is_empty() {
        return Err(invalid("broken references between tables"));
    }
    Ok(())
}

async fn schema(db: &SqlitePool) -> sqlx::Result<Vec<(String, String, String)>> {
    sqlx::query_as(
        "SELECT type, name, COALESCE(sql, '') FROM sqlite_schema
         WHERE tbl_name <> '_sqlx_migrations' ORDER BY type, name",
    )
    .fetch_all(db)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::new_id;

    async fn add(db: &Database, title: &str) {
        sqlx::query("INSERT INTO notes VALUES (?, ?, '', 'work', 0, 'a', 'a', NULL)")
            .bind(new_id())
            .bind(title)
            .execute(&*db.pool().await.unwrap())
            .await
            .unwrap();
    }

    async fn titles(db: &Database) -> Vec<String> {
        sqlx::query_scalar("SELECT title FROM notes ORDER BY title")
            .fetch_all(&*db.pool().await.unwrap())
            .await
            .unwrap()
    }

    async fn setup() -> (tempfile::TempDir, Database) {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(&dir.path().join("data")).await;
        add(&db, "one").await;
        (dir, db)
    }

    #[tokio::test]
    async fn restore_brings_back_the_backup_and_keeps_a_safety_copy() {
        let (dir, db) = setup().await;
        let file = dir.path().join("backup.db");
        backup(&db, &file).await.unwrap();
        // Overwriting an existing backup is allowed.
        backup(&db, &file).await.unwrap();
        add(&db, "two").await;

        let safety = restore(&db, &file).await.unwrap().unwrap();
        assert_eq!(titles(&db).await, ["one"]);

        // The safety copy is itself a backup that can be restored.
        restore(&db, &safety).await.unwrap();
        assert_eq!(titles(&db).await, ["one", "two"]);
        assert!(!db.dir().join("restore-staging.db").exists());
    }

    #[tokio::test]
    async fn bad_files_are_rejected_and_the_data_is_untouched() {
        let (dir, db) = setup().await;
        let write = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };
        let text = write("text.db", b"hello, definitely not a database");
        let empty = write("empty.db", b"");

        let good = dir.path().join("good.db");
        backup(&db, &good).await.unwrap();
        let bytes = std::fs::read(&good).unwrap();
        let truncated = write("truncated.db", &bytes[..bytes.len() / 2]);

        for file in [&text, &empty, &truncated] {
            let result = restore(&db, file).await;
            assert!(
                matches!(result, Err(AppError::BackupInvalid(_))),
                "{file:?}: {result:?}"
            );
        }
        assert_eq!(titles(&db).await, ["one"]);
    }

    #[tokio::test]
    async fn tampered_and_newer_backups_are_rejected() {
        let (dir, db) = setup().await;
        let run = async |name: &str, sql: &'static str| {
            let file = dir.path().join(name);
            backup(&db, &file).await.unwrap();
            let pool = single(SqliteConnectOptions::new().filename(&file))
                .await
                .unwrap();
            sqlx::raw_sql(sql).execute(&pool).await.unwrap();
            pool.close().await;
            restore(&db, &file).await
        };
        assert!(matches!(
            run(
                "trigger.db",
                "CREATE TRIGGER t AFTER INSERT ON notes BEGIN DELETE FROM notes; END"
            )
            .await,
            Err(AppError::BackupInvalid(_))
        ));
        assert!(matches!(
            run(
                "newer.db",
                "INSERT INTO _sqlx_migrations VALUES (9999, 'future', '', 1, x'00', 0)"
            )
            .await,
            Err(AppError::BackupTooNew)
        ));
        assert_eq!(titles(&db).await, ["one"]);
    }

    #[tokio::test]
    async fn a_corrupt_live_database_can_be_recovered() {
        let (dir, db) = setup().await;
        let file = dir.path().join("backup.db");
        backup(&db, &file).await.unwrap();
        db.close().await;
        std::fs::write(db.path(), "corrupted beyond repair, sadly").unwrap();

        let db = Database::open(db.dir()).await;
        assert!(db.status().await.is_some());
        let safety = restore(&db, &file).await.unwrap().unwrap();
        assert_eq!(db.status().await, None);
        assert_eq!(titles(&db).await, ["one"]);
        assert!(safety.exists());
    }

    #[tokio::test]
    async fn the_live_database_is_never_overwritten() {
        let (_dir, db) = setup().await;
        assert!(matches!(
            backup(&db, &db.path()).await,
            Err(AppError::LiveDatabaseFile)
        ));
        assert!(matches!(
            restore(&db, &db.path()).await,
            Err(AppError::LiveDatabaseFile)
        ));
    }
}
