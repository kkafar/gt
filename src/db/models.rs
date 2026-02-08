use std::path::Path;

use anyhow::{Result, anyhow};
use diesel::prelude::*;

use crate::db::schema::bookmarks;

/// Strongly typed representation of a row in the `bookmarks` table.
#[derive(Debug, Clone, Queryable, Identifiable, Selectable)]
#[diesel(table_name = bookmarks)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Bookmark {
    pub id: i32,
    pub alias: String,
    pub path: String,
    pub access_count: i32,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Insert payload for creating a new bookmark entry.
#[derive(Debug, Insertable)]
#[diesel(table_name = bookmarks)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewBookmark {
    pub alias: String,
    pub path: String,
    pub access_count: i32,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Changeset for updating bookmark fields selectively.
#[derive(Debug, AsChangeset, Default)]
#[diesel(table_name = bookmarks)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct BookmarkChangeset {
    pub alias: Option<String>,
    pub path: Option<String>,
    pub access_count: Option<i32>,
    pub updated_at: Option<i64>,
}

/// Convert a filesystem path into an owned UTF-8 string suitable for persistence.
pub fn path_to_string(path: &Path) -> Result<String> {
    path.to_str()
        .map(|s| s.to_owned())
        .ok_or_else(|| anyhow!("path contains invalid UTF-8"))
}
