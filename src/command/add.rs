use std::{env, path::PathBuf};

use anyhow::{Context, Result, anyhow};

use crate::{config::Config, db::Database};

pub fn run(cfg: &Config, alias: String, path: Option<PathBuf>) -> Result<()> {
    let alias = alias.trim().to_owned();
    if alias.is_empty() {
        return Err(anyhow!("alias must not be empty"));
    }

    let mut db = Database::establish(cfg.db_path())?;

    let provided_path = match path {
        Some(path) => path,
        None => env::current_dir().context("failed to resolve current working directory")?,
    };

    let resolved_path = provided_path
        .canonicalize()
        .with_context(|| format!("failed to canonicalize path `{}`", provided_path.display()))?;

    if !resolved_path.is_dir() {
        return Err(anyhow!(
            "path `{}` is not a directory",
            resolved_path.display()
        ));
    }

    let bookmark = db.insert_bookmark(&alias, &resolved_path)?;

    println!("{}", bookmark.path);

    Ok(())
}
