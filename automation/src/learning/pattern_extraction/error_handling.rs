//! Error Handling and Logging for Pattern Extraction
//!
//! This module provides comprehensive error handling and logging
//! for pattern extraction operations.

use anyhow::{anyhow, Result};
use chrono::Utc;
use std::fmt;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Pattern extraction error types
#[derive(Debug, Clone)]
pub enum PatternExtractionError {
    /// Parsing error
    ParsingError {
        file: String,
        language: String,
        message: String,
    },
    /// Extraction error
    ExtractionError {
        pattern_type: String,
        message: String,
    },
    /// Storage error
    StorageError {
        operation: String,
        message: String,
    },
    /// Validation error
    ValidationError {
        field: String,
        message: String,
    },
    /// Configuration error
    ConfigError {
        setting: String,
        message: String,
    },
    /// Integration error
    IntegrationError {
        component: String,
        message: String,
    },
}

impl fmt::Display for PatternExtractionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PatternExtractionError::ParsingError {
                file,
                language,
                message,
            } => {
                write!(
                    f,
                    "Parsing error in {} ({}): {}",
                    file, language, message
                )
            }
            PatternExtractionError::ExtractionError {
                pattern_type,
                message,
            } => {
                write!(
                    f,
                    "Extraction error for {} patterns: {}",
                    pattern_type, message
                )
            }
            PatternExtractionError::StorageError {
                operation,
                message,
            } => {
                write!(
                    f,
                    "Storage error during {}: {}",
                    operation, message
                )
            }
            PatternExtractionError::ValidationError { field, message } => {
                write!(f, "Validation error in {}: {}", field, message)
            }
            PatternExtractionError::ConfigError { setting, message } => {
                write!(f, "Configuration error for {}: {}", setting, message)
            }
            PatternExtractionError::IntegrationError {
                component,
                message,
            } => {
                write!(
                    f,
                    "Integration error with {}: {}",
                    component, message
                )
            }
        }
    }
}

impl std::error::Error for PatternExtractionError {}

/// Log entry for pattern extraction events
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// Timestamp of the event
    pub timestamp: String,
    /// Log level (DEBUG, INFO, WARN, ERROR)
    pub level: LogLevel,
    /// Event message
    pub message: String,
    /// Additional context
    pub context: Option<String>,
    /// Error details (if applicable)
    pub error: Option<String>,
}

/// Log level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

/// Error recovery strategy
#[derive(Debug, Clone, Copy)]
pub enum RecoveryStrategy {
    /// Log and continue processing
    LogAndContinue,
    /// Log and fail immediately
    LogAndFail,
    /// Retry with exponential backoff
    RetryWithBackoff,
    /// Skip and continue
    SkipAndContinue,
}

/// Error handler for pattern extraction
pub struct ErrorHandler {
    logs: Arc<RwLock<Vec<LogEntry>>>,
    recovery_strategy: RecoveryStrategy,
    enable_logging: bool,
    max_log_entries: usize,
}

impl ErrorHandler {
    /// Create a new error handler
    pub fn new(recovery_strategy: RecoveryStrategy, enable_logging: bool) -> Self {
        ErrorHandler {
            logs: Arc::new(RwLock::new(Vec::new())),
            recovery_strategy,
            enable_logging,
            max_log_entries: 10000,
        }
    }

    /// Log a debug message
    pub async fn debug(&self, message: &str, context: Option<&str>) {
        if self.enable_logging {
            self.log(LogLevel::Debug, message, context, None).await;
        }
    }

    /// Log an info message
    pub async fn info(&self, message: &str, context: Option<&str>) {
        if self.enable_logging {
            self.log(LogLevel::Info, message, context, None).await;
        }
    }

    /// Log a warning message
    pub async fn warn(&self, message: &str, context: Option<&str>) {
        if self.enable_logging {
            self.log(LogLevel::Warn, message, context, None).await;
        }
    }

    /// Log an error message
    pub async fn error(&self, message: &str, context: Option<&str>, error: Option<&str>) {
        if self.enable_logging {
            self.log(LogLevel::Error, message, context, error).await;
        }
    }

    /// Log a parsing error
    pub async fn log_parsing_error(
        &self,
        file: &str,
        language: &str,
        error: &str,
    ) {
        let message = format!("Parsing error in {} ({})", file, language);
        let context = Some(format!("File: {}, Language: {}", file, language));
        self.error(&message, context.as_deref(), Some(error)).await;
    }

    /// Log an extraction error
    pub async fn log_extraction_error(
        &self,
        pattern_type: &str,
        error: &str,
    ) {
        let message = format!("Extraction error for {} patterns", pattern_type);
        self.error(&message, Some(pattern_type), Some(error)).await;
    }

    /// Log a storage error
    pub async fn log_storage_error(
        &self,
        operation: &str,
        error: &str,
    ) {
        let message = format!("Storage error during {}", operation);
        self.error(&message, Some(operation), Some(error)).await;
    }

    /// Log a validation error
    pub async fn log_validation_error(
        &self,
        field: &str,
        error: &str,
    ) {
        let message = format!("Validation error in {}", field);
        self.error(&message, Some(field), Some(error)).await;
    }

    /// Log an integration error
    pub async fn log_integration_error(
        &self,
        component: &str,
        error: &str,
    ) {
        let message = format!("Integration error with {}", component);
        self.error(&message, Some(component), Some(error)).await;
    }

    /// Get all log entries
    pub async fn get_logs(&self) -> Vec<LogEntry> {
        self.logs.read().await.clone()
    }

    /// Get logs filtered by level
    pub async fn get_logs_by_level(&self, level: LogLevel) -> Vec<LogEntry> {
        self.logs
            .read()
            .await
            .iter()
            .filter(|l| l.level == level)
            .cloned()
            .collect()
    }

    /// Get recent logs
    pub async fn get_recent_logs(&self, count: usize) -> Vec<LogEntry> {
        let logs = self.logs.read().await;
        logs.iter()
            .rev()
            .take(count)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    /// Clear all logs
    pub async fn clear_logs(&self) {
        self.logs.write().await.clear();
    }

    /// Get error count
    pub async fn get_error_count(&self) -> usize {
        self.logs
            .read()
            .await
            .iter()
            .filter(|l| l.level == LogLevel::Error)
            .count()
    }

    /// Get warning count
    pub async fn get_warning_count(&self) -> usize {
        self.logs
            .read()
            .await
            .iter()
            .filter(|l| l.level == LogLevel::Warn)
            .count()
    }

    /// Get recovery strategy
    pub fn get_recovery_strategy(&self) -> RecoveryStrategy {
        self.recovery_strategy
    }

    /// Set recovery strategy
    pub fn set_recovery_strategy(&mut self, strategy: RecoveryStrategy) {
        self.recovery_strategy = strategy;
    }

    /// Check if should continue on error
    pub fn should_continue_on_error(&self) -> bool {
        matches!(
            self.recovery_strategy,
            RecoveryStrategy::LogAndContinue | RecoveryStrategy::SkipAndContinue
        )
    }

    /// Internal log function
    async fn log(
        &self,
        level: LogLevel,
        message: &str,
        context: Option<&str>,
        error: Option<&str>,
    ) {
        let entry = LogEntry {
            timestamp: Utc::now().to_rfc3339(),
            level,
            message: message.to_string(),
            context: context.map(|s| s.to_string()),
            error: error.map(|s| s.to_string()),
        };

        let mut logs = self.logs.write().await;

        // Print to stderr for immediate visibility
        eprintln!("[{}] {}", entry.level, entry.message);
        if let Some(ctx) = &entry.context {
            eprintln!("  Context: {}", ctx);
        }
        if let Some(err) = &entry.error {
            eprintln!("  Error: {}", err);
        }

        // Store in log buffer
        logs.push(entry);

        // Trim logs if exceeding max size
        if logs.len() > self.max_log_entries {
            let remove_count = logs.len() - self.max_log_entries;
            logs.drain(0..remove_count);
        }
    }
}

/// Error recovery helper
pub struct ErrorRecovery;

impl ErrorRecovery {
    /// Convert a Result to a recoverable error
    pub fn recover<T>(result: Result<T>, strategy: RecoveryStrategy) -> Result<Option<T>> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(e) => match strategy {
                RecoveryStrategy::LogAndContinue => {
                    eprintln!("Error (continuing): {}", e);
                    Ok(None)
                }
                RecoveryStrategy::LogAndFail => Err(e),
                RecoveryStrategy::RetryWithBackoff => Err(e),
                RecoveryStrategy::SkipAndContinue => {
                    eprintln!("Error (skipping): {}", e);
                    Ok(None)
                }
            },
        }
    }

    /// Retry with exponential backoff
    pub async fn retry_with_backoff<F, T>(
        mut f: F,
        max_retries: u32,
    ) -> Result<T>
    where
        F: FnMut() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T>>>>,
    {
        let mut last_error = None;

        for attempt in 0..max_retries {
            match f().await {
                Ok(value) => return Ok(value),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < max_retries - 1 {
                        let delay = std::time::Duration::from_millis(
                            100 * (2_u64.pow(attempt as u32)),
                        );
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow!("Failed after {} retries", max_retries)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_error_handler_creation() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        assert_eq!(handler.get_error_count().await, 0);
    }

    #[tokio::test]
    async fn test_error_logging() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.error("Test error", Some("test context"), Some("error details")).await;

        let logs = handler.get_logs().await;
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].level, LogLevel::Error);
    }

    #[tokio::test]
    async fn test_parsing_error_logging() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.log_parsing_error("test.rs", "rust", "syntax error").await;

        let logs = handler.get_logs().await;
        assert_eq!(logs.len(), 1);
        assert!(logs[0].message.contains("Parsing error"));
    }

    #[tokio::test]
    async fn test_log_filtering() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.info("Info message", None).await;
        handler.warn("Warning message", None).await;
        handler.error("Error message", None, None).await;

        let errors = handler.get_logs_by_level(LogLevel::Error).await;
        assert_eq!(errors.len(), 1);
    }

    #[tokio::test]
    async fn test_log_clearing() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        handler.info("Test message", None).await;
        assert_eq!(handler.get_logs().await.len(), 1);

        handler.clear_logs().await;
        assert_eq!(handler.get_logs().await.len(), 0);
    }

    #[tokio::test]
    async fn test_recovery_strategy() {
        let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
        assert!(handler.should_continue_on_error());

        let handler = ErrorHandler::new(RecoveryStrategy::LogAndFail, true);
        assert!(!handler.should_continue_on_error());
    }

    #[test]
    fn test_error_display() {
        let error = PatternExtractionError::ParsingError {
            file: "test.rs".to_string(),
            language: "rust".to_string(),
            message: "syntax error".to_string(),
        };

        let display = format!("{}", error);
        assert!(display.contains("Parsing error"));
        assert!(display.contains("test.rs"));
    }
}
