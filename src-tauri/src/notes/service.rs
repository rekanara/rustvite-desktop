//! Rules for notes. Knows nothing about Tauri, so it is tested directly.

use sqlx::SqlitePool;
use time::{Duration, OffsetDateTime};

use super::model::{NOTE_LIMITS, Note, NoteCategory, NoteFilter, NoteInput, NoteStats};
use super::repo;
use crate::error::{AppError, AppResult, FieldError, FieldRule};
use crate::export::Table;
use crate::i18n::t;
use crate::kernel::{self, Page, PageRequest};
use crate::settings::Language;

fn validate(mut input: NoteInput) -> AppResult<NoteInput> {
    input.title = input.title.trim().to_owned();
    let mut errors = Vec::new();
    if input.title.is_empty() {
        errors.push(FieldError {
            field: "title",
            rule: FieldRule::Required,
        });
    }
    for (field, value, max) in [
        ("title", &input.title, NOTE_LIMITS.title),
        ("content", &input.content, NOTE_LIMITS.content),
    ] {
        if value.chars().count() > max {
            errors.push(FieldError {
                field,
                rule: FieldRule::TooLong,
            });
        }
    }
    if errors.is_empty() {
        Ok(input)
    } else {
        Err(AppError::Validation(errors))
    }
}

pub async fn list(
    db: &SqlitePool,
    filter: &NoteFilter,
    page: PageRequest,
) -> AppResult<Page<Note>> {
    // One transaction, so the total and the rows agree.
    let mut tx = db.begin().await?;
    let total = repo::count(&mut *tx, filter).await?;
    let notes = repo::list(&mut *tx, filter, Some(page)).await?;
    tx.commit().await?;
    Ok(Page::new(notes, total, page))
}

pub async fn stats(db: &SqlitePool) -> AppResult<NoteStats> {
    let week_start = kernel::timestamp(OffsetDateTime::now_utc() - Duration::days(7));
    Ok(repo::stats(db, &week_start).await?)
}

pub async fn create(db: &SqlitePool, input: NoteInput) -> AppResult<Note> {
    let input = validate(input)?;
    Ok(repo::insert(db, &kernel::new_id(), &input, &kernel::now()).await?)
}

pub async fn update(db: &SqlitePool, id: &str, input: NoteInput) -> AppResult<Note> {
    let input = validate(input)?;
    repo::update(db, id, &input, &kernel::now())
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn delete(db: &SqlitePool, id: &str) -> AppResult<()> {
    match repo::soft_delete(db, id, &kernel::now()).await? {
        true => Ok(()),
        false => Err(AppError::NotFound),
    }
}

pub async fn restore(db: &SqlitePool, id: &str) -> AppResult<()> {
    match repo::restore(db, id, &kernel::now()).await? {
        true => Ok(()),
        false => Err(AppError::NotFound),
    }
}

/// Every note that matches the filter, with headers in the user's language.
pub async fn export_table(
    db: &SqlitePool,
    filter: &NoteFilter,
    language: Language,
) -> AppResult<Table> {
    let notes = repo::list(db, filter, None).await?;
    let label = |key| t(language, key);
    Ok(Table {
        headers: [
            "native.export.title",
            "native.export.content",
            "native.export.category",
            "native.export.pinned",
            "native.export.createdAt",
            "native.export.updatedAt",
        ]
        .map(|key| label(key).to_owned())
        .into(),
        rows: notes
            .into_iter()
            .map(|n| {
                let category = match n.category {
                    NoteCategory::Personal => "native.export.categoryPersonal",
                    NoteCategory::Work => "native.export.categoryWork",
                    NoteCategory::Idea => "native.export.categoryIdea",
                };
                let pinned = if n.is_pinned {
                    "native.export.yes"
                } else {
                    "native.export.no"
                };
                vec![
                    n.title,
                    n.content,
                    label(category).to_owned(),
                    label(pinned).to_owned(),
                    n.created_at,
                    n.updated_at,
                ]
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::SortOrder;
    use crate::notes::NoteSort;

    async fn db() -> (tempfile::TempDir, SqlitePool) {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::connect(&dir.path().join("t.db")).await.unwrap();
        (dir, pool)
    }

    fn input(title: &str, content: &str, category: NoteCategory) -> NoteInput {
        NoteInput {
            title: title.into(),
            content: content.into(),
            category,
            is_pinned: false,
        }
    }

    const ALL: PageRequest = PageRequest {
        page: 1,
        limit: 100,
    };

    async fn titles(db: &SqlitePool, filter: &NoteFilter, page: PageRequest) -> Vec<String> {
        let page = list(db, filter, page).await.unwrap();
        page.data.into_iter().map(|n| n.title).collect()
    }

    #[tokio::test]
    async fn create_trims_and_validates() {
        let (_dir, db) = db().await;
        let note = create(&db, input("  Halo ", "isi", NoteCategory::Work))
            .await
            .unwrap();
        assert_eq!(note.title, "Halo");
        assert_eq!(note.created_at, note.updated_at);
        assert_eq!(
            uuid::Uuid::parse_str(&note.id).unwrap().get_version_num(),
            7
        );

        // Limits count characters, not bytes.
        let long = "é".repeat(NOTE_LIMITS.title);
        assert!(
            create(&db, input(&long, "", NoteCategory::Work))
                .await
                .is_ok()
        );

        let bad = input(
            "   ",
            &"x".repeat(NOTE_LIMITS.content + 1),
            NoteCategory::Work,
        );
        let Err(AppError::Validation(errors)) = create(&db, bad).await else {
            panic!("expected a validation error");
        };
        assert_eq!(
            errors,
            [
                FieldError {
                    field: "title",
                    rule: FieldRule::Required
                },
                FieldError {
                    field: "content",
                    rule: FieldRule::TooLong
                },
            ]
        );
    }

    #[tokio::test]
    async fn list_searches_filters_sorts_and_pages() {
        let (_dir, db) = db().await;
        for (title, content, category) in [
            ("banana", "100% ripe", NoteCategory::Personal),
            ("Apple", "snake_case", NoteCategory::Work),
            ("cherry", "back\\slash", NoteCategory::Work),
        ] {
            create(&db, input(title, content, category)).await.unwrap();
        }
        let by_title = NoteFilter {
            sort: NoteSort::Title,
            order: SortOrder::Asc,
            ..Default::default()
        };
        assert_eq!(
            titles(&db, &by_title, ALL).await,
            ["Apple", "banana", "cherry"]
        );

        // Wildcards are literal characters.
        for (search, expected) in [
            ("%", vec!["banana"]),
            ("_", vec!["Apple"]),
            ("\\", vec!["cherry"]),
            ("APP", vec!["Apple"]),
            ("' OR 1=1 --", vec![]),
        ] {
            let filter = NoteFilter {
                search: search.into(),
                ..by_title.clone()
            };
            assert_eq!(titles(&db, &filter, ALL).await, expected, "{search}");
        }

        let work = NoteFilter {
            category: Some(NoteCategory::Work),
            ..by_title.clone()
        };
        assert_eq!(titles(&db, &work, ALL).await, ["Apple", "cherry"]);

        let second = PageRequest { page: 2, limit: 2 };
        let page = list(&db, &by_title, second).await.unwrap();
        assert_eq!(page.data.len(), 1);
        assert_eq!((page.meta.total, page.meta.total_pages), (3, 2));
    }

    #[tokio::test]
    async fn delete_hides_and_restore_brings_back() {
        let (_dir, db) = db().await;
        let note = create(&db, input("a", "", NoteCategory::Idea))
            .await
            .unwrap();
        let deleted = NoteFilter {
            deleted: true,
            ..Default::default()
        };

        delete(&db, &note.id).await.unwrap();
        assert!(titles(&db, &NoteFilter::default(), ALL).await.is_empty());
        assert_eq!(titles(&db, &deleted, ALL).await, ["a"]);
        let s = stats(&db).await.unwrap();
        assert_eq!((s.total, s.deleted), (0, 1));

        // Deleted notes are read-only until restored.
        let edit = input("b", "", NoteCategory::Idea);
        assert!(matches!(
            update(&db, &note.id, edit.clone()).await,
            Err(AppError::NotFound)
        ));
        assert!(matches!(
            delete(&db, &note.id).await,
            Err(AppError::NotFound)
        ));

        restore(&db, &note.id).await.unwrap();
        assert!(matches!(
            restore(&db, &note.id).await,
            Err(AppError::NotFound)
        ));
        assert_eq!(update(&db, &note.id, edit).await.unwrap().title, "b");
        assert_eq!(stats(&db).await.unwrap().created_this_week, 1);
    }

    #[tokio::test]
    async fn export_uses_the_filter_and_the_language() {
        let (_dir, db) = db().await;
        create(&db, input("a", "", NoteCategory::Idea))
            .await
            .unwrap();
        create(&db, input("b", "", NoteCategory::Work))
            .await
            .unwrap();
        let filter = NoteFilter {
            category: Some(NoteCategory::Idea),
            ..Default::default()
        };
        let table = export_table(&db, &filter, Language::Id).await.unwrap();
        assert_eq!(table.headers[0], "Judul");
        assert_eq!(table.rows.len(), 1);
        assert_eq!(table.rows[0][2], "Ide");
        assert_eq!(table.rows[0].len(), table.headers.len());
    }
}
