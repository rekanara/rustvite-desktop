//! `AppError` is what services and repositories return. `CommandError` is the
//! stable shape the frontend receives: it switches on `code` and translates it.

use serde::Serialize;
use specta::Type;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("validation failed: {0:?}")]
    Validation(Vec<FieldError>),
    #[error("record not found")]
    NotFound,
    /// The database could not be opened at startup or after a failed restore.
    #[error("the database is not available")]
    DatabaseUnavailable,
    #[error("the database was written by a newer version of the app")]
    DatabaseTooNew,
    #[error("the file is not a valid backup: {0}")]
    BackupInvalid(String),
    #[error("the backup was made by a newer version of the app")]
    BackupTooNew,
    #[error("the live database file cannot be used here")]
    LiveDatabaseFile,
    #[error("updates are not configured in this build")]
    UpdaterDisabled,
    #[error("update failed: {0}")]
    #[cfg_attr(mobile, expect(dead_code, reason = "stores update mobile apps"))]
    Update(String),
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("unexpected error: {0}")]
    Unexpected(String),
}

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    ValidationError,
    NotFound,
    DatabaseUnavailable,
    DatabaseTooNew,
    BackupInvalid,
    BackupTooNew,
    LiveDatabaseFile,
    UpdaterDisabled,
    UpdateFailed,
    FileError,
    InternalError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum FieldRule {
    Required,
    TooLong,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FieldError {
    pub field: &'static str,
    pub rule: FieldRule,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: ErrorCode,
    /// English, for logs and developers. The UI translates `code` instead.
    pub message: String,
    pub fields: Vec<FieldError>,
}

pub type CommandResult<T> = Result<T, CommandError>;

impl AppError {
    pub fn unexpected(e: impl std::fmt::Display) -> Self {
        Self::Unexpected(e.to_string())
    }

    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::Validation(_) => ErrorCode::ValidationError,
            Self::NotFound => ErrorCode::NotFound,
            Self::DatabaseUnavailable => ErrorCode::DatabaseUnavailable,
            Self::DatabaseTooNew => ErrorCode::DatabaseTooNew,
            Self::BackupInvalid(_) => ErrorCode::BackupInvalid,
            Self::BackupTooNew => ErrorCode::BackupTooNew,
            Self::LiveDatabaseFile => ErrorCode::LiveDatabaseFile,
            Self::UpdaterDisabled => ErrorCode::UpdaterDisabled,
            Self::Update(_) => ErrorCode::UpdateFailed,
            Self::Io(_) => ErrorCode::FileError,
            Self::Db(_) | Self::Migrate(_) | Self::Unexpected(_) => ErrorCode::InternalError,
        }
    }
}

/// The boundary where errors leave Rust, so it is also where they are logged.
impl From<AppError> for CommandError {
    fn from(e: AppError) -> Self {
        let code = e.code();
        let (message, fields) = match e {
            AppError::Validation(fields) => ("Validation failed".into(), fields),
            e if code == ErrorCode::InternalError => {
                log::error!("{e}");
                sentry::capture_error(&e);
                ("Internal error".into(), Vec::new())
            }
            e => {
                log::warn!("{e}");
                (e.to_string(), Vec::new())
            }
        };
        Self {
            code,
            message,
            fields,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_error_has_a_stable_shape_and_hides_internals() {
        let e = CommandError::from(AppError::Validation(vec![FieldError {
            field: "title",
            rule: FieldRule::TooLong,
        }]));
        assert_eq!(
            serde_json::to_value(e).unwrap(),
            serde_json::json!({
                "code": "VALIDATION_ERROR",
                "message": "Validation failed",
                "fields": [{ "field": "title", "rule": "tooLong" }],
            })
        );

        let e = CommandError::from(AppError::unexpected("SELECT secret"));
        assert_eq!(e.code, ErrorCode::InternalError);
        assert_eq!(e.message, "Internal error");
    }
}
