use std::fs;

use anyhow::{Result, anyhow};
use directories::ProjectDirs;
use log::LevelFilter;
use log4rs::{
    Handle,
    append::rolling_file::{
        RollingFileAppender,
        policy::compound::{
            CompoundPolicy, roll::fixed_window::FixedWindowRoller, trigger::size::SizeTrigger,
        },
    },
    config::{Appender, Config, Root},
    encode::pattern::PatternEncoder,
};

const LOG_PATTERN: &str = "{d(%Y-%m-%d %H:%M:%S)} [{l}] {m}{n}";
const MAX_LOG_SIZE_BYTES: u64 = 1 * 1024 * 1024;
const LOG_FILE_NAME: &str = "logfile.log";
const LOG_HISTORY_FILES: u32 = 5;
const LOG_ROLLOVER_PATTERN: &str = "logfile.{}.log";

/// Configure log4rs using optional CLI-provided log level.
///
/// Returns the active log4rs handle so the caller can keep it alive for the
/// duration of the program.
pub fn configure_logging(level: Option<LevelFilter>) -> Result<Handle> {
    let level = level.unwrap_or(LevelFilter::Info);

    let project_dirs =
        ProjectDirs::from("", "", "gt").ok_or_else(|| anyhow!("missing XDG directories"))?;
    let state_dir = project_dirs
        .state_dir()
        .unwrap_or_else(|| project_dirs.data_dir());
    fs::create_dir_all(state_dir)?;
    let log_path = state_dir.join(LOG_FILE_NAME);
    let roll_pattern_path = state_dir.join(LOG_ROLLOVER_PATTERN);
    let roll_pattern = roll_pattern_path
        .to_str()
        .ok_or_else(|| anyhow!("log roll pattern is not valid UTF-8"))?;

    let roller = FixedWindowRoller::builder().build(roll_pattern, LOG_HISTORY_FILES)?;

    let policy = CompoundPolicy::new(
        Box::new(SizeTrigger::new(MAX_LOG_SIZE_BYTES)),
        Box::new(roller),
    );

    let file_appender = RollingFileAppender::builder()
        .encoder(Box::new(PatternEncoder::new(LOG_PATTERN)))
        .build(log_path, Box::new(policy))?;

    let config = Config::builder()
        .appender(Appender::builder().build("rolling_file", Box::new(file_appender)))
        .build(Root::builder().appender("rolling_file").build(level))?;

    let handle = log4rs::init_config(config)?;
    Ok(handle)
}
