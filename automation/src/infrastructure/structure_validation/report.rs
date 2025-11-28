//! Validation report types and structures

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Severity level for a violation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViolationSeverity {
    /// Warning level violation
    Warning,
    /// Error level violation
    Error,
}

impl std::fmt::Display for ViolationSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Warning => write!(f, "warning"),
            Self::Error => write!(f, "error"),
        }
    }
}

/// A single validation violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    /// Type of violation
    pub violation_type: String,
    /// Severity level
    pub severity: ViolationSeverity,
    /// Human-readable message
    pub message: String,
    /// Location of the violation (file/directory path)
    pub location: Option<String>,
    /// Suggestion for fixing the violation
    pub suggestion: Option<String>,
}

impl Violation {
    /// Create a new violation
    pub fn new(
        violation_type: impl Into<String>,
        severity: ViolationSeverity,
        message: impl Into<String>,
    ) -> Self {
        Self {
            violation_type: violation_type.into(),
            severity,
            message: message.into(),
            location: None,
            suggestion: None,
        }
    }

    /// Set the location
    pub fn with_location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Set the suggestion
    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }
}

/// Validation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ValidationStatus {
    /// Validation passed
    Pass,
    /// Validation failed
    Fail,
}

impl std::fmt::Display for ValidationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pass => write!(f, "pass"),
            Self::Fail => write!(f, "fail"),
        }
    }
}

/// Result of a single validator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Name of the validator
    pub validator: String,
    /// Overall status
    pub status: ValidationStatus,
    /// List of violations found
    pub violations: Vec<Violation>,
    /// Timestamp when validation ran
    pub timestamp: String,
    /// Duration of validation in milliseconds
    pub duration_ms: u128,
}

impl ValidationResult {
    /// Create a new validation result
    pub fn new(validator: impl Into<String>) -> Self {
        Self {
            validator: validator.into(),
            status: ValidationStatus::Pass,
            violations: Vec::new(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            duration_ms: 0,
        }
    }

    /// Add a violation
    pub fn add_violation(&mut self, violation: Violation) {
        if violation.severity == ViolationSeverity::Error {
            self.status = ValidationStatus::Fail;
        }
        self.violations.push(violation);
    }

    /// Set the duration
    pub fn set_duration(&mut self, duration: Duration) {
        self.duration_ms = duration.as_millis();
    }

    /// Check if validation passed
    pub fn passed(&self) -> bool {
        self.status == ValidationStatus::Pass
    }

    /// Get the exit code for this result
    pub fn exit_code(&self) -> i32 {
        if self.passed() {
            0
        } else {
            1
        }
    }
}

/// Complete validation report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    /// Individual validation results
    pub results: Vec<ValidationResult>,
    /// Overall status
    pub overall_status: ValidationStatus,
    /// Total duration in milliseconds
    pub total_duration_ms: u128,
}

impl ValidationReport {
    /// Create a new validation report
    pub fn new() -> Self {
        Self {
            results: Vec::new(),
            overall_status: ValidationStatus::Pass,
            total_duration_ms: 0,
        }
    }

    /// Add a validation result
    pub fn add_result(&mut self, result: ValidationResult) {
        if result.status == ValidationStatus::Fail {
            self.overall_status = ValidationStatus::Fail;
        }
        self.total_duration_ms += result.duration_ms;
        self.results.push(result);
    }

    /// Check if all validations passed
    pub fn passed(&self) -> bool {
        self.overall_status == ValidationStatus::Pass
    }

    /// Get the exit code for this report
    /// 
    /// Exit codes:
    /// - 0: All validations passed
    /// - 1: Validation failed (violations found)
    /// - 2: Configuration error
    /// - 3: File system error
    /// - 4: Parse error
    pub fn exit_code(&self) -> i32 {
        if self.passed() {
            0
        } else {
            1
        }
    }

    /// Count total violations
    pub fn violation_count(&self) -> usize {
        self.results.iter().map(|r| r.violations.len()).sum()
    }

    /// Count error violations
    pub fn error_count(&self) -> usize {
        self.results
            .iter()
            .flat_map(|r| &r.violations)
            .filter(|v| v.severity == ViolationSeverity::Error)
            .count()
    }

    /// Count warning violations
    pub fn warning_count(&self) -> usize {
        self.results
            .iter()
            .flat_map(|r| &r.violations)
            .filter(|v| v.severity == ViolationSeverity::Warning)
            .count()
    }
}

impl Default for ValidationReport {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_violation_creation() {
        let violation = Violation::new("missing_file", ViolationSeverity::Error, "File not found")
            .with_location("./README.md")
            .with_suggestion("Create the file");

        assert_eq!(violation.violation_type, "missing_file");
        assert_eq!(violation.severity, ViolationSeverity::Error);
        assert_eq!(violation.message, "File not found");
        assert_eq!(violation.location, Some("./README.md".to_string()));
        assert_eq!(violation.suggestion, Some("Create the file".to_string()));
    }

    #[test]
    fn test_validation_result_status() {
        let mut result = ValidationResult::new("test_validator");
        assert_eq!(result.status, ValidationStatus::Pass);
        assert!(result.passed());

        let violation = Violation::new("error", ViolationSeverity::Error, "Test error");
        result.add_violation(violation);

        assert_eq!(result.status, ValidationStatus::Fail);
        assert!(!result.passed());
    }

    #[test]
    fn test_validation_report_aggregation() {
        let mut report = ValidationReport::new();

        let mut result1 = ValidationResult::new("validator1");
        result1.add_violation(Violation::new(
            "error",
            ViolationSeverity::Error,
            "Error 1",
        ));
        report.add_result(result1);

        let mut result2 = ValidationResult::new("validator2");
        result2.add_violation(Violation::new(
            "warning",
            ViolationSeverity::Warning,
            "Warning 1",
        ));
        report.add_result(result2);

        assert_eq!(report.overall_status, ValidationStatus::Fail);
        assert_eq!(report.violation_count(), 2);
        assert_eq!(report.error_count(), 1);
        assert_eq!(report.warning_count(), 1);
    }
}
