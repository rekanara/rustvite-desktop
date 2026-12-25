//! All SQL for notes. Static queries use the checked macros; run
//! `pnpm db:prepare` after changing one.

use sqlx::sqlite::SqliteExecutor;
use sqlx::{QueryBuilder, Sqlite};

use super::model::{Note, NoteCategory, NoteFilter, NoteInput, NoteSort, NoteStats};
use crate::kernel::{PageRequest, SortOrder};

/// `%`, `_` and `\` in the search text match themselves.
fn like_pattern(search: &str) -> String {
    let escaped = search
        .replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_");
    format!("%{escaped}%")
}

// ponytail: LIKE scans the table and folds case for ASCII only; move to FTS5
// when notes reach the tens of thousands.
fn push_where(query: &mut QueryBuilder<Sqlite>, filter: &NoteFilter) {
    query.push(if filter.deleted {
        " WHERE deleted_at IS NOT NULL"
    } else {
        " WHERE deleted_at IS NULL"
    });
    if let Some(category) = filter.category {
        query.push(" AND category = ").push_bind(category);
    }
    let search = filter.search.trim();
    if !search.is_empty() {
        let pattern = like_pattern(search);
        query
            .push(" AND (title LIKE ")
            .push_bind(pattern.clone())
            .push(r" ESCAPE '\' OR content LIKE ")
            .push_bind(pattern)
            .push(r" ESCAPE '\')");
    }
}

/// `page: None` returns every match, for exports.
pub async fn list(
    db: impl SqliteExecutor<'_>,
    filter: &NoteFilter,
    page: Option<PageRequest>,
) -> sqlx::Result<Vec<Note>> {
    let mut query = QueryBuilder::new(
        "SELECT id, title, content, category, is_pinned, created_at, updated_at, deleted_at
         FROM notes",
    );
    push_where(&mut query, filter);
    // Only literals reach the SQL text; the id makes the order total, so rows
    // never repeat or go missing between pages.
    let direction = match filter.order {
        SortOrder::Asc => " ASC",
        SortOrder::Desc => " DESC",
    };
    query
        .push(match filter.sort {
            NoteSort::Title => " ORDER BY title COLLATE NOCASE",
            NoteSort::CreatedAt => " ORDER BY created_at",
            NoteSort::UpdatedAt => " ORDER BY updated_at",
        })
        .push(direction)
        .push(", id")
        .push(direction);
    if let Some(page) = page {
        query
            .push(" LIMIT ")
            .push_bind(page.limit())
            .push(" OFFSET ")
            .push_bind(page.offset());
    }
    query.build_query_as().fetch_all(db).await
}

pub async fn count(db: impl SqliteExecutor<'_>, filter: &NoteFilter) -> sqlx::Result<i64> {
    let mut query = QueryBuilder::new("SELECT COUNT(*) FROM notes");
    push_where(&mut query, filter);
    query.build_query_scalar().fetch_one(db).await
}

pub async fn stats(db: impl SqliteExecutor<'_>, week_start: &str) -> sqlx::Result<NoteStats> {
    sqlx::query_as!(
        NoteStats,
        r#"SELECT
             COUNT(*) FILTER (WHERE deleted_at IS NULL) AS "total!: u32",
             COUNT(*) FILTER (WHERE deleted_at IS NULL AND is_pinned = 1) AS "pinned!: u32",
             COUNT(*) FILTER (WHERE deleted_at IS NULL AND created_at >= ?) AS "created_this_week!: u32",
             COUNT(*) FILTER (WHERE deleted_at IS NOT NULL) AS "deleted!: u32"
           FROM notes"#,
        week_start
    )
    .fetch_one(db)
    .await
}

pub async fn insert(
    db: impl SqliteExecutor<'_>,
    id: &str,
    input: &NoteInput,
    now: &str,
) -> sqlx::Result<Note> {
    sqlx::query_as!(
        Note,
        r#"INSERT INTO notes (id, title, content, category, is_pinned, created_at, updated_at)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
           RETURNING id AS "id!", title AS "title!", content AS "content!",
             category AS "category!: NoteCategory", is_pinned AS "is_pinned!: bool",
             created_at AS "created_at!", updated_at AS "updated_at!", deleted_at"#,
        id,
        input.title,
        input.content,
        input.category,
        input.is_pinned,
        now
    )
    .fetch_one(db)
    .await
}

/// `None` when the note does not exist or is deleted.
pub async fn update(
    db: impl SqliteExecutor<'_>,
    id: &str,
    input: &NoteInput,
    now: &str,
) -> sqlx::Result<Option<Note>> {
    sqlx::query_as!(
        Note,
        r#"UPDATE notes
           SET title = ?, content = ?, category = ?, is_pinned = ?, updated_at = ?
           WHERE id = ? AND deleted_at IS NULL
           RETURNING id AS "id!", title AS "title!", content AS "content!",
             category AS "category!: NoteCategory", is_pinned AS "is_pinned!: bool",
             created_at AS "created_at!", updated_at AS "updated_at!", deleted_at"#,
        input.title,
        input.content,
        input.category,
        input.is_pinned,
        now,
        id
    )
    .fetch_optional(db)
    .await
}

/// Returns whether an active note was deleted.
pub async fn soft_delete(db: impl SqliteExecutor<'_>, id: &str, now: &str) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE notes SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
        now,
        id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Returns whether a deleted note was restored.
pub async fn restore(db: impl SqliteExecutor<'_>, id: &str, now: &str) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE notes SET deleted_at = NULL, updated_at = ? WHERE id = ? AND deleted_at IS NOT NULL",
        now,
        id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}
