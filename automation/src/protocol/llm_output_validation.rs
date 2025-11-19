//! LLM Output Validation Error Handling
//!
//! Provides validation failure detection, error logging, and fallback handling
//! for LLM-generated code that fails validation.

use crate::protocol::error::ProtocolResult;
use crate::protocol::logger::InteractionLogger;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Severity level of a validation issue
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationIssueSeverity {
    /// Critical error that prevents code from being used
    Error,
    /// Warning that should be reviewed
    Warning,
    /// Informational message
    Info,
}

impl std::fmt::Display for ValidationIssueSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationIssueSeverity::Error => write!(f, "Error"),
            ValidationIssueSeverity::Warning => write!(f, "Warning"),
            ValidationIssueSeverity::Info => write!(f, "Info"),
        }
    }
}

/// A single validation issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    /// Severity of the issue
    pub severity: ValidationIssueSeverity,

    /// Description of the issue
    pub description: String,

    /// Location of the issue (e.g., line number)
    pub location: Option<String>,

    /// Suggestion for fixing the issue
    pub suggestion: Option<String>,
}

impl ValidationIssue {
    /// Creates a new validation issue
    pub fn new(
        severity: ValidationIssueSeverity,
        description: String,
        location: Option<String>,
    ) -> Self {
        Self {
            severity,
            description,
            location,
            suggestion: None,
        }
    }

    /// Sets a suggestion for fixing the issue
    pub fn with_suggestion(mut self, suggestion: String) -> Self {
        self.suggestion = Some(suggestion);
        self
    }
}

/// Result of LLM output validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMOutputValidationResult {
    /// Whether the output is valid
    pub is_valid: bool,

    /// Issues found during validation
    pub issues: Vec<ValidationIssue>,

    /// Breaking changes detected
    pub breaking_changes: Vec<String>,

    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,

    /// Timestamp of validation
    pub timestamp: DateTime<Utc>,
}

impl LLMOutputValidationResult {
    /// Creates a new validation result
    pub fn new(is_valid: bool, confidence: f32) -> Self {
        Self {
            is_valid,
            issues: Vec::new(),
            breaking_changes: Vec::new(),
            confidence,
            timestamp: Utc::now(),
        }
    }

    /// Adds a validation issue
    pub fn add_issue(mut self, issue: ValidationIssue) -> Self {
        self.issues.push(issue);
        self
    }

    /// Adds a breaking change
    pub fn add_breaking_change(mut self, change: String) -> Self {
        self.breaking_changes.push(change);
        self
    }

    /// Gets the number of errors
    pub fn error_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == ValidationIssueSeverity::Error)
            .count()
    }

    /// Gets the number of warnings
    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == ValidationIssueSeverity::Warning)
            .count()
    }

    /// Gets a user-friendly error message
    pub fn error_message(&self) -> String {
        let mut message = String::new();

        if !self.is_valid {
            message.push_str("LLM output validation failed:\n\n");
        }

        if !self.issues.is_empty() {
            message.push_str("Issues found:\n");
            for (i, issue) in self.issues.iter().enumerate() {
                message.push_str(&format!(
                    "  {}. [{}] {}\n",
                    i + 1,
                    issue.severity,
                    issue.description
                ));

                if let Some(ref location) = issue.location {
                    message.push_str(&format!("     Location: {}\n", location));
                }

                if let Some(ref suggestion) = issue.suggestion {
                    message.push_str(&format!("     Suggestion: {}\n", suggestion));
                }
            }
        }

        if !self.breaking_changes.is_empty() {
            message.push_str("\nBreaking changes detected:\n");
            for (i, change) in self.breaking_changes.iter().enumerate() {
                message.push_str(&format!("  {}. {}\n", i + 1, change));
            }
        }

        message
    }
}

/// LLM Output Validation Error Handler
///
/// Handles validation failures by logging errors, detecting issues,
/// and managing fallback to original code.
pub struct LLMOutputValidationErrorHandler {
    logger: Option<Arc<dyn InteractionLogger>>,
}

impl LLMOutputValidationErrorHandler {
    /// Creates a new validation error handler
    pub fn new() -> Self {
        Self { logger: None }
    }

    /// Creates a handler with a logger
    pub fn with_logger(logger: Arc<dyn InteractionLogger>) -> Self {
        Self {
            logger: Some(logger),
        }
    }

    /// Handles a validation failure
    pub fn handle_validation_failure(
        &self,
        request_id: &str,
        result: &LLMOutputValidationResult,
    ) -> ProtocolResult<()> {
        // Log the validation failure
        if let Some(ref logger) = self.logger {
            let error_msg = format!(
                "LLM output validation failed: {} errors, {} warnings, {} breaking changes",
                result.error_count(),
                result.warning_count(),
                result.breaking_changes.len()
            );
            logger.log_error(request_id, &error_msg)?;
        }

        // Log fallback
        if let Some(ref logger) = self.logger {
            logger.log_fallback(
                request_id,
                "LLM output validation failed, falling back to original code",
            )?;
        }

        Ok(())
    }

    /// Validates LLM output and handles failures
    pub fn validate_and_handle(
        &self,
        request_id: &str,
        result: &LLMOutputValidationResult,
    ) -> ProtocolResult<bool> {
        if !result.is_valid {
            self.handle_validation_failure(request_id, result)?;
            return Ok(false);
        }

        Ok(true)
    }

    /// Creates a validation result for syntax error
    pub fn syntax_error(description: String, location: Option<String>) -> LLMOutputValidationResult {
        LLMOutputValidationResult::new(false, 0.0).add_issue(
            ValidationIssue::new(ValidationIssueSeverity::Error, description, location)
                .with_suggestion("Review the syntax and fix any errors".to_string()),
        )
    }

    /// Creates a validation result for breaking change
    pub fn breaking_change(
        description: String,
        suggestion: String,
    ) -> LLMOutputValidationResult {
        LLMOutputValidationResult::new(false, 0.5)
            .add_issue(
                ValidationIssue::new(
                    ValidationIssueSeverity::Error,
                    "Breaking change detected".to_string(),
                    None,
                )
                .with_suggestion(suggestion),
            )
            .add_breaking_change(description)
    }

    /// Creates a validation result for requirement violation
    pub fn requirement_violation(
        requirement: String,
        description: String,
    ) -> LLMOutputValidationResult {
        LLMOutputValidationResult::new(false, 0.3).add_issue(
            ValidationIssue::new(
                ValidationIssueSeverity::Error,
                format!("Requirement violation: {}", requirement),
                None,
            )
            .with_suggestion(format!("Ensure the code meets: {}", description)),
        )
    }

    /// Creates a validation result for warnings
    pub fn with_warnings(
        mut result: LLMOutputValidationResult,
        warnings: Vec<String>,
    ) -> LLMOutputValidationResult {
        for warning in warnings {
            result = result.add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Warning,
                warning,
                None,
            ));
        }
        result
    }
}

impl Default for LLMOutputValidationErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_issue_severity_display() {
        assert_eq!(ValidationIssueSeverity::Error.to_string(), "Error");
        assert_eq!(ValidationIssueSeverity::Warning.to_string(), "Warning");
        assert_eq!(ValidationIssueSeverity::Info.to_string(), "Info");
    }

    #[test]
    fn test_validation_issue_creation() {
        let issue = ValidationIssue::new(
            ValidationIssueSeverity::Error,
            "Syntax error".to_string(),
            Some("line 42".to_string()),
        );

        assert_eq!(issue.severity, ValidationIssueSeverity::Error);
        assert_eq!(issue.description, "Syntax error");
        assert_eq!(issue.location, Some("line 42".to_string()));
        assert!(issue.suggestion.is_none());
    }

    #[test]
    fn test_validation_issue_with_suggestion() {
        let issue = ValidationIssue::new(
            ValidationIssueSeverity::Error,
            "Syntax error".to_string(),
            Some("line 42".to_string()),
        )
        .with_suggestion("Fix the syntax".to_string());

        assert_eq!(issue.suggestion, Some("Fix the syntax".to_string()));
    }

    #[test]
    fn test_validation_result_creation() {
        let result = LLMOutputValidationResult::new(true, 0.95);
        assert!(result.is_valid);
        assert_eq!(result.confidence, 0.95);
        assert!(result.issues.is_empty());
        assert!(result.breaking_changes.is_empty());
    }

    #[test]
    fn test_validation_result_add_issue() {
        let issue = ValidationIssue::new(
            ValidationIssueSeverity::Error,
            "Syntax error".to_string(),
            None,
        );
        let result = LLMOutputValidationResult::new(false, 0.0).add_issue(issue);

        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].severity, ValidationIssueSeverity::Error);
    }

    #[test]
    fn test_validation_result_add_breaking_change() {
        let result = LLMOutputValidationResult::new(false, 0.5)
            .add_breaking_change("Function signature changed".to_string());

        assert_eq!(result.breaking_changes.len(), 1);
        assert_eq!(result.breaking_changes[0], "Function signature changed");
    }

    #[test]
    fn test_validation_result_error_count() {
        let result = LLMOutputValidationResult::new(false, 0.0)
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Error,
                "Error 1".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Error,
                "Error 2".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Warning,
                "Warning 1".to_string(),
                None,
            ));

        assert_eq!(result.error_count(), 2);
        assert_eq!(result.warning_count(), 1);
    }

    #[test]
    fn test_validation_result_error_message() {
        let result = LLMOutputValidationResult::new(false, 0.0)
            .add_issue(
                ValidationIssue::new(
                    ValidationIssueSeverity::Error,
                    "Syntax error".to_string(),
                    Some("line 42".to_string()),
                )
                .with_suggestion("Fix the syntax".to_string()),
            )
            .add_breaking_change("Function signature changed".to_string());

        let message = result.error_message();
        assert!(message.contains("validation failed"));
        assert!(message.contains("Syntax error"));
        assert!(message.contains("line 42"));
        assert!(message.contains("Fix the syntax"));
        assert!(message.contains("Function signature changed"));
    }

    #[test]
    fn test_validation_error_handler_creation() {
        let handler = LLMOutputValidationErrorHandler::new();
        assert!(handler.logger.is_none());
    }

    #[test]
    fn test_validation_error_handler_syntax_error() {
        let result = LLMOutputValidationErrorHandler::syntax_error(
            "Missing semicolon".to_string(),
            Some("line 10".to_string()),
        );

        assert!(!result.is_valid);
        assert_eq!(result.error_count(), 1);
        assert_eq!(result.issues[0].severity, ValidationIssueSeverity::Error);
    }

    #[test]
    fn test_validation_error_handler_breaking_change() {
        let result = LLMOutputValidationErrorHandler::breaking_change(
            "Function signature changed".to_string(),
            "Update callers to use new signature".to_string(),
        );

        assert!(!result.is_valid);
        assert_eq!(result.breaking_changes.len(), 1);
        assert_eq!(result.error_count(), 1);
    }

    #[test]
    fn test_validation_error_handler_requirement_violation() {
        let result = LLMOutputValidationErrorHandler::requirement_violation(
            "Performance requirement".to_string(),
            "Code must run in < 100ms".to_string(),
        );

        assert!(!result.is_valid);
        assert_eq!(result.error_count(), 1);
        assert!(result.issues[0].description.contains("Requirement violation"));
    }

    #[test]
    fn test_validation_error_handler_with_warnings() {
        let result = LLMOutputValidationResult::new(true, 0.85);
        let result_with_warnings = LLMOutputValidationErrorHandler::with_warnings(
            result,
            vec!["Warning 1".to_string(), "Warning 2".to_string()],
        );

        assert_eq!(result_with_warnings.warning_count(), 2);
    }

    #[test]
    fn test_validation_issue_severity_comparison() {
        let error = ValidationIssueSeverity::Error;
        let warning = ValidationIssueSeverity::Warning;
        let info = ValidationIssueSeverity::Info;

        assert_eq!(error, ValidationIssueSeverity::Error);
        assert_ne!(error, warning);
        assert_ne!(warning, info);
    }

    #[test]
    fn test_validation_result_multiple_issues() {
        let result = LLMOutputValidationResult::new(false, 0.0)
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Error,
                "Error 1".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Warning,
                "Warning 1".to_string(),
                None,
            ))
            .add_issue(ValidationIssue::new(
                ValidationIssueSeverity::Info,
                "Info 1".to_string(),
                None,
            ));

        assert_eq!(result.issues.len(), 3);
        assert_eq!(result.error_count(), 1);
        assert_eq!(result.warning_count(), 1);
    }
}
