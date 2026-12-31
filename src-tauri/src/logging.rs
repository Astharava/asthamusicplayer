use std::path::Path;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};

/// Local daily log files, seven kept. Nothing is ever sent anywhere.
/// The returned guard must live as long as the application.
pub fn init(log_dir: &Path) -> Option<WorkerGuard> {
    // The appender prunes old files before creating the directory and complains
    // if it is missing, so create it first.
    if let Err(error) = std::fs::create_dir_all(log_dir) {
        eprintln!("cannot create {}: {error}", log_dir.display());
        return None;
    }
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("asthamusicplayer")
        .filename_suffix("log")
        .max_log_files(7)
        .build(log_dir);
    match appender {
        Ok(appender) => {
            let (writer, guard) = tracing_appender::non_blocking(appender);
            if let Err(error) = tracing_subscriber::fmt()
                .with_writer(writer)
                .with_ansi(false)
                .try_init()
            {
                eprintln!("logging was already initialised: {error}");
            }
            Some(guard)
        }
        Err(error) => {
            // The player still works without a log file.
            eprintln!("cannot write logs to {}: {error}", log_dir.display());
            None
        }
    }
}
