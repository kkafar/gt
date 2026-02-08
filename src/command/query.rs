use anyhow::{Result, anyhow};

use crate::{config::Config, db::Database, error::AppError};

pub fn run(cfg: &Config, alias: String) -> Result<()> {
    let alias = alias.trim().to_owned();
    if alias.is_empty() {
        return Err(anyhow!("alias must not be empty"));
    }

    let mut db = Database::establish(cfg.db_path())?;

    let bookmark = match db.increment_access_count(&alias)? {
        Some(bookmark) => bookmark,
        None => return Err(AppError::AliasNotFound(alias).into()),
    };

    println!("{}", bookmark.path);

    Ok(())
}
