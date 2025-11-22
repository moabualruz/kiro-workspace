//! LLM Output Validation Error Handling
//!
//! Provides validation failure detection, error logging, and fallback handling
//! for LLM-generated code that fails validation.

use crate::infrastructure::protocol::error::ProtocolResult;
use crate::infrastructure::protocol::logger::InteractionLogger;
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

