//! Error Handling and Recovery
//!
//! Provides comprehensive error handling and recovery strategies for interactive workflows.

use super::errors::{ProgressError, PromptError, SummaryError, ValidationError};
use std::time::Duration;

/// Represents a recovery strategy for handling errors
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryStrategy {
    /// Retry the operation
    Retry,
    /// Skip the operation and continue
    Skip,
    /// Abort the entire workflow
    Abort,
    /// Prompt the user for action
    PromptUser,
}

/// Configuration for error handling and recovery
#[derive(Debug, Clone)]
pub struct ErrorHandlingConfig {
    /// Maximum number of retry attempts
    pub max_retries: usize,
    /// Delay between retry attempts
    pub retry_delay: Duration,
    /// Strategy for handling validation errors
    pub validation_error_strategy: RecoveryStrategy,
    /// Strategy for handling step failures
    pub step_failure_strategy: RecoveryStrategy,
    /// Strategy for handling timeout errors
    pub timeout_strategy: RecoveryStrategy,
    /// Whether to log errors
    pub log_errors: bool,
    /// Whether to show detailed error messages
    pub show_details: bool,
}

impl Default for ErrorHandlingConfig {
    fn default() -> Self {
        ErrorHandlingConfig {
            max_retries: 3,
            retry_delay: Duration::from_millis(500),
            validation_error_strategy: RecoveryStrategy::PromptUser,
            step_failure_strategy: RecoveryStrategy::PromptUser,
            timeout_strategy: RecoveryStrategy::Retry,
            log_errors: true,
            show_details: true,
        }
    }
}

impl ErrorHandlingConfig {
    /// Create a new error handling configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the maximum number of retries
    pub fn with_max_retries(mut self, max_retries: usize) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set the retry delay
    pub fn with_retry_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = delay;
        self
    }

    /// Set the validation error strategy
    pub fn with_validation_error_strategy(mut self, strategy: RecoveryStrategy) -> Self {
        self.validation_error_strategy = strategy;
        self
    }

    /// Set the step failure strategy
    pub fn with_step_failure_strategy(mut self, strategy: RecoveryStrategy) -> Self {
        self.step_failure_strategy = strategy;
        self
    }

    /// Set the timeout strategy
    pub fn with_timeout_strategy(mut self, strategy: RecoveryStrategy) -> Self {
        self.timeout_strategy = strategy;
        self
    }

    /// Enable or disable error logging
    pub fn with_logging(mut self, log_errors: bool) -> Self {
        self.log_errors = log_errors;
        self
    }

    /// Enable or disable detailed error messages
    pub fn with_details(mut self, show_details: bool) -> Self {
        self.show_details = show_details;
        self
    }
}

/// Handles errors and provides recovery options
pub struct ErrorHandler {
    config: ErrorHandlingConfig,
}

impl ErrorHandler {
    /// Create a new error handler with default configuration
    pub fn new() -> Self {
        ErrorHandler {
            config: ErrorHandlingConfig::default(),
        }
    }

    /// Create a new error handler with custom configuration
    pub fn with_config(config: ErrorHandlingConfig) -> Self {
        ErrorHandler { config }
    }

    /// Get the configuration
    pub fn config(&self) -> &ErrorHandlingConfig {
        &self.config
    }

    /// Handle a validation error
    pub fn handle_validation_error(&self, error: &ValidationError) -> RecoveryStrategy {
        if self.config.log_errors {
            eprintln!("Validation Error: {}", error);
        }

        if self.config.show_details {
            self.print_validation_error_details(error);
        }

        self.config.validation_error_strategy
    }

    /// Handle a prompt error
    pub fn handle_prompt_error(&self, error: &PromptError) -> RecoveryStrategy {
        if self.config.log_errors {
            eprintln!("Prompt Error: {}", error);
        }

        if self.config.show_details {
            self.print_prompt_error_details(error);
        }

        // Prompt errors typically require user intervention
        RecoveryStrategy::PromptUser
    }

    /// Handle a progress error
    pub fn handle_progress_error(&self, error: &ProgressError) -> RecoveryStrategy {
        if self.config.log_errors {
            eprintln!("Progress Error: {}", error);
        }

        if self.config.show_details {
            self.print_progress_error_details(error);
        }

        // Progress errors are typically fatal
        RecoveryStrategy::Abort
    }

    /// Handle a summary error
    pub fn handle_summary_error(&self, error: &SummaryError) -> RecoveryStrategy {
        if self.config.log_errors {
            eprintln!("Summary Error: {}", error);
        }

        if self.config.show_details {
            self.print_summary_error_details(error);
        }

        // Summary errors are typically fatal
        RecoveryStrategy::Abort
    }

    /// Handle a step failure
    pub fn handle_step_failure(&self, step_name: &str, error: &str) -> RecoveryStrategy {
        if self.config.log_errors {
            eprintln!("Step '{}' failed: {}", step_name, error);
        }

        if self.config.show_details {
            self.print_step_failure_details(step_name, error);
        }

        self.config.step_failure_strategy
    }

    /// Handle a timeout error
    pub fn handle_timeout(&self, step_name: &str, timeout: Duration) -> RecoveryStrategy {
        if self.config.log_errors {
            eprintln!(
                "Step '{}' timed out after {:?}",
                step_name, timeout
            );
        }

        if self.config.show_details {
            self.print_timeout_details(step_name, timeout);
        }

        self.config.timeout_strategy
    }

    /// Print detailed validation error information
    fn print_validation_error_details(&self, error: &ValidationError) {
        match error {
            ValidationError::InvalidType {
                field,
                expected,
                received,
            } => {
                eprintln!("  Field: {}", field);
                eprintln!("  Expected type: {}", expected);
                eprintln!("  Received: {}", received);
            }
            ValidationError::LengthConstraintViolation {
                field,
                min,
                max,
                actual,
            } => {
                eprintln!("  Field: {}", field);
                if let Some(m) = min {
                    eprintln!("  Minimum length: {}", m);
                }
                if let Some(m) = max {
                    eprintln!("  Maximum length: {}", m);
                }
                eprintln!("  Actual length: {}", actual);
            }
            ValidationError::PatternMismatch {
                field,
                pattern,
                value,
            } => {
                eprintln!("  Field: {}", field);
                eprintln!("  Pattern: {}", pattern);
                eprintln!("  Value: {}", value);
            }
            ValidationError::NotInAllowedValues {
                field,
                allowed,
                value,
            } => {
                eprintln!("  Field: {}", field);
                eprintln!("  Allowed values: {}", allowed.join(", "));
                eprintln!("  Value: {}", value);
            }
            ValidationError::RequiredFieldMissing(field) => {
                eprintln!("  Field: {}", field);
            }
            ValidationError::Custom { field, message } => {
                eprintln!("  Field: {}", field);
                eprintln!("  Message: {}", message);
            }
        }
    }

    /// Print detailed prompt error information
    fn print_prompt_error_details(&self, error: &PromptError) {
        match error {
            PromptError::InputReadFailed(msg) => {
                eprintln!("  Reason: {}", msg);
                eprintln!("  Suggestion: Check your input and try again");
            }
            PromptError::DisplayFailed(msg) => {
                eprintln!("  Reason: {}", msg);
                eprintln!("  Suggestion: Check terminal settings");
            }
            PromptError::UserCancelled => {
                eprintln!("  Reason: User cancelled the prompt");
                eprintln!("  Suggestion: Re-run the workflow to try again");
            }
            PromptError::InvalidConfiguration(msg) => {
                eprintln!("  Reason: {}", msg);
                eprintln!("  Suggestion: Check the workflow configuration");
            }
        }
    }

    /// Print detailed progress error information
    fn print_progress_error_details(&self, error: &ProgressError) {
        match error {
            ProgressError::StateUpdateFailed(msg) => {
                eprintln!("  Reason: {}", msg);
            }
            ProgressError::RenderFailed(msg) => {
                eprintln!("  Reason: {}", msg);
            }
            ProgressError::InvalidStateTransition { current, attempted } => {
                eprintln!("  Current state: {}", current);
                eprintln!("  Attempted transition: {}", attempted);
            }
            ProgressError::StepOutOfRange {
                total_steps,
                attempted_step,
            } => {
                eprintln!("  Total steps: {}", total_steps);
                eprintln!("  Attempted step: {}", attempted_step);
            }
        }
    }

    /// Print detailed summary error information
    fn print_summary_error_details(&self, error: &SummaryError) {
        match error {
            SummaryError::CollectionFailed(msg) => {
                eprintln!("  Reason: {}", msg);
            }
            SummaryError::FormatFailed(msg) => {
                eprintln!("  Reason: {}", msg);
            }
            SummaryError::NoResults => {
                eprintln!("  Reason: No workflow results to summarize");
            }
            SummaryError::InvalidState(msg) => {
                eprintln!("  Reason: {}", msg);
            }
        }
    }

    /// Print detailed step failure information
    fn print_step_failure_details(&self, step_name: &str, error: &str) {
        eprintln!("  Step: {}", step_name);
        eprintln!("  Error: {}", error);
        eprintln!("  Suggestions:");
        eprintln!("    1. Review the error message above");
        eprintln!("    2. Check your inputs and configuration");
        eprintln!("    3. Try running the workflow again");
    }

    /// Print detailed timeout information
    fn print_timeout_details(&self, step_name: &str, timeout: Duration) {
        eprintln!("  Step: {}", step_name);
        eprintln!("  Timeout: {:?}", timeout);
        eprintln!("  Suggestions:");
        eprintln!("    1. The step took longer than expected");
        eprintln!("    2. Check system resources (CPU, memory, disk)");
        eprintln!("    3. Try running the workflow again");
        eprintln!("    4. Consider increasing the timeout value");
    }

    /// Get a user-friendly error message
    pub fn get_error_message(&self, error: &str) -> String {
        format!("Error: {}", error)
    }

    /// Get recovery suggestions for a validation error
    pub fn get_validation_recovery_suggestions(error: &ValidationError) -> Vec<String> {
        match error {
            ValidationError::InvalidType { expected, .. } => {
                vec![
                    format!("Please provide a valid {} value", expected),
                    "Check the format requirements above".to_string(),
                ]
            }
            ValidationError::LengthConstraintViolation { min, max, .. } => {
                let mut suggestions = Vec::new();
                if let Some(m) = min {
                    suggestions.push(format!("Input must be at least {} characters", m));
                }
                if let Some(m) = max {
                    suggestions.push(format!("Input must be at most {} characters", m));
                }
                suggestions
            }
            ValidationError::PatternMismatch { pattern, .. } => {
                vec![
                    format!("Input must match the pattern: {}", pattern),
                    "Check the format requirements above".to_string(),
                ]
            }
            ValidationError::NotInAllowedValues { allowed, .. } => {
                vec![
                    format!("Please choose one of: {}", allowed.join(", ")),
                ]
            }
            ValidationError::RequiredFieldMissing(_) => {
                vec!["This field is required".to_string()]
            }
            ValidationError::Custom { message, .. } => {
                vec![message.clone()]
            }
        }
    }

    /// Get recovery suggestions for a step failure
    pub fn get_step_failure_recovery_suggestions(error: &str) -> Vec<String> {
        let mut suggestions = vec![
            "Review the error message above".to_string(),
            "Check your inputs and configuration".to_string(),
            "Try running the workflow again".to_string(),
        ];

        // Add specific suggestions based on error type (case-insensitive)
        let error_lower = error.to_lowercase();
        if error_lower.contains("timeout") {
            suggestions.push("The operation took too long. Try again or increase the timeout.".to_string());
        } else if error_lower.contains("connection") {
            suggestions.push("Check your network connection".to_string());
        } else if error_lower.contains("permission") {
            suggestions.push("Check file permissions and access rights".to_string());
        } else if error_lower.contains("not found") {
            suggestions.push("Verify that the required resource exists".to_string());
        }

        suggestions
    }
}

impl Default for ErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_handling_config_default() {
        let config = ErrorHandlingConfig::default();
        assert_eq!(config.max_retries, 3);
        assert_eq!(config.validation_error_strategy, RecoveryStrategy::PromptUser);
        assert_eq!(config.step_failure_strategy, RecoveryStrategy::PromptUser);
        assert_eq!(config.timeout_strategy, RecoveryStrategy::Retry);
    }

    #[test]
    fn test_error_handling_config_builder() {
        let config = ErrorHandlingConfig::new()
            .with_max_retries(5)
            .with_retry_delay(Duration::from_secs(1))
            .with_validation_error_strategy(RecoveryStrategy::Abort)
            .with_logging(false);

        assert_eq!(config.max_retries, 5);
        assert_eq!(config.retry_delay, Duration::from_secs(1));
        assert_eq!(config.validation_error_strategy, RecoveryStrategy::Abort);
        assert!(!config.log_errors);
    }

    #[test]
    fn test_error_handler_creation() {
        let handler = ErrorHandler::new();
        assert_eq!(handler.config().max_retries, 3);
    }

    #[test]
    fn test_error_handler_with_config() {
        let config = ErrorHandlingConfig::new().with_max_retries(5);
        let handler = ErrorHandler::with_config(config);
        assert_eq!(handler.config().max_retries, 5);
    }

    #[test]
    fn test_handle_validation_error() {
        let handler = ErrorHandler::new();
        let error = ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "text".to_string(),
        };

        let strategy = handler.handle_validation_error(&error);
        assert_eq!(strategy, RecoveryStrategy::PromptUser);
    }

    #[test]
    fn test_handle_step_failure() {
        let handler = ErrorHandler::new();
        let strategy = handler.handle_step_failure("step1", "Connection failed");
        assert_eq!(strategy, RecoveryStrategy::PromptUser);
    }

    #[test]
    fn test_handle_timeout() {
        let handler = ErrorHandler::new();
        let strategy = handler.handle_timeout("step1", Duration::from_secs(30));
        assert_eq!(strategy, RecoveryStrategy::Retry);
    }

    #[test]
    fn test_get_error_message() {
        let handler = ErrorHandler::new();
        let message = handler.get_error_message("Something went wrong");
        assert_eq!(message, "Error: Something went wrong");
    }

    #[test]
    fn test_get_validation_recovery_suggestions_invalid_type() {
        let error = ValidationError::InvalidType {
            field: "age".to_string(),
            expected: "number".to_string(),
            received: "text".to_string(),
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("number"));
    }

    #[test]
    fn test_get_validation_recovery_suggestions_length() {
        let error = ValidationError::LengthConstraintViolation {
            field: "name".to_string(),
            min: Some(3),
            max: Some(50),
            actual: 2,
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("3"));
    }

    #[test]
    fn test_get_validation_recovery_suggestions_pattern() {
        let error = ValidationError::PatternMismatch {
            field: "email".to_string(),
            pattern: "^[a-z]+@[a-z]+\\.[a-z]+$".to_string(),
            value: "invalid".to_string(),
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("pattern"));
    }

    #[test]
    fn test_get_validation_recovery_suggestions_allowed_values() {
        let error = ValidationError::NotInAllowedValues {
            field: "color".to_string(),
            allowed: vec!["red".to_string(), "green".to_string(), "blue".to_string()],
            value: "yellow".to_string(),
        };

        let suggestions = ErrorHandler::get_validation_recovery_suggestions(&error);
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("red"));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("Connection timeout");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("timeout")));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions_connection() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("Connection refused");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("network")));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions_permission() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("Permission denied");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("permission")));
    }

    #[test]
    fn test_get_step_failure_recovery_suggestions_not_found() {
        let suggestions = ErrorHandler::get_step_failure_recovery_suggestions("File not found");
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("resource")));
    }

    #[test]
    fn test_recovery_strategy_retry() {
        assert_eq!(RecoveryStrategy::Retry, RecoveryStrategy::Retry);
    }

    #[test]
    fn test_recovery_strategy_skip() {
        assert_eq!(RecoveryStrategy::Skip, RecoveryStrategy::Skip);
    }

    #[test]
    fn test_recovery_strategy_abort() {
        assert_eq!(RecoveryStrategy::Abort, RecoveryStrategy::Abort);
    }

    #[test]
    fn test_recovery_strategy_prompt_user() {
        assert_eq!(RecoveryStrategy::PromptUser, RecoveryStrategy::PromptUser);
    }
}

