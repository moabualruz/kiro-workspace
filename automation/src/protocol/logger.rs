//! Interaction logging for AI-Automation Protocol

use crate::protocol::error::{ProtocolError, ProtocolResult};
use crate::protocol::types::Message;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

/// Trait for interaction logging
pub trait InteractionLogger: Send + Sync {
    /// Logs a request
    fn log_request(&self, message: &Message) -> ProtocolResult<()>;

    /// Logs a response
    fn log_response(&self, message: &Message) -> ProtocolResult<()>;

    /// Logs an error
    fn log_error(&self, request_id: &str, error: &str) -> ProtocolResult<()>;

    /// Logs a timeout
    fn log_timeout(&self, request_id: &str) -> ProtocolResult<()>;

    /// Logs a fallback
    fn log_fallback(&self, request_id: &str, reason: &str) -> ProtocolResult<()>;

    /// Queries interactions
    fn query_interactions(&self, filter: &InteractionFilter) -> ProtocolResult<Vec<Interaction>>;
}

/// Log entry for an interaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Interaction {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub request_id: String,
    pub message_type: String,
    pub phase: String,
    pub content: String,
    pub outcome: String,
    pub error_message: Option<String>,
    pub processing_time: Option<u64>,
}

impl Interaction {
    /// Creates a new interaction log entry
    pub fn new(
        event_type: String,
        request_id: String,
        message_type: String,
        phase: String,
        content: String,
        outcome: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            event_type,
            request_id,
            message_type,
            phase,
            content,
            outcome,
            error_message: None,
            processing_time: None,
        }
    }

    /// Sets error message
    pub fn with_error(mut self, error: String) -> Self {
        self.error_message = Some(error);
        self
    }

    /// Sets processing time
    pub fn with_processing_time(mut self, time_ms: u64) -> Self {
        self.processing_time = Some(time_ms);
        self
    }

    /// Matches filter criteria
    pub fn matches_filter(&self, filter: &InteractionFilter) -> bool {
        if let Some(ref req_id) = filter.request_id {
            if self.request_id != *req_id {
                return false;
            }
        }

        if let Some(ref msg_type) = filter.message_type {
            if self.message_type != *msg_type {
                return false;
            }
        }

        if let Some(ref phase) = filter.phase {
            if self.phase != *phase {
                return false;
            }
        }

        if let Some(ref event_type) = filter.event_type {
            if self.event_type != *event_type {
                return false;
            }
        }

        if let Some(start_time) = filter.start_time {
            if self.timestamp < start_time {
                return false;
            }
        }

        if let Some(end_time) = filter.end_time {
            if self.timestamp > end_time {
                return false;
            }
        }

        true
    }
}

/// Filter for querying interactions
#[derive(Debug, Clone)]
pub struct InteractionFilter {
    pub request_id: Option<String>,
    pub message_type: Option<String>,
    pub phase: Option<String>,
    pub event_type: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
}

impl InteractionFilter {
    /// Creates a new filter
    pub fn new() -> Self {
        Self {
            request_id: None,
            message_type: None,
            phase: None,
            event_type: None,
            start_time: None,
            end_time: None,
        }
    }

    /// Sets request ID filter
    pub fn with_request_id(mut self, request_id: String) -> Self {
        self.request_id = Some(request_id);
        self
    }

    /// Sets message type filter
    pub fn with_message_type(mut self, message_type: String) -> Self {
        self.message_type = Some(message_type);
        self
    }

    /// Sets phase filter
    pub fn with_phase(mut self, phase: String) -> Self {
        self.phase = Some(phase);
        self
    }

    /// Sets event type filter
    pub fn with_event_type(mut self, event_type: String) -> Self {
        self.event_type = Some(event_type);
        self
    }

    /// Sets start time filter
    pub fn with_start_time(mut self, start_time: DateTime<Utc>) -> Self {
        self.start_time = Some(start_time);
        self
    }

    /// Sets end time filter
    pub fn with_end_time(mut self, end_time: DateTime<Utc>) -> Self {
        self.end_time = Some(end_time);
        self
    }
}

impl Default for InteractionFilter {
    fn default() -> Self {
        Self::new()
    }
}

/// Audit trail logger implementation with file-based persistence
pub struct AuditTrailLogger {
    log_path: PathBuf,
    max_log_size: u64, // 1GB in bytes
    buffer: Mutex<Vec<Interaction>>,
}

impl AuditTrailLogger {
    /// Creates a new audit trail logger
    pub fn new(log_path: impl AsRef<Path>) -> ProtocolResult<Self> {
        let path = log_path.as_ref().to_path_buf();

        // Create parent directories if they don't exist
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                ProtocolError::LoggingError(format!("Failed to create log directory: {}", e))
            })?;
        }

        Ok(Self {
            log_path: path,
            max_log_size: 1024 * 1024 * 1024, // 1GB
            buffer: Mutex::new(Vec::new()),
        })
    }

    /// Creates a logger with default path
    pub fn default_path() -> ProtocolResult<Self> {
        Self::new("logs/protocol_interactions.jsonl")
    }

    /// Writes an interaction to the log file
    fn write_interaction(&self, interaction: &Interaction) -> ProtocolResult<()> {
        // Check if log rotation is needed
        self.check_and_rotate_log()?;

        // Serialize interaction to JSON
        let json_line = serde_json::to_string(interaction).map_err(|e| {
            ProtocolError::LoggingError(format!("Failed to serialize interaction: {}", e))
        })?;

        // Append to log file
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
            .map_err(|e| ProtocolError::LoggingError(format!("Failed to open log file: {}", e)))?;

        writeln!(file, "{}", json_line).map_err(|e| {
            ProtocolError::LoggingError(format!("Failed to write to log file: {}", e))
        })?;

        Ok(())
    }

    /// Checks if log rotation is needed and performs it
    fn check_and_rotate_log(&self) -> ProtocolResult<()> {
        if !self.log_path.exists() {
            return Ok(());
        }

        let metadata = std::fs::metadata(&self.log_path).map_err(|e| {
            ProtocolError::LoggingError(format!("Failed to get log file metadata: {}", e))
        })?;

        if metadata.len() >= self.max_log_size {
            let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
            let rotated_path = self
                .log_path
                .with_file_name(format!("protocol_interactions_{}.jsonl", timestamp));

            std::fs::rename(&self.log_path, &rotated_path).map_err(|e| {
                ProtocolError::LoggingError(format!("Failed to rotate log file: {}", e))
            })?;
        }

        Ok(())
    }

    /// Reads all interactions from the log file
    fn read_all_interactions(&self) -> ProtocolResult<Vec<Interaction>> {
        if !self.log_path.exists() {
            return Ok(Vec::new());
        }

        let file = File::open(&self.log_path)
            .map_err(|e| ProtocolError::LoggingError(format!("Failed to open log file: {}", e)))?;

        let reader = BufReader::new(file);
        let mut interactions = Vec::new();

        for line in reader.lines() {
            let line = line.map_err(|e| {
                ProtocolError::LoggingError(format!("Failed to read log line: {}", e))
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let interaction: Interaction = serde_json::from_str(&line).map_err(|e| {
                ProtocolError::LoggingError(format!("Failed to deserialize interaction: {}", e))
            })?;

            interactions.push(interaction);
        }

        Ok(interactions)
    }
}

impl Default for AuditTrailLogger {
    fn default() -> Self {
        Self::default_path().unwrap_or_else(|_| {
            // Fallback to in-memory logger if file creation fails
            Self {
                log_path: PathBuf::from("logs/protocol_interactions.jsonl"),
                max_log_size: 1024 * 1024 * 1024,
                buffer: Mutex::new(Vec::new()),
            }
        })
    }
}

impl InteractionLogger for AuditTrailLogger {
    fn log_request(&self, message: &Message) -> ProtocolResult<()> {
        let interaction = Interaction::new(
            "request".to_string(),
            message.request_id().to_string(),
            message.message_type().to_string(),
            message.phase().to_string(),
            serde_json::to_string(&message.content).unwrap_or_else(|_| "{}".to_string()),
            "success".to_string(),
        )
        .with_processing_time(message.metadata.processing_time.unwrap_or(0));

        self.write_interaction(&interaction)?;

        // Also buffer in memory
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.push(interaction);
        }

        Ok(())
    }

    fn log_response(&self, message: &Message) -> ProtocolResult<()> {
        let interaction = Interaction::new(
            "response".to_string(),
            message.request_id().to_string(),
            message.message_type().to_string(),
            message.phase().to_string(),
            serde_json::to_string(&message.content).unwrap_or_else(|_| "{}".to_string()),
            "success".to_string(),
        )
        .with_processing_time(message.metadata.processing_time.unwrap_or(0));

        self.write_interaction(&interaction)?;

        // Also buffer in memory
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.push(interaction);
        }

        Ok(())
    }

    fn log_error(&self, request_id: &str, error: &str) -> ProtocolResult<()> {
        let interaction = Interaction::new(
            "error".to_string(),
            request_id.to_string(),
            "unknown".to_string(),
            "unknown".to_string(),
            "".to_string(),
            "error".to_string(),
        )
        .with_error(error.to_string());

        self.write_interaction(&interaction)?;

        // Also buffer in memory
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.push(interaction);
        }

        Ok(())
    }

    fn log_timeout(&self, request_id: &str) -> ProtocolResult<()> {
        let interaction = Interaction::new(
            "timeout".to_string(),
            request_id.to_string(),
            "unknown".to_string(),
            "unknown".to_string(),
            "".to_string(),
            "timeout".to_string(),
        );

        self.write_interaction(&interaction)?;

        // Also buffer in memory
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.push(interaction);
        }

        Ok(())
    }

    fn log_fallback(&self, request_id: &str, reason: &str) -> ProtocolResult<()> {
        let interaction = Interaction::new(
            "fallback".to_string(),
            request_id.to_string(),
            "unknown".to_string(),
            "unknown".to_string(),
            reason.to_string(),
            "fallback".to_string(),
        );

        self.write_interaction(&interaction)?;

        // Also buffer in memory
        if let Ok(mut buffer) = self.buffer.lock() {
            buffer.push(interaction);
        }

        Ok(())
    }

    fn query_interactions(&self, filter: &InteractionFilter) -> ProtocolResult<Vec<Interaction>> {
        // First try to read from file
        let mut interactions = self.read_all_interactions().unwrap_or_default();

        // Also include buffered interactions
        if let Ok(buffer) = self.buffer.lock() {
            interactions.extend(buffer.iter().cloned());
        }

        // Filter interactions
        let filtered: Vec<Interaction> = interactions
            .into_iter()
            .filter(|interaction| interaction.matches_filter(filter))
            .collect();

        Ok(filtered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::types::MessageMetadata;

    use tempfile::TempDir;

    #[test]
    fn test_interaction_creation() {
        let interaction = Interaction::new(
            "request".to_string(),
            "req-1".to_string(),
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "success".to_string(),
        );

        assert_eq!(interaction.event_type, "request");
        assert_eq!(interaction.request_id, "req-1");
        assert_eq!(interaction.message_type, "AnalysisRequest");
        assert_eq!(interaction.phase, "analysis");
        assert_eq!(interaction.outcome, "success");
        assert!(!interaction.id.is_empty());
    }

    #[test]
    fn test_interaction_with_error() {
        let interaction = Interaction::new(
            "error".to_string(),
            "req-1".to_string(),
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "error".to_string(),
        )
        .with_error("Test error".to_string());

        assert_eq!(interaction.error_message, Some("Test error".to_string()));
    }

    #[test]
    fn test_interaction_with_processing_time() {
        let interaction = Interaction::new(
            "response".to_string(),
            "req-1".to_string(),
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "success".to_string(),
        )
        .with_processing_time(150);

        assert_eq!(interaction.processing_time, Some(150));
    }

    #[test]
    fn test_interaction_filter_creation() {
        let filter = InteractionFilter::new();
        assert!(filter.request_id.is_none());
        assert!(filter.message_type.is_none());
    }

    #[test]
    fn test_interaction_filter_builder() {
        let filter = InteractionFilter::new()
            .with_request_id("req-1".to_string())
            .with_message_type("AnalysisRequest".to_string())
            .with_phase("analysis".to_string());

        assert_eq!(filter.request_id, Some("req-1".to_string()));
        assert_eq!(filter.message_type, Some("AnalysisRequest".to_string()));
        assert_eq!(filter.phase, Some("analysis".to_string()));
    }

    #[test]
    fn test_interaction_matches_filter() {
        let interaction = Interaction::new(
            "request".to_string(),
            "req-1".to_string(),
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "{}".to_string(),
            "success".to_string(),
        );

        let matching_filter = InteractionFilter::new().with_request_id("req-1".to_string());
        assert!(interaction.matches_filter(&matching_filter));

        let non_matching_filter = InteractionFilter::new().with_request_id("req-2".to_string());
        assert!(!interaction.matches_filter(&non_matching_filter));
    }

    #[test]
    fn test_audit_trail_logger_creation() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let _logger = AuditTrailLogger::new(&log_path).unwrap();
    }

    #[test]
    fn test_log_request() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        let result = logger.log_request(&message);
        assert!(result.is_ok());

        // Verify file was created
        assert!(log_path.exists());
    }

    #[test]
    fn test_log_response() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        let result = logger.log_response(&message);
        assert!(result.is_ok());
    }

    #[test]
    fn test_log_error() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let result = logger.log_error("req-1", "Test error");
        assert!(result.is_ok());
    }

    #[test]
    fn test_log_timeout() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let result = logger.log_timeout("req-1");
        assert!(result.is_ok());
    }

    #[test]
    fn test_log_fallback() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let result = logger.log_fallback("req-1", "AI unavailable");
        assert!(result.is_ok());
    }

    #[test]
    fn test_query_interactions_empty() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let filter = InteractionFilter::new();
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_query_interactions_with_filter() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_request_id("req-1".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].request_id, "req-1");
    }

    #[test]
    fn test_query_interactions_by_message_type() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_message_type("AnalysisRequest".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].message_type, "AnalysisRequest");
    }

    #[test]
    fn test_query_interactions_by_phase() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_phase("analysis".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].phase, "analysis");
    }

    #[test]
    fn test_query_interactions_by_event_type() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = AuditTrailLogger::new(&log_path).unwrap();

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        logger.log_request(&message).unwrap();

        let filter = InteractionFilter::new().with_event_type("request".to_string());
        let result = logger.query_interactions(&filter);
        assert!(result.is_ok());
        let interactions = result.unwrap();
        assert!(!interactions.is_empty());
        assert_eq!(interactions[0].event_type, "request");
    }
}
