//! Core data types for structure validation
//!
//! This module defines the fundamental types used throughout the structure validation system.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

/// Type of structure validator
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValidatorType {
    /// Workspace structure validation
    Workspace,
    /// Test file location validation
    TestFiles,
    /// Documentation verification
    Documentation,
    /// Import validation
    Imports,
}

impl fmt::Display for ValidatorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidatorType::Workspace => write!(f, "Workspace"),
            ValidatorType::TestFiles => write!(f, "Test Files"),
            ValidatorType::Documentation => write!(f, "Documentation"),
            ValidatorType::Imports => write!(f, "Imports"),
        }
    }
}

/// Status of a validation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationStatus {
    /// Validation passed successfully
    Passed,
    /// Validation failed with violations
    Failed,
    /// Validation was skipped
    Skipped,
}

impl fmt::Display for ValidationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationStatus::Passed => write!(f, "Passed"),
            ValidationStatus::Failed => write!(f, "Failed"),
            ValidationStatus::Skipped => write!(f, "Skipped"),
        }
    }
}

/// Severity level of a violation
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    /// Informational message
    Info,
    /// Warning that should be addressed
    Warning,
    /// Error that must be fixed
    Error,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Info => write!(f, "info"),
            Severity::Warning => write!(f, "warning"),
            Severity::Error => write!(f, "error"),
        }
    }
}

/// A single violation found by a validator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    /// File or directory path where violation was found
    pub location: PathBuf,
    /// Line number (1-indexed), if available
    pub line: Option<usize>,
    /// Column number (1-indexed), if available
    pub column: Option<usize>,
    /// Severity of the violation
    pub severity: Severity,
    /// Description of the violation
    pub message: String,
    /// Suggested fix or remediation
    pub suggestion: Option<String>,
}

impl Violation {
    /// Create a new violation
    pub fn new(location: PathBuf, severity: Severity, message: impl Into<String>) -> Self {
        Self {
            location,
            line: None,
            column: None,
            severity,
            message: message.into(),
            suggestion: None,
        }
    }

    /// Set line number
    pub fn with_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }

    /// Set column number
    pub fn with_column(mut self, column: usize) -> Self {
        self.column = Some(column);
        self
    }

    /// Set suggestion
    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.location.display(), self.message)?;
        if let Some(line) = self.line {
            write!(f, " (line {})", line)?;
            if let Some(col) = self.column {
                write!(f, ":{}", col)?;
            }
        }
        Ok(())
    }
}

/// Result of a single validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Type of validator that was run
    pub validator_type: ValidatorType,
    /// Status of the validation
    pub status: ValidationStatus,
    /// Violations found by the validator
    pub violations: Vec<Violation>,
    /// Time taken to run the validation
    pub execution_time: Duration,
}

impl ValidationResult {
    /// Create a new validation result
    pub fn new(validator_type: ValidatorType) -> Self {
        Self {
            validator_type,
            status: ValidationStatus::Passed,
            violations: Vec::new(),
            execution_time: Duration::ZERO,
        }
    }

    /// Mark validation as passed
    pub fn passed(mut self, duration: Duration) -> Self {
        self.status = ValidationStatus::Passed;
        self.execution_time = duration;
        self
    }

    /// Mark validation as failed with violations
    pub fn failed(mut self, violations: Vec<Violation>, duration: Duration) -> Self {
        self.status = ValidationStatus::Failed;
        self.violations = violations;
        self.execution_time = duration;
        self
    }

    /// Mark validation as skipped
    pub fn skipped(mut self) -> Self {
        self.status = ValidationStatus::Skipped;
        self
    }

    /// Check if result indicates success
    pub fn is_success(&self) -> bool {
        self.status == ValidationStatus::Passed
    }

    /// Get total number of violations
    pub fn violation_count(&self) -> usize {
        self.violations.len()
    }

    /// Get violations by severity
    pub fn violations_by_severity(&self, severity: Severity) -> Vec<&Violation> {
        self.violations
            .iter()
            .filter(|v| v.severity == severity)
            .collect()
    }
}

/// Overall validation status from all validators
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OverallStatus {
    /// All validations passed
    Success {
        /// Number of validators that passed
        validators_passed: usize,
        /// Total execution time
        execution_time: Duration,
    },
    /// One or more validations failed
    Failed {
        /// Number of validators that failed
        validators_failed: usize,
        /// Total number of violations across all validators
        total_violations: usize,
        /// Total execution time
        execution_time: Duration,
    },
}

impl OverallStatus {
    /// Check if status indicates success
    pub fn is_success(&self) -> bool {
        matches!(self, OverallStatus::Success { .. })
    }

    /// Check if status indicates failure
    pub fn is_failed(&self) -> bool {
        matches!(self, OverallStatus::Failed { .. })
    }
}

impl fmt::Display for OverallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OverallStatus::Success {
                validators_passed,
                execution_time,
            } => {
                write!(
                    f,
                    "Success: {} validators passed in {:.2}s",
                    validators_passed,
                    execution_time.as_secs_f64()
                )
            }
            OverallStatus::Failed {
                validators_failed,
                total_violations,
                execution_time,
            } => {
                write!(
                    f,
                    "Failed: {} validators failed with {} violations in {:.2}s",
                    validators_failed,
                    total_violations,
                    execution_time.as_secs_f64()
                )
            }
        }
    }
}

/// Complete result from running all structure validations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructureValidationResult {
    /// Result from workspace validator
    pub workspace: ValidationResult,
    /// Result from test file validator
    pub test_files: ValidationResult,
    /// Result from documentation validator
    pub documentation: ValidationResult,
    /// Result from import validator
    pub imports: ValidationResult,
    /// Overall validation status
    pub overall_status: OverallStatus,
}

impl StructureValidationResult {
    /// Create a new structure validation result
    pub fn new(
        workspace: ValidationResult,
        test_files: ValidationResult,
        documentation: ValidationResult,
        imports: ValidationResult,
    ) -> Self {
        // Calculate overall status
        let failed_validators = [&workspace, &test_files, &documentation, &imports]
            .iter()
            .filter(|r| r.status == ValidationStatus::Failed)
            .count();

        let total_violations = [&workspace, &test_files, &documentation, &imports]
            .iter()
            .map(|r| r.violation_count())
            .sum();

        let total_time = workspace.execution_time
            + test_files.execution_time
            + documentation.execution_time
            + imports.execution_time;

        let overall_status = if failed_validators == 0 {
            OverallStatus::Success {
                validators_passed: 4 - failed_validators,
                execution_time: total_time,
            }
        } else {
            OverallStatus::Failed {
                validators_failed: failed_validators,
                total_violations,
                execution_time: total_time,
            }
        };

        Self {
            workspace,
            test_files,
            documentation,
            imports,
            overall_status,
        }
    }

    /// Get all validation results
    pub fn all_validations(&self) -> [&ValidationResult; 4] {
        [
            &self.workspace,
            &self.test_files,
            &self.documentation,
            &self.imports,
        ]
    }

    /// Get all violations across all validators
    pub fn all_violations(&self) -> Vec<&Violation> {
        self.all_validations()
            .iter()
            .flat_map(|r| &r.violations)
            .collect()
    }

    /// Check if all validations passed
    pub fn all_passed(&self) -> bool {
        self.overall_status.is_success()
    }
}

/// Trait for structure validators
#[async_trait::async_trait]
pub trait StructureValidator: Send + Sync {
    /// Run the validation
    async fn validate(&self) -> crate::infrastructure::structure_validation::Result<ValidationResult>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validator_type_display() {
        assert_eq!(ValidatorType::Workspace.to_string(), "Workspace");
        assert_eq!(ValidatorType::TestFiles.to_string(), "Test Files");
        assert_eq!(ValidatorType::Documentation.to_string(), "Documentation");
        assert_eq!(ValidatorType::Imports.to_string(), "Imports");
    }

    #[test]
    fn test_violation_builder() {
        let violation = Violation::new(
            PathBuf::from("src/main.rs"),
            Severity::Error,
            "test error",
        )
        .with_line(42)
        .with_column(10)
        .with_suggestion("fix this");

        assert_eq!(violation.line, Some(42));
        assert_eq!(violation.column, Some(10));
        assert_eq!(violation.suggestion, Some("fix this".to_string()));
    }

    #[test]
    fn test_validation_result_success() {
        let result = ValidationResult::new(ValidatorType::Workspace)
            .passed(Duration::from_secs(1));

        assert!(result.is_success());
        assert_eq!(result.violation_count(), 0);
    }

    #[test]
    fn test_validation_result_failed() {
        let violations = vec![
            Violation::new(PathBuf::from("src/main.rs"), Severity::Error, "error 1"),
            Violation::new(PathBuf::from("src/lib.rs"), Severity::Warning, "warning 1"),
        ];

        let result = ValidationResult::new(ValidatorType::TestFiles)
            .failed(violations, Duration::from_secs(2));

        assert!(!result.is_success());
        assert_eq!(result.violation_count(), 2);
        assert_eq!(result.violations_by_severity(Severity::Error).len(), 1);
        assert_eq!(result.violations_by_severity(Severity::Warning).len(), 1);
    }

    #[test]
    fn test_overall_status_success() {
        let status = OverallStatus::Success {
            validators_passed: 4,
            execution_time: Duration::from_secs(5),
        };

        assert!(status.is_success());
        assert!(!status.is_failed());
    }

    #[test]
    fn test_overall_status_failed() {
        let status = OverallStatus::Failed {
            validators_failed: 1,
            total_violations: 3,
            execution_time: Duration::from_secs(5),
        };

        assert!(!status.is_success());
        assert!(status.is_failed());
    }
}
