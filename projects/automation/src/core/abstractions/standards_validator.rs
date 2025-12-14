//! Standards validation abstraction
//!
//! Defines the trait-based abstraction for standards validation operations.
//! This allows high-level modules to depend on the abstraction rather than
//! concrete implementations.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Error type for standards validation operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardsValidatorError {
    /// Error message
    pub message: String,
    /// Error code for categorization
    pub code: String,
}

impl StandardsValidatorError {
    /// Create a new standards validator error
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    /// Create a validation error
    pub fn validation_failed(message: impl Into<String>) -> Self {
        Self::new("VALIDATION_FAILED", message)
    }

    /// Create a configuration error
    pub fn configuration_error(message: impl Into<String>) -> Self {
        Self::new("CONFIGURATION_ERROR", message)
    }

    /// Create a rule error
    pub fn rule_error(message: impl Into<String>) -> Self {
        Self::new("RULE_ERROR", message)
    }

    /// Create a parsing error
    pub fn parsing_error(message: impl Into<String>) -> Self {
        Self::new("PARSING_ERROR", message)
    }
}

impl std::fmt::Display for StandardsValidatorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for StandardsValidatorError {}

/// Result type for standards validation operations
pub type StandardsValidatorResult<T> = Result<T, StandardsValidatorError>;

/// Severity level for violations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViolationSeverity {
    /// Error - must be fixed
    Error,
    /// Warning - should be fixed
    Warning,
    /// Info - informational only
    Info,
}

/// Code location information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeLocation {
    /// File path
    pub file: String,
    /// Line number
    pub line: usize,
    /// Column number
    pub column: usize,
    /// Code context around the violation
    pub context: String,
}

impl CodeLocation {
    /// Create a new code location
    pub fn new(
        file: impl Into<String>,
        line: usize,
        column: usize,
        context: impl Into<String>,
    ) -> Self {
        Self {
            file: file.into(),
            line,
            column,
            context: context.into(),
        }
    }
}

/// Standard violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardViolation {
    /// Standard ID
    pub standard_id: String,
    /// Standard name
    pub standard_name: String,
    /// Rule ID
    pub rule_id: String,
    /// Rule name
    pub rule_name: String,
    /// Violation message
    pub message: String,
    /// Severity level
    pub severity: ViolationSeverity,
    /// Code location
    pub location: CodeLocation,
    /// Suggested fix (if available)
    pub suggested_fix: Option<String>,
}

/// Standard definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardDefinition {
    /// Standard ID
    pub id: String,
    /// Standard name
    pub name: String,
    /// Standard description
    pub description: String,
    /// Rules in this standard
    pub rules: Vec<StandardRuleDefinition>,
}

/// Standard rule definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardRuleDefinition {
    /// Rule ID
    pub id: String,
    /// Rule name
    pub name: String,
    /// Rule description
    pub description: String,
    /// Pattern to match (regex or other)
    pub pattern: String,
    /// Severity level
    pub severity: ViolationSeverity,
}

/// Validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether validation passed
    pub passed: bool,
    /// Violations found
    pub violations: Vec<StandardViolation>,
    /// Total violations
    pub total_violations: usize,
    /// Violations by severity
    pub violations_by_severity: HashMap<String, usize>,
}

/// Trait abstraction for standards validation operations
///
/// This trait defines the contract for standards validation, allowing high-level modules
/// to depend on this abstraction rather than concrete implementations.
///
/// # Example
///
/// ```ignore
/// use crate::core::abstractions::StandardsValidator;
/// use std::sync::Arc;
///
/// async fn validate_code(
///     validator: Arc<dyn StandardsValidator>,
///     code: &str,
/// ) -> Result<(), Box<dyn std::error::Error>> {
///     let result = validator.validate_code(code, "rust").await?;
///     if !result.passed {
///         println!("Found {} violations", result.total_violations);
///     }
///     Ok(())
/// }
/// ```
#[async_trait]
pub trait StandardsValidator: Send + Sync {
    /// Validate code against all standards
    ///
    /// Performs comprehensive validation of code against all configured standards.
    ///
    /// # Arguments
    ///
    /// * `code` - Code to validate
    /// * `language` - Programming language (e.g., "rust", "typescript", "python")
    /// * `file_path` - Path to the file being validated
    ///
    /// # Returns
    ///
    /// Returns `ValidationResult` containing all violations found.
    ///
    /// # Errors
    ///
    /// Returns `StandardsValidatorError` if:
    /// - Configuration is invalid
    /// - Code parsing fails
    /// - Pattern matching fails
    async fn validate_code(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> StandardsValidatorResult<ValidationResult>;

    /// Validate code against a specific standard
    ///
    /// Validates code against a single standard definition.
    ///
    /// # Arguments
    ///
    /// * `code` - Code to validate
    /// * `standard` - Standard definition to validate against
    /// * `file_path` - Path to the file being validated
    ///
    /// # Returns
    ///
    /// Returns a vector of violations found.
    ///
    /// # Errors
    ///
    /// Returns `StandardsValidatorError` if validation fails.
    async fn validate_against_standard(
        &self,
        code: &str,
        standard: &StandardDefinition,
        file_path: &str,
    ) -> StandardsValidatorResult<Vec<StandardViolation>>;

    /// Validate code against a specific rule
    ///
    /// Validates code against a single rule definition.
    ///
    /// # Arguments
    ///
    /// * `code` - Code to validate
    /// * `standard_id` - ID of the standard containing the rule
    /// * `standard_name` - Name of the standard
    /// * `rule` - Rule definition to validate against
    /// * `file_path` - Path to the file being validated
    ///
    /// # Returns
    ///
    /// Returns a vector of violations found.
    ///
    /// # Errors
    ///
    /// Returns `StandardsValidatorError` if validation fails.
    async fn validate_rule(
        &self,
        code: &str,
        standard_id: &str,
        standard_name: &str,
        rule: &StandardRuleDefinition,
        file_path: &str,
    ) -> StandardsValidatorResult<Vec<StandardViolation>>;

    /// Load standards configuration
    ///
    /// Loads and initializes standards configuration.
    ///
    /// # Arguments
    ///
    /// * `config_path` - Path to standards configuration
    ///
    /// # Errors
    ///
    /// Returns `StandardsValidatorError` if configuration loading fails.
    async fn load_standards(&self, config_path: &str) -> StandardsValidatorResult<()>;

    /// Get all loaded standards
    ///
    /// Returns a list of all currently loaded standards.
    fn get_standards(&self) -> Vec<StandardDefinition>;

    /// Reset validator state
    ///
    /// Clears any cached state from previous validations.
    async fn reset(&self) -> StandardsValidatorResult<()>;
}
