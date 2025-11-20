//! Structured logging for document management operations
//!
//! Provides structured logging with context for document operations, errors,
//! and performance metrics. Logs are designed to be machine-readable and
//! compatible with log aggregation systems.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// Log level for structured logs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

/// Structured log entry for document operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredLogEntry {
    /// Unique log entry ID
    pub id: String,
    /// Timestamp of the log entry
    pub timestamp: DateTime<Utc>,
    /// Log level
    pub level: LogLevel,
    /// Operation being logged
    pub operation: String,
    /// Document ID (if applicable)
    pub document_id: Option<String>,
    /// Project ID (if applicable)
    pub project_id: Option<String>,
    /// User ID (if applicable)
    pub user_id: Option<String>,
    /// Correlation ID for tracing
    pub correlation_id: Option<String>,
    /// Main log message
    pub message: String,
    /// Additional context
    pub context: HashMap<String, serde_json::Value>,
    /// Duration in milliseconds (for performance logs)
    pub duration_ms: Option<u64>,
    /// Error details (for error logs)
    pub error: Option<ErrorDetails>,
    /// Stack trace (for error logs)
    pub stack_trace: Option<String>,
}

/// Error details in structured logs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDetails {
    pub error_type: String,
    pub error_message: String,
    pub error_code: Option<String>,
}

impl StructuredLogEntry {
    /// Create a new structured log entry
    pub fn new(operation: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            level: LogLevel::Info,
            operation: operation.into(),
            document_id: None,
            project_id: None,
            user_id: None,
            correlation_id: None,
            message: message.into(),
            context: HashMap::new(),
            duration_ms: None,
            error: None,
            stack_trace: None,
        }
    }

    /// Set the log level
    pub fn with_level(mut self, level: LogLevel) -> Self {
        self.level = level;
        self
    }

    /// Set the document ID
    pub fn with_document_id(mut self, id: impl Into<String>) -> Self {
        self.document_id = Some(id.into());
        self
    }

    /// Set the project ID
    pub fn with_project_id(mut self, id: impl Into<String>) -> Self {
        self.project_id = Some(id.into());
        self
    }

    /// Set the user ID
    pub fn with_user_id(mut self, id: impl Into<String>) -> Self {
        self.user_id = Some(id.into());
        self
    }

    /// Set the correlation ID
    pub fn with_correlation_id(mut self, id: impl Into<String>) -> Self {
        self.correlation_id = Some(id.into());
        self
    }

    /// Add context
    pub fn with_context(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.context.insert(key.into(), value);
        self
    }

    /// Add multiple context entries
    pub fn with_contexts(mut self, contexts: HashMap<String, serde_json::Value>) -> Self {
        self.context.extend(contexts);
        self
    }

    /// Set duration
    pub fn with_duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    /// Set error details
    pub fn with_error(mut self, error_type: impl Into<String>, error_message: impl Into<String>) -> Self {
        self.error = Some(ErrorDetails {
            error_type: error_type.into(),
            error_message: error_message.into(),
            error_code: None,
        });
        self.level = LogLevel::Error;
        self
    }

    /// Set error details with code
    pub fn with_error_code(mut self, error_type: impl Into<String>, error_message: impl Into<String>, error_code: impl Into<String>) -> Self {
        self.error = Some(ErrorDetails {
            error_type: error_type.into(),
            error_message: error_message.into(),
            error_code: Some(error_code.into()),
        });
        self.level = LogLevel::Error;
        self
    }

    /// Set stack trace
    pub fn with_stack_trace(mut self, trace: impl Into<String>) -> Self {
        self.stack_trace = Some(trace.into());
        self
    }

    /// Convert to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Convert to pretty JSON string
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Structured logger for document operations
pub trait StructuredLogger: Send + Sync {
    /// Log an entry
    fn log(&self, entry: StructuredLogEntry);

    /// Log operation start
    fn log_operation_start(&self, operation: &str, document_id: Option<&str>, project_id: Option<&str>) {
        let entry = StructuredLogEntry::new(operation, format!("Starting {}", operation))
            .with_level(LogLevel::Debug);
        let entry = if let Some(doc_id) = document_id {
            entry.with_document_id(doc_id)
        } else {
            entry
        };
        let entry = if let Some(proj_id) = project_id {
            entry.with_project_id(proj_id)
        } else {
            entry
        };
        self.log(entry);
    }

    /// Log operation success
    fn log_operation_success(&self, operation: &str, document_id: Option<&str>, project_id: Option<&str>, duration_ms: u64) {
        let entry = StructuredLogEntry::new(operation, format!("{} completed successfully", operation))
            .with_level(LogLevel::Info)
            .with_duration(duration_ms);
        let entry = if let Some(doc_id) = document_id {
            entry.with_document_id(doc_id)
        } else {
            entry
        };
        let entry = if let Some(proj_id) = project_id {
            entry.with_project_id(proj_id)
        } else {
            entry
        };
        self.log(entry);
    }

    /// Log operation error
    fn log_operation_error(&self, operation: &str, error_type: &str, error_message: &str, document_id: Option<&str>, project_id: Option<&str>) {
        let entry = StructuredLogEntry::new(operation, format!("{} failed: {}", operation, error_message))
            .with_error(error_type, error_message);
        let entry = if let Some(doc_id) = document_id {
            entry.with_document_id(doc_id)
        } else {
            entry
        };
        let entry = if let Some(proj_id) = project_id {
            entry.with_project_id(proj_id)
        } else {
            entry
        };
        self.log(entry);
    }

    /// Log validation error
    fn log_validation_error(&self, reason: &str, document_id: Option<&str>) {
        let mut entry = StructuredLogEntry::new("validation", format!("Validation failed: {}", reason))
            .with_level(LogLevel::Warn);
        entry.error = Some(ErrorDetails {
            error_type: "ValidationError".to_string(),
            error_message: reason.to_string(),
            error_code: None,
        });
        let entry = if let Some(doc_id) = document_id {
            entry.with_document_id(doc_id)
        } else {
            entry
        };
        self.log(entry);
    }

    /// Log performance metric
    fn log_performance(&self, operation: &str, duration_ms: u64, document_id: Option<&str>) {
        let entry = StructuredLogEntry::new(operation, format!("{} took {}ms", operation, duration_ms))
            .with_level(LogLevel::Debug)
            .with_duration(duration_ms);
        let entry = if let Some(doc_id) = document_id {
            entry.with_document_id(doc_id)
        } else {
            entry
        };
        self.log(entry);
    }

    /// Log audit event
    fn log_audit(&self, event_type: &str, document_id: &str, project_id: &str, user_id: Option<&str>, details: HashMap<String, serde_json::Value>) {
        let entry = StructuredLogEntry::new("audit", format!("Audit event: {}", event_type))
            .with_level(LogLevel::Info)
            .with_document_id(document_id)
            .with_project_id(project_id)
            .with_contexts(details);
        let entry = if let Some(uid) = user_id {
            entry.with_user_id(uid)
        } else {
            entry
        };
        self.log(entry);
    }
}

/// In-memory structured logger for testing
#[derive(Debug, Clone)]
pub struct InMemoryStructuredLogger {
    entries: Arc<parking_lot::RwLock<Vec<StructuredLogEntry>>>,
}

impl InMemoryStructuredLogger {
    /// Create a new in-memory logger
    pub fn new() -> Self {
        Self {
            entries: Arc::new(parking_lot::RwLock::new(Vec::new())),
        }
    }

    /// Get all logged entries
    pub fn entries(&self) -> Vec<StructuredLogEntry> {
        self.entries.read().clone()
    }

    /// Get entries by operation
    pub fn entries_by_operation(&self, operation: &str) -> Vec<StructuredLogEntry> {
        self.entries
            .read()
            .iter()
            .filter(|e| e.operation == operation)
            .cloned()
            .collect()
    }

    /// Get entries by level
    pub fn entries_by_level(&self, level: LogLevel) -> Vec<StructuredLogEntry> {
        self.entries
            .read()
            .iter()
            .filter(|e| e.level == level)
            .cloned()
            .collect()
    }

    /// Get error entries
    pub fn error_entries(&self) -> Vec<StructuredLogEntry> {
        self.entries_by_level(LogLevel::Error)
    }

    /// Clear all entries
    pub fn clear(&self) {
        self.entries.write().clear();
    }
}

impl Default for InMemoryStructuredLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl StructuredLogger for InMemoryStructuredLogger {
    fn log(&self, entry: StructuredLogEntry) {
        self.entries.write().push(entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_entry_creation() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded");
        assert_eq!(entry.operation, "upload");
        assert_eq!(entry.message, "Document uploaded");
        assert_eq!(entry.level, LogLevel::Info);
    }

    #[test]
    fn test_log_entry_builder() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded")
            .with_level(LogLevel::Debug)
            .with_document_id("doc-123")
            .with_project_id("proj-456")
            .with_duration(100);

        assert_eq!(entry.level, LogLevel::Debug);
        assert_eq!(entry.document_id, Some("doc-123".to_string()));
        assert_eq!(entry.project_id, Some("proj-456".to_string()));
        assert_eq!(entry.duration_ms, Some(100));
    }

    #[test]
    fn test_log_entry_with_error() {
        let entry = StructuredLogEntry::new("upload", "Upload failed")
            .with_error("StorageError", "Disk full");

        assert_eq!(entry.level, LogLevel::Error);
        assert!(entry.error.is_some());
        let error = entry.error.unwrap();
        assert_eq!(error.error_type, "StorageError");
        assert_eq!(error.error_message, "Disk full");
    }

    #[test]
    fn test_in_memory_logger() {
        let logger = InMemoryStructuredLogger::new();
        let entry = StructuredLogEntry::new("upload", "Document uploaded");
        logger.log(entry);

        assert_eq!(logger.entries().len(), 1);
    }

    #[test]
    fn test_logger_entries_by_operation() {
        let logger = InMemoryStructuredLogger::new();
        logger.log(StructuredLogEntry::new("upload", "Upload 1"));
        logger.log(StructuredLogEntry::new("download", "Download 1"));
        logger.log(StructuredLogEntry::new("upload", "Upload 2"));

        let uploads = logger.entries_by_operation("upload");
        assert_eq!(uploads.len(), 2);
    }

    #[test]
    fn test_logger_error_entries() {
        let logger = InMemoryStructuredLogger::new();
        logger.log(StructuredLogEntry::new("upload", "Success"));
        logger.log(StructuredLogEntry::new("upload", "Failed").with_error("Error", "msg"));

        let errors = logger.error_entries();
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn test_log_entry_to_json() {
        let entry = StructuredLogEntry::new("upload", "Document uploaded")
            .with_document_id("doc-123");
        let json = entry.to_json().unwrap();
        assert!(json.contains("upload"));
        assert!(json.contains("doc-123"));
    }
}
