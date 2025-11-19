//! Logging Progress Feedback implementation
//!
//! Provides structured logging of progress updates during LLM processing.

use crate::llm_integration::executor::RefinementResult;
use crate::llm_integration::feedback::{ProgressFeedback, RefinementStage};
use std::time::{SystemTime, UNIX_EPOCH};

/// Logging-based progress feedback implementation
///
/// Outputs progress updates as structured log entries with timestamps and stage information.
pub struct LogProgressFeedback {
    /// Logger name/prefix for log entries
    logger_name: String,
}

impl LogProgressFeedback {
    /// Create a new logging progress feedback handler
    ///
    /// # Arguments
    ///
    /// * `logger_name` - Name/prefix for log entries
    pub fn new(logger_name: String) -> Self {
        Self { logger_name }
    }

    /// Get the current timestamp as a string
    fn get_timestamp() -> String {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => {
                let secs = duration.as_secs();
                let millis = duration.subsec_millis();
                format!("{}.{:03}", secs, millis)
            }
            Err(_) => "unknown".to_string(),
        }
    }

    /// Get the log level for a stage
    fn get_log_level(stage: RefinementStage) -> &'static str {
        match stage {
            RefinementStage::Initializing => "INFO",
            RefinementStage::PreparingContext => "DEBUG",
            RefinementStage::SendingToLLM => "DEBUG",
            RefinementStage::ProcessingByLLM => "INFO",
            RefinementStage::ValidatingOutput => "DEBUG",
            RefinementStage::Complete => "INFO",
        }
    }

    /// Get the stage name
    fn get_stage_name(stage: RefinementStage) -> &'static str {
        match stage {
            RefinementStage::Initializing => "INITIALIZING",
            RefinementStage::PreparingContext => "PREPARING_CONTEXT",
            RefinementStage::SendingToLLM => "SENDING_TO_LLM",
            RefinementStage::ProcessingByLLM => "PROCESSING_BY_LLM",
            RefinementStage::ValidatingOutput => "VALIDATING_OUTPUT",
            RefinementStage::Complete => "COMPLETE",
        }
    }

    /// Format a log entry
    fn format_log_entry(
        logger_name: &str,
        level: &str,
        stage: &str,
        message: &str,
        timestamp: &str,
    ) -> String {
        format!(
            "[{}] {} [{}] {} - {}",
            timestamp, level, logger_name, stage, message
        )
    }
}

impl ProgressFeedback for LogProgressFeedback {
    fn report_progress(&self, stage: RefinementStage, message: &str) {
        let timestamp = Self::get_timestamp();
        let level = Self::get_log_level(stage);
        let stage_name = Self::get_stage_name(stage);
        let log_entry = Self::format_log_entry(&self.logger_name, level, stage_name, message, &timestamp);
        eprintln!("{}", log_entry);
    }

    fn report_completion(&self, result: &RefinementResult) {
        let timestamp = Self::get_timestamp();
        let stage_name = Self::get_stage_name(RefinementStage::Complete);

        if result.used_llm {
            let message = format!(
                "Refinement complete - confidence: {:.0}%, changes: {}",
                result.confidence * 100.0,
                result.changes_made.len()
            );
            let log_entry = Self::format_log_entry(&self.logger_name, "INFO", stage_name, &message, &timestamp);
            eprintln!("{}", log_entry);

            if !result.suggestions.is_empty() {
                for (i, suggestion) in result.suggestions.iter().enumerate() {
                    let message = format!("Suggestion {}: {}", i + 1, suggestion);
                    let log_entry =
                        Self::format_log_entry(&self.logger_name, "DEBUG", stage_name, &message, &timestamp);
                    eprintln!("{}", log_entry);
                }
            }

            if !result.changes_made.is_empty() {
                for (i, change) in result.changes_made.iter().enumerate() {
                    let message = format!("Change {}: {}", i + 1, change);
                    let log_entry =
                        Self::format_log_entry(&self.logger_name, "DEBUG", stage_name, &message, &timestamp);
                    eprintln!("{}", log_entry);
                }
            }
        } else {
            let reason = result
                .fallback_reason
                .as_ref()
                .map(|r| r.as_str())
                .unwrap_or("Unknown reason");
            let message = format!("Fallback to static generation: {}", reason);
            let log_entry = Self::format_log_entry(&self.logger_name, "WARN", stage_name, &message, &timestamp);
            eprintln!("{}", log_entry);
        }
    }

    fn report_error(&self, error: &str) {
        let timestamp = Self::get_timestamp();
        let message = format!("Error: {}", error);
        let log_entry = Self::format_log_entry(&self.logger_name, "ERROR", "ERROR", &message, &timestamp);
        eprintln!("{}", log_entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_feedback_creation() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        assert_eq!(feedback.logger_name, "test_logger");
    }

    #[test]
    fn test_get_log_level() {
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::Initializing), "INFO");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::PreparingContext), "DEBUG");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::SendingToLLM), "DEBUG");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::ProcessingByLLM), "INFO");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::ValidatingOutput), "DEBUG");
        assert_eq!(LogProgressFeedback::get_log_level(RefinementStage::Complete), "INFO");
    }

    #[test]
    fn test_get_stage_name() {
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::Initializing), "INITIALIZING");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::PreparingContext), "PREPARING_CONTEXT");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::SendingToLLM), "SENDING_TO_LLM");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::ProcessingByLLM), "PROCESSING_BY_LLM");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::ValidatingOutput), "VALIDATING_OUTPUT");
        assert_eq!(LogProgressFeedback::get_stage_name(RefinementStage::Complete), "COMPLETE");
    }

    #[test]
    fn test_format_log_entry() {
        let entry = LogProgressFeedback::format_log_entry(
            "test_logger",
            "INFO",
            "INITIALIZING",
            "Starting refinement",
            "1234567890.123",
        );
        assert!(entry.contains("test_logger"));
        assert!(entry.contains("INFO"));
        assert!(entry.contains("INITIALIZING"));
        assert!(entry.contains("Starting refinement"));
        assert!(entry.contains("1234567890.123"));
    }

    #[test]
    fn test_report_progress() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        // Should not panic
        feedback.report_progress(RefinementStage::Initializing, "Test message");
    }

    #[test]
    fn test_report_completion_with_llm() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: true,
            fallback_reason: None,
            confidence: 0.95,
            suggestions: vec!["Add documentation".to_string()],
            changes_made: vec!["Formatted code".to_string()],
        };
        // Should not panic
        feedback.report_completion(&result);
    }

    #[test]
    fn test_report_completion_with_fallback() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: false,
            fallback_reason: Some("LLM unavailable".to_string()),
            confidence: 0.8,
            suggestions: vec![],
            changes_made: vec![],
        };
        // Should not panic
        feedback.report_completion(&result);
    }

    #[test]
    fn test_report_error() {
        let feedback = LogProgressFeedback::new("test_logger".to_string());
        // Should not panic
        feedback.report_error("Test error");
    }

    #[test]
    fn test_timestamp_format() {
        let timestamp = LogProgressFeedback::get_timestamp();
        // Should contain a dot for milliseconds
        assert!(timestamp.contains(".") || timestamp == "unknown");
    }
}
