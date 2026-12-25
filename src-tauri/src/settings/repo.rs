use sqlx::sqlite::SqliteExecutor;

pub struct Entry {
    pub key: String,
    pub value: String,
}

pub async fn all(db: impl SqliteExecutor<'_>) -> sqlx::Result<Vec<Entry>> {
    sqlx::query_as!(
        Entry,
        "SELECT key, value FROM settings WHERE deleted_at IS NULL"
    )
    .fetch_all(db)
    .await
}

/// An unchanged value keeps its `updated_at`.
pub async fn upsert(
    db: impl SqliteExecutor<'_>,
    id: &str,
    key: &str,
    value: &str,
    now: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO settings (id, key, value, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?4)
         ON CONFLICT (key) DO UPDATE
         SET value = excluded.value, updated_at = excluded.updated_at, deleted_at = NULL
         WHERE value <> excluded.value OR deleted_at IS NOT NULL",
        id,
        key,
        value,
        now
    )
    .execute(db)
    .await?;
    Ok(())
}
