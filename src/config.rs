use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use directories::ProjectDirs;

use crate::cli::Cli;

/// Shared configuration derived from CLI flags and environment.
#[derive(Debug, Clone)]
pub struct Config {
    state_dir: PathBuf,
    data_dir: PathBuf,
    db_path: PathBuf,
}

impl Config {
    /// Build configuration using CLI options and XDG directory layout.
    pub fn from_cli(_cli: &Cli) -> Result<Self> {
        let project_dirs =
            ProjectDirs::from("", "", "gt").ok_or_else(|| anyhow!("missing XDG directories"))?;

        let data_dir = project_dirs.data_dir().to_path_buf();
        std::fs::create_dir_all(&data_dir)?;

        let state_dir = project_dirs
            .state_dir()
            .unwrap_or_else(|| project_dirs.data_dir())
            .to_path_buf();
        std::fs::create_dir_all(&state_dir)?;

        let db_path = data_dir.join("bookmarks.db");

        Ok(Self {
            state_dir,
            data_dir,
            db_path,
        })
    }

    /// Returns the directory used for runtime state (e.g., logs).
    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    /// Returns the directory holding application data.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Returns the SQLite database path.
    pub fn db_path(&self) -> &Path {
        &self.db_path
    }
}
