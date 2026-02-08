use anyhow::Result;
use clap::Parser;

mod cli;
mod command;
mod config;
mod db;
mod error;
mod logging;

fn main() -> Result<()> {
    let cli = cli::Cli::parse();

    let _guard = logging::configure_logging(cli.log_level)?;
    log::info!("gt start");

    let cfg = config::Config::from_cli(&cli)?;

    if let Err(err) = cli.command.handle(&cfg) {
        log::error!("Command failed with error: {err}");
        return Err(err);
    }

    Ok(())
}
