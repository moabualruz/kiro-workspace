//! Logging Progress Feedback implementation
//!
//! Provides structured logging of progress updates during LLM processing.

use crate::infrastructure::llm_integration::executor::RefinementResult;
use crate::infrastructure::llm_integration::feedback::{ProgressFeedback, RefinementStage};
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
        let log_entry =
            Self::format_log_entry(&self.logger_name, level, stage_name, message, &timestamp);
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
            let log_entry =
                Self::format_log_entry(&self.logger_name, "INFO", stage_name, &message, &timestamp);
            eprintln!("{}", log_entry);

            if !result.suggestions.is_empty() {
                for (i, suggestion) in result.suggestions.iter().enumerate() {
                    let message = format!("Suggestion {}: {}", i + 1, suggestion);
                    let log_entry = Self::format_log_entry(
                        &self.logger_name,
                        "DEBUG",
                        stage_name,
                        &message,
                        &timestamp,
                    );
                    eprintln!("{}", log_entry);
                }
            }

            if !result.changes_made.is_empty() {
                for (i, change) in result.changes_made.iter().enumerate() {
                    let message = format!("Change {}: {}", i + 1, change);
                    let log_entry = Self::format_log_entry(
                        &self.logger_name,
                        "DEBUG",
                        stage_name,
                        &message,
                        &timestamp,
                    );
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
            let log_entry =
                Self::format_log_entry(&self.logger_name, "WARN", stage_name, &message, &timestamp);
            eprintln!("{}", log_entry);
        }
    }

    fn report_error(&self, error: &str) {
        let timestamp = Self::get_timestamp();
        let message = format!("Error: {}", error);
        let log_entry =
            Self::format_log_entry(&self.logger_name, "ERROR", "ERROR", &message, &timestamp);
        eprintln!("{}", log_entry);
    }
}
