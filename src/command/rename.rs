use anyhow::{Result, anyhow};

use crate::{config::Config, db::Database, error::AppError};

pub fn run(cfg: &Config, alias: String, new_alias: String) -> Result<()> {
    let alias = alias.trim().to_owned();
    if alias.is_empty() {
        return Err(anyhow!("alias must not be empty"));
    }

    let new_alias = new_alias.trim().to_owned();
    if new_alias.is_empty() {
        return Err(anyhow!("new alias must not be empty"));
    }

    if alias == new_alias {
        return Err(anyhow!("alias and new alias are identical"));
    }

    let mut db = Database::establish(cfg.db_path())?;
    if db
        .update_bookmark(&alias, Some(&new_alias), None)?
        .is_none()
    {
        return Err(AppError::AliasNotFound(alias).into());
    }

    Ok(())
}
