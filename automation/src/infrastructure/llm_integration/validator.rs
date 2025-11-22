//! Output Validator trait and types
//!
//! The OutputValidator trait defines the interface for validating LLM-refined code
//! against requirements and quality standards.

use async_trait::async_trait;
use crate::infrastructure::llm_integration::error::Result;

/// Severity level of a validation issue
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueSeverity {
    /// Critical error that prevents code from being used
    Error,
    /// Warning that should be reviewed
    Warning,
    /// Informational message
    Info,
}

/// A single validation issue
#[derive(Debug, Clone)]
pub struct ValidationIssue {
    /// Severity of the issue
    pub severity: IssueSeverity,
    /// Description of the issue
    pub description: String,
    /// Location of the issue (e.g., line number)
    pub location: Option<String>,
    /// Suggestion for fixing the issue
    pub suggestion: Option<String>,
}

/// Result of validating refined code
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// Whether the code is valid
    pub is_valid: bool,
    /// Issues found during validation
    pub issues: Vec<ValidationIssue>,
    /// Breaking changes detected
    pub breaking_changes: Vec<String>,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
}

/// Trait for validating LLM-refined code
///
/// The OutputValidator ensures that code refined by the LLM meets the original
/// requirements and quality standards. It checks for syntax errors, breaking changes,
/// and compliance with requirements.
#[async_trait]
pub trait OutputValidator: Send + Sync {
    /// Validate refined code against requirements
    ///
    /// This method performs comprehensive validation of the refined code, including:
    /// - Syntax validation
    /// - Requirement compliance checking
    /// - Breaking change detection
    ///
    /// # Arguments
    ///
    /// * `original` - The original generated code
    /// * `refined` - The LLM-refined code
    /// * `requirements` - The requirements the code must meet
    ///
    /// # Returns
    ///
    /// A ValidationResult containing validation status and any issues found.
    async fn validate(
        &self,
        original: &str,
        refined: &str,
        requirements: &[String],
    ) -> Result<ValidationResult>;

    /// Check the syntax validity of code
    ///
    /// This method validates that the code has correct syntax for its language.
    ///
    /// # Arguments
    ///
    /// * `code` - The code to validate
    ///
    /// # Returns
    ///
    /// Ok(()) if the code is syntactically valid, or an error if it's not.
    fn validate_syntax(&self, code: &str) -> Result<()>;

    /// Check for breaking changes between original and refined code
    ///
    /// This method detects changes that could break existing functionality,
    /// such as function signature changes or API contract violations.
    ///
    /// # Arguments
    ///
    /// * `original` - The original generated code
    /// * `refined` - The LLM-refined code
    ///
    /// # Returns
    ///
    /// A list of breaking changes detected, or an error if the check fails.
    fn check_breaking_changes(&self, original: &str, refined: &str) -> Result<Vec<String>>;
}

