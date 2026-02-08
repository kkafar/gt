use std::path::PathBuf;

use diesel::result::{DatabaseErrorKind, Error as DieselError};
use thiserror::Error;

/// Top-level application error type.
///
/// This enum will grow as command and database layers are implemented. For now
/// it captures a few foundational categories so we can wire error propagation
/// throughout the crate.
#[derive(Debug, Error)]
pub enum AppError {
    /// Wrapper for std::io errors.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// Errors originating from Diesel/database interactions.
    #[error("database error: {0}")]
    Database(diesel::result::Error),

    /// Database-level connection issues (e.g., file locked/unavailable).
    #[error("database connection error: {0}")]
    DatabaseConnection(String),

    /// Constraint violations surfaced by the database (unique, foreign key, etc.).
    #[error("database constraint violation ({kind:?}): {detail}")]
    DatabaseConstraint {
        kind: DatabaseErrorKind,
        detail: String,
    },

    /// User attempted to add an alias that already exists.
    #[error("alias `{0}` already exists")]
    AliasExists(String),

    /// Requested alias was not found.
    #[error("alias `{0}` not found")]
    AliasNotFound(String),

    /// Provided path is invalid or cannot be canonicalized.
    #[error("invalid path: {0}")]
    InvalidPath(PathBuf),

    /// Generic catch-all (temporary) for other error sources.
    #[error("{0}")]
    Other(String),
}

impl From<DieselError> for AppError {
    fn from(err: DieselError) -> Self {
        match err {
            DieselError::DatabaseError(kind, info) => {
                let detail = info.message().to_string();
                AppError::DatabaseConstraint { kind, detail }
            }
            other => AppError::Database(other),
        }
    }
}
