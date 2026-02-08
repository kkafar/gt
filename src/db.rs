use std::path::Path;

use anyhow::{Context, Result, anyhow};
use diesel::OptionalExtension;
use diesel::SelectableHelper;
use diesel::prelude::*;
use diesel::result::{DatabaseErrorKind, Error as DieselError};
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

pub mod models;
pub mod schema;

use crate::error::AppError;
use models::{Bookmark, BookmarkChangeset, NewBookmark};
use schema::bookmarks;

type DbResult<T> = std::result::Result<T, AppError>;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

/// Thin wrapper owning the SQLite connection and encapsulating Diesel operations.
pub struct Database {
    conn: SqliteConnection,
}

impl Database {
    /// Create (or open) the SQLite database at `db_path`, run pending migrations,
    /// and return a ready-to-use `Database`.
    pub fn establish(db_path: &Path) -> Result<Self> {
        let db_path_str = path_to_string(db_path)?;
        let mut conn = SqliteConnection::establish(&db_path_str)
            .with_context(|| format!("failed to open database at {db_path_str}"))?;
        run_migrations(&mut conn)?;
        Ok(Self { conn })
    }

    fn conn(&mut self) -> &mut SqliteConnection {
        &mut self.conn
    }

    /// Insert a new bookmark row. Returns the created bookmark.
    pub fn insert_bookmark(&mut self, alias_value: &str, path_value: &Path) -> DbResult<Bookmark> {
        let ts = current_timestamp();
        let path = path_value
            .to_str()
            .ok_or_else(|| AppError::InvalidPath(path_value.to_path_buf()))?
            .to_owned();

        let new_row = NewBookmark {
            alias: alias_value.to_owned(),
            path,
            access_count: 0,
            created_at: ts,
            updated_at: ts,
        };

        let bookmark = diesel::insert_into(bookmarks::table)
            .values(&new_row)
            .returning(Bookmark::as_returning())
            .get_result(self.conn())
            .map_err(|err| match err {
                DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _) => {
                    AppError::AliasExists(alias_value.to_owned())
                }
                err => AppError::from(err),
            })?;

        log::info!("Inserted bookmark `{alias_value}` -> {}", bookmark.path);

        Ok(bookmark)
    }

    /// Delete a bookmark by alias. Returns number of rows removed (0 or 1).
    pub fn delete_bookmark(&mut self, alias_value: &str) -> Result<usize> {
        use schema::bookmarks::dsl;

        diesel::delete(dsl::bookmarks.filter(dsl::alias.eq(alias_value)))
            .execute(self.conn())
            .with_context(|| format!("failed deleting alias `{alias_value}`"))
    }

    /// Fetch a bookmark by alias, if present.
    pub fn get_bookmark(&mut self, alias_value: &str) -> Result<Option<Bookmark>> {
        use schema::bookmarks::dsl;

        dsl::bookmarks
            .filter(dsl::alias.eq(alias_value))
            .first::<Bookmark>(self.conn())
            .optional()
            .with_context(|| format!("failed fetching alias `{alias_value}`"))
    }

    /// Return all bookmarks ordered alphabetically by alias.
    pub fn list_bookmarks(&mut self) -> Result<Vec<Bookmark>> {
        use schema::bookmarks::dsl;

        dsl::bookmarks
            .order(dsl::alias.asc())
            .load::<Bookmark>(self.conn())
            .context("failed listing bookmarks")
    }

    /// Return all bookmarks ordered by descending access count, then alias.
    pub fn list_bookmarks_by_frequency(&mut self) -> Result<Vec<Bookmark>> {
        use schema::bookmarks::dsl;

        dsl::bookmarks
            .order((dsl::access_count.desc(), dsl::alias.asc()))
            .load::<Bookmark>(self.conn())
            .context("failed listing bookmarks by frequency")
    }

    /// Update alias and/or path for a bookmark; returns the updated row when it exists.
    pub fn update_bookmark(
        &mut self,
        alias_value: &str,
        new_alias: Option<&str>,
        new_path: Option<&Path>,
    ) -> Result<Option<Bookmark>> {
        use schema::bookmarks::dsl;

        if new_alias.is_none() && new_path.is_none() {
            return self.get_bookmark(alias_value);
        }

        let mut changes = BookmarkChangeset::default();
        if let Some(alias_str) = new_alias {
            changes.alias = Some(alias_str.to_owned());
        }
        if let Some(path) = new_path {
            changes.path = Some(path_to_string(path)?);
        }
        changes.updated_at = Some(current_timestamp());

        diesel::update(dsl::bookmarks.filter(dsl::alias.eq(alias_value)))
            .set(&changes)
            .returning(Bookmark::as_returning())
            .get_result(self.conn())
            .optional()
            .with_context(|| format!("failed updating alias `{alias_value}`"))
    }

    /// Increment the `access_count` for the given alias and return the row.
    pub fn increment_access_count(&mut self, alias_value: &str) -> Result<Option<Bookmark>> {
        use schema::bookmarks::dsl;

        diesel::update(dsl::bookmarks.filter(dsl::alias.eq(alias_value)))
            .set((
                dsl::access_count.eq(dsl::access_count + 1),
                dsl::updated_at.eq(current_timestamp()),
            ))
            .returning(Bookmark::as_returning())
            .get_result(self.conn())
            .optional()
            .with_context(|| format!("failed incrementing access count for `{alias_value}`"))
    }
}

/// Apply any pending Diesel migrations.
fn run_migrations(conn: &mut SqliteConnection) -> Result<()> {
    conn.run_pending_migrations(MIGRATIONS)
        .map(|_| ())
        .map_err(|err| anyhow!("running embedded migrations failed: {err}"))
}

/// Convert a filesystem path to an owned UTF-8 `String`.
fn path_to_string(path: &Path) -> Result<String> {
    path.to_str()
        .map(|s| s.to_owned())
        .ok_or_else(|| anyhow!("path contains invalid UTF-8"))
}

/// Return the current UNIX timestamp in seconds.
fn current_timestamp() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
