use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};

use crate::{config::Config, db::Database, error::AppError};

pub fn run(
    cfg: &Config,
    alias: String,
    new_alias: Option<String>,
    path: Option<PathBuf>,
) -> Result<()> {
    let alias = alias.trim().to_owned();
    if alias.is_empty() {
        return Err(anyhow!("alias must not be empty"));
    }

    let new_alias = if let Some(value) = new_alias {
        let trimmed = value.trim().to_owned();
        if trimmed.is_empty() {
            return Err(anyhow!("new alias must not be empty"));
        }
        Some(trimmed)
    } else {
        None
    };

    let new_path = if let Some(path) = path {
        let resolved = path
            .canonicalize()
            .with_context(|| format!("failed to canonicalize path `{}`", path.display()))?;
        if !resolved.is_dir() {
            return Err(anyhow!("path `{}` is not a directory", resolved.display()));
        }
        Some(resolved)
    } else {
        None
    };

    if new_alias.is_none() && new_path.is_none() {
        return Err(anyhow!(
            "nothing to update; provide --new-alias and/or --path"
        ));
    }

    let mut db = Database::establish(cfg.db_path())?;
    if db
        .update_bookmark(&alias, new_alias.as_deref(), new_path.as_deref())?
        .is_none()
    {
        return Err(AppError::AliasNotFound(alias).into());
    }

    Ok(())
}
