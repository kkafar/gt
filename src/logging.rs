use anyhow::Result;
use log::LevelFilter;
use log4rs::{
    Handle,
    append::console::{ConsoleAppender, Target},
    config::{Appender, Config, Root},
    encode::pattern::PatternEncoder,
};

/// Configure log4rs using optional CLI-provided log level.
///
/// Returns the active log4rs handle so the caller can keep it alive for the
/// duration of the program.
pub fn configure_logging(level: Option<LevelFilter>) -> Result<Handle> {
    let level = level.unwrap_or(LevelFilter::Info);

    let stdout = ConsoleAppender::builder()
        .encoder(Box::new(PatternEncoder::new(
            "{d(%Y-%m-%d %H:%M:%S)} [{l}] {m}{n}",
        )))
        .target(Target::Stdout)
        .build();

    let config = Config::builder()
        .appender(Appender::builder().build("stdout", Box::new(stdout)))
        .build(Root::builder().appender("stdout").build(level))?;

    let handle = log4rs::init_config(config)?;
    Ok(handle)
}
