use std::path::PathBuf;

use anyhow::Result;

use crate::config::Config;

pub fn run(
    _cfg: &Config,
    _alias: String,
    _new_alias: Option<String>,
    _path: Option<PathBuf>,
) -> Result<()> {
    todo!("update command implementation")
}
