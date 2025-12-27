use std::collections::HashMap;
use std::fs;
use std::io::Write as IoWrite;
use std::path::Path;
use std::sync::Mutex;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn, Level as TracingLevel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogLevel {
    DEBUG,
    INFO,
    WARN,
    ERROR,
}

impl LogLevel {
    fn priority(&self) -> u8 {
        match self {
            LogLevel::DEBUG => 0,
            LogLevel::INFO => 1,
            LogLevel::WARN => 2,
            LogLevel::ERROR => 3,
        }
    }
}

pub mod Log {
    use super::*;

    static CURRENT_LEVEL: Mutex<LogLevel> = Mutex::new(LogLevel::INFO);
    static LOGGERS: Mutex<HashMap<String, Logger>> = Mutex::new(HashMap::new());
    static LOG_PATH: Mutex<String> = Mutex::new(String::new());
    static LAST_LOG_TIME: Mutex<i64> = Mutex::new(0);

    pub fn should_log(level: &LogLevel) -> bool {
        let current = CURRENT_LEVEL.lock().unwrap();
        level.priority() >= current.priority()
    }

    #[derive(Debug, Clone)]
    pub struct Logger {
        tags: HashMap<String, serde_json::Value>,
    }

    impl Logger {
        pub fn debug(&self, message: Option<&str>, extra: Option<HashMap<String, serde_json::Value>>) {
            if should_log(&LogLevel::DEBUG) {
                self.log("DEBUG", message, extra);
            }
        }

        pub fn info(&self, message: Option<&str>, extra: Option<HashMap<String, serde_json::Value>>) {
            if should_log(&LogLevel::INFO) {
                self.log("INFO", message, extra);
            }
        }

        pub fn warn(&self, message: Option<&str>, extra: Option<HashMap<String, serde_json::Value>>) {
            if should_log(&LogLevel::WARN) {
                self.log("WARN", message, extra);
            }
        }

        pub fn error(&self, message: Option<&str>, extra: Option<HashMap<String, serde_json::Value>>) {
            if should_log(&LogLevel::ERROR) {
                self.log("ERROR", message, extra);
            }
        }

        pub fn tag(mut self, key: &str, value: &str) -> Self {
            self.tags.insert(key.to_string(), serde_json::Value::String(value.to_string()));
            self
        }

        pub fn clone_with_tags(&self) -> Self {
            Self {
                tags: self.tags.clone(),
            }
        }

        fn log(&self, level: &str, message: Option<&str>, extra: Option<HashMap<String, serde_json::Value>>) {
            let mut combined_tags = self.tags.clone();
            if let Some(e) = extra {
                combined_tags.extend(e);
            }

            let prefix = combined_tags.iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>()
                .join(" ");

            let now = Utc::now();
            let mut last_time = LAST_LOG_TIME.lock().unwrap();
            let diff = now.timestamp_millis() - *last_time;
            *last_time = now.timestamp_millis();

            let timestamp = now.format("%Y-%m-%dT%H:%M:%S").to_string();
            let log_line = format!("{} +{}ms {} {}\n", timestamp, diff, prefix, message.unwrap_or(""));

            // Write to stderr or file
            let path = LOG_PATH.lock().unwrap();
            if path.is_empty() {
                eprint!("{}", log_line);
            } else {
                if let Ok(mut file) = fs::OpenOptions::new().append(true).open(&*path) {
                    let _ = file.write_all(log_line.as_bytes());
                }
            }
        }
    }

    pub fn create(tags: Option<HashMap<String, serde_json::Value>>) -> Logger {
        let tags = tags.unwrap_or_default();

        // Check if we have a cached logger for this service
        if let Some(serde_json::Value::String(service)) = tags.get("service") {
            let mut loggers = LOGGERS.lock().unwrap();
            if let Some(logger) = loggers.get(service) {
                return logger.clone();
            }

            let logger = Logger { tags: tags.clone() };
            loggers.insert(service.clone(), logger.clone());
            return logger;
        }

        Logger { tags }
    }

    pub fn default() -> Logger {
        let mut tags = HashMap::new();
        tags.insert("service".to_string(), serde_json::Value::String("default".to_string()));
        create(Some(tags))
    }

    #[derive(Debug)]
    pub struct Options {
        pub print: bool,
        pub dev: Option<bool>,
        pub level: Option<LogLevel>,
    }

    pub async fn init(options: Options) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(level) = options.level {
            *CURRENT_LEVEL.lock().unwrap() = level;
        }

        if options.print {
            return Ok(());
        }

        // Cleanup old log files
        cleanup_old_logs().await?;

        // Set up log file path
        let timestamp = Utc::now().format("%Y%m%dT%H%M%S").to_string();
        let filename = if options.dev.unwrap_or(false) {
            "dev.log".to_string()
        } else {
            format!("{}.log", timestamp)
        };

        let log_path = Path::new("logs").join(filename);
        fs::create_dir_all(log_path.parent().unwrap_or(Path::new(".")))?;

        *LOG_PATH.lock().unwrap() = log_path.to_string_lossy().to_string();

        Ok(())
    }

    async fn cleanup_old_logs() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let log_dir = Path::new("logs");
        if !log_dir.exists() {
            return Ok(());
        }

        let mut entries = Vec::new();
        let mut dir = fs::read_dir(log_dir)?;
        while let Some(entry) = dir.next() {
            let entry = entry?;
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".log") && name.len() == 20 { // YYYYMMDDTHHMMSS.log format
                    entries.push(entry.path());
                }
            }
        }

        entries.sort();
        if entries.len() <= 5 {
            return Ok(());
        }

        // Keep the 10 most recent, delete the rest
        for entry in entries.into_iter().rev().skip(10) {
            let _ = fs::remove_file(entry);
        }

        Ok(())
    }

    pub fn provide<F, R>(properties: HashMap<String, String>, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        // In a real implementation, this would set up logging context
        // For now, just execute the function
        f()
    }
}
