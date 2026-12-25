use serde::{Deserialize, Serialize};
use specta::Type;

use crate::kernel::SortOrder;

/// Exported to the frontend, so both sides validate against the same numbers.
/// Keep in step with the CHECK constraints in the migration.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteLimits {
    pub title: usize,
    pub content: usize,
}

pub const NOTE_LIMITS: NoteLimits = NoteLimits {
    title: 200,
    content: 10_000,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, sqlx::Type)]
#[serde(rename_all = "camelCase")]
#[sqlx(rename_all = "lowercase")]
pub enum NoteCategory {
    Personal,
    Work,
    Idea,
}

#[derive(Debug, Clone, Serialize, Type, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub category: NoteCategory,
    pub is_pinned: bool,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// The editable fields, used for both create and update.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NoteInput {
    pub title: String,
    pub content: String,
    pub category: NoteCategory,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum NoteSort {
    Title,
    CreatedAt,
    #[default]
    UpdatedAt,
}

#[derive(Debug, Clone, Default, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NoteFilter {
    pub search: String,
    pub category: Option<NoteCategory>,
    /// Lists the deleted notes instead of the active ones.
    pub deleted: bool,
    pub sort: NoteSort,
    pub order: SortOrder,
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NoteStats {
    pub total: u32,
    pub pinned: u32,
    pub created_this_week: u32,
    pub deleted: u32,
}
