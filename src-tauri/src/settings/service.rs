use serde::de::DeserializeOwned;
use sqlx::SqlitePool;

use super::{Language, Settings, repo};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::kernel;

/// A value written by another version may be unknown here; use the default.
fn parse<T: DeserializeOwned + Default>(entries: &[repo::Entry], key: &str) -> T {
    entries
        .iter()
        .find(|e| e.key == key)
        .and_then(|e| serde_json::from_str(&e.value).ok())
        .unwrap_or_default()
}

pub async fn get(db: &SqlitePool) -> AppResult<Settings> {
    let entries = repo::all(db).await?;
    Ok(Settings {
        theme: parse(&entries, "theme"),
        language: parse(&entries, "language"),
    })
}

pub async fn update(db: &SqlitePool, settings: Settings) -> AppResult<Settings> {
    let mut tx = db.begin().await?;
    for (key, value) in [
        ("theme", serde_json::to_string(&settings.theme)),
        ("language", serde_json::to_string(&settings.language)),
    ] {
        let value = value.map_err(AppError::unexpected)?;
        repo::upsert(&mut *tx, &kernel::new_id(), key, &value, &kernel::now()).await?;
    }
    tx.commit().await?;
    Ok(settings)
}

/// The settings to use when an unusable database must not get in the way.
pub async fn get_or_default(db: &Database) -> Settings {
    match db.pool().await {
        Ok(pool) => get(&pool).await.unwrap_or_default(),
        Err(_) => Settings::default(),
    }
}

/// The language for native dialogs and exports.
pub async fn language(db: &Database) -> Language {
    get_or_default(db).await.language
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Theme;

    #[tokio::test]
    async fn settings_round_trip_and_tolerate_unknown_values() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::connect(&dir.path().join("t.db")).await.unwrap();
        assert_eq!(get(&db).await.unwrap(), Settings::default());

        let dark = Settings {
            theme: Theme::Dark,
            language: Language::En,
        };
        update(&db, dark).await.unwrap();
        update(&db, dark).await.unwrap();
        assert_eq!(get(&db).await.unwrap(), dark);

        sqlx::query("UPDATE settings SET value = '\"sepia\"' WHERE key = 'theme'")
            .execute(&db)
            .await
            .unwrap();
        let settings = get(&db).await.unwrap();
        assert_eq!(settings.theme, Theme::System);
        assert_eq!(settings.language, Language::En);
    }
}
