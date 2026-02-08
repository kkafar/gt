use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use log::LevelFilter;

use crate::command;
use crate::config::Config;

/// Global CLI entrypoint definition.
#[derive(Parser, Debug)]
#[command(
    name = "gt",
    about = "Filesystem bookmark manager",
    version,
    author,
    propagate_version = true,
    arg_required_else_help = true
)]
pub struct Cli {
    /// Override logging level (e.g., info, debug, trace)
    #[arg(short, long, global = true, value_name = "LEVEL")]
    pub log_level: Option<LevelFilter>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Add a new bookmark alias
    Add {
        /// Alias name used to reference the path
        alias: String,
        /// Optional path to store; defaults to current working directory
        path: Option<PathBuf>,
    },

    /// Resolve an alias to its stored path
    Query {
        /// Alias name to resolve
        alias: String,
    },

    /// Remove an alias and its associated path
    Remove {
        /// Alias name to delete
        alias: String,
    },

    /// Rename an existing alias
    Rename {
        /// Current alias name
        alias: String,
        /// New alias name
        new_alias: String,
    },

    /// Update alias metadata (rename and/or path)
    Update {
        /// Alias to update
        alias: String,
        /// Provide a new alias name
        #[arg(long)]
        new_alias: Option<String>,
        /// Provide a new path
        #[arg(long)]
        path: Option<PathBuf>,
    },

    /// List stored aliases
    #[command(visible_alias = "ls")]
    List {
        /// Sort output by descending access count
        #[arg(long)]
        frequent: bool,
    },
}

impl Commands {
    pub fn handle(self, cfg: &Config) -> Result<()> {
        match self {
            Commands::Add { alias, path } => command::add::run(cfg, alias, path),
            Commands::Query { alias } => command::query::run(cfg, alias),
            Commands::Remove { alias } => command::remove::run(cfg, alias),
            Commands::Rename { alias, new_alias } => command::rename::run(cfg, alias, new_alias),
            Commands::Update {
                alias,
                new_alias,
                path,
            } => command::update::run(cfg, alias, new_alias, path),
            Commands::List { frequent } => command::list::run(cfg, frequent),
        }
    }
}
