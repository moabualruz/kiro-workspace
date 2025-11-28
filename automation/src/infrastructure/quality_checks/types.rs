//! Core data types for quality checks
//!
//! This module defines the fundamental types used throughout the quality checks system.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

/// Type of quality check
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CheckType {
    /// Formatting check using rustfmt
    Formatting,
    /// Linting check using clippy
    Linting,
    /// Compilation check using cargo check
    Compilation,
    /// Security audit using cargo audit
    Security,
}

impl fmt::Display for CheckType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckType::Formatting => write!(f, "Formatting"),
            CheckType::Linting => write!(f, "Linting"),
            CheckType::Compilation => write!(f, "Compilation"),
            CheckType::Security => write!(f, "Security"),
        }
    }
}

/// Status of a quality check
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckStatus {
    /// Check passed successfully
    Passed,
    /// Check failed with violations
    Failed,
    /// Check was skipped
    Skipped,
}

impl fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckStatus::Passed => write!(f, "Passed"),
            CheckStatus::Failed => write!(f, "Failed"),
            CheckStatus::Skipped => write!(f, "Skipped"),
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

/// A single violation found by a quality check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    /// File path where violation was found
    pub file: PathBuf,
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
    pub fn new(
        file: PathBuf,
        severity: Severity,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file,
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
        write!(f, "{}: {}", self.file.display(), self.message)?;
        if let Some(line) = self.line {
            write!(f, " (line {})", line)?;
            if let Some(col) = self.column {
                write!(f, ":{}", col)?;
            }
        }
        Ok(())
    }
}

/// Result of a single quality check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    /// Type of check that was run
    pub check_type: CheckType,
    /// Status of the check
    pub status: CheckStatus,
    /// Violations found by the check
    pub violations: Vec<Violation>,
    /// Time taken to run the check
    pub execution_time: Duration,
}

impl CheckResult {
    /// Create a new check result
    pub fn new(check_type: CheckType) -> Self {
        Self {
            check_type,
            status: CheckStatus::Passed,
            violations: Vec::new(),
            execution_time: Duration::ZERO,
        }
    }

    /// Mark check as passed
    pub fn passed(mut self, duration: Duration) -> Self {
        self.status = CheckStatus::Passed;
        self.execution_time = duration;
        self
    }

    /// Mark check as failed with violations
    pub fn failed(mut self, violations: Vec<Violation>, duration: Duration) -> Self {
        self.status = CheckStatus::Failed;
        self.violations = violations;
        self.execution_time = duration;
        self
    }

    /// Mark check as skipped
    pub fn skipped(mut self) -> Self {
        self.status = CheckStatus::Skipped;
        self
    }

    /// Check if result indicates success
    pub fn is_success(&self) -> bool {
        self.status == CheckStatus::Passed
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

/// Overall build status from all quality checks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BuildStatus {
    /// All checks passed
    Success {
        /// Number of checks that passed
        checks_passed: usize,
        /// Total execution time
        execution_time: Duration,
    },
    /// One or more checks failed
    Failed {
        /// Number of checks that failed
        checks_failed: usize,
        /// Total number of violations across all checks
        total_violations: usize,
        /// Total execution time
        execution_time: Duration,
    },
}

impl BuildStatus {
    /// Check if build status indicates success
    pub fn is_success(&self) -> bool {
        matches!(self, BuildStatus::Success { .. })
    }

    /// Check if build status indicates failure
    pub fn is_failed(&self) -> bool {
        matches!(self, BuildStatus::Failed { .. })
    }
}

impl fmt::Display for BuildStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildStatus::Success {
                checks_passed,
                execution_time,
            } => {
                write!(
                    f,
                    "Success: {} checks passed in {:.2}s",
                    checks_passed,
                    execution_time.as_secs_f64()
                )
            }
            BuildStatus::Failed {
                checks_failed,
                total_violations,
                execution_time,
            } => {
                write!(
                    f,
                    "Failed: {} checks failed with {} violations in {:.2}s",
                    checks_failed,
                    total_violations,
                    execution_time.as_secs_f64()
                )
            }
        }
    }
}

/// Complete result from running all quality checks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityCheckResult {
    /// Result from formatting check
    pub formatting: CheckResult,
    /// Result from linting check
    pub linting: CheckResult,
    /// Result from compilation check
    pub compilation: CheckResult,
    /// Result from security audit
    pub security: CheckResult,
    /// Overall build status
    pub overall_status: BuildStatus,
}

impl QualityCheckResult {
    /// Create a new quality check result
    pub fn new(
        formatting: CheckResult,
        linting: CheckResult,
        compilation: CheckResult,
        security: CheckResult,
    ) -> Self {

        // Calculate overall status
        let failed_checks = [&formatting, &linting, &compilation, &security]
            .iter()
            .filter(|r| r.status == CheckStatus::Failed)
            .count();

        let total_violations = [&formatting, &linting, &compilation, &security]
            .iter()
            .map(|r| r.violation_count())
            .sum();

        let total_time = formatting.execution_time
            + linting.execution_time
            + compilation.execution_time
            + security.execution_time;

        let overall_status = if failed_checks == 0 {
            BuildStatus::Success {
                checks_passed: 4 - failed_checks,
                execution_time: total_time,
            }
        } else {
            BuildStatus::Failed {
                checks_failed: failed_checks,
                total_violations,
                execution_time: total_time,
            }
        };

        Self {
            formatting,
            linting,
            compilation,
            security,
            overall_status,
        }
    }

    /// Get all check results
    pub fn all_checks(&self) -> [&CheckResult; 4] {
        [
            &self.formatting,
            &self.linting,
            &self.compilation,
            &self.security,
        ]
    }

    /// Get all violations across all checks
    pub fn all_violations(&self) -> Vec<&Violation> {
        self.all_checks()
            .iter()
            .flat_map(|r| &r.violations)
            .collect()
    }

    /// Check if all checks passed
    pub fn all_passed(&self) -> bool {
        self.overall_status.is_success()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_type_display() {
        assert_eq!(CheckType::Formatting.to_string(), "Formatting");
        assert_eq!(CheckType::Linting.to_string(), "Linting");
        assert_eq!(CheckType::Compilation.to_string(), "Compilation");
        assert_eq!(CheckType::Security.to_string(), "Security");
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
    fn test_check_result_success() {
        let result = CheckResult::new(CheckType::Formatting)
            .passed(Duration::from_secs(1));

        assert!(result.is_success());
        assert_eq!(result.violation_count(), 0);
    }

    #[test]
    fn test_check_result_failed() {
        let violations = vec![
            Violation::new(PathBuf::from("src/main.rs"), Severity::Error, "error 1"),
            Violation::new(PathBuf::from("src/lib.rs"), Severity::Warning, "warning 1"),
        ];

        let result = CheckResult::new(CheckType::Linting)
            .failed(violations, Duration::from_secs(2));

        assert!(!result.is_success());
        assert_eq!(result.violation_count(), 2);
        assert_eq!(result.violations_by_severity(Severity::Error).len(), 1);
        assert_eq!(result.violations_by_severity(Severity::Warning).len(), 1);
    }

    #[test]
    fn test_build_status_success() {
        let status = BuildStatus::Success {
            checks_passed: 4,
            execution_time: Duration::from_secs(5),
        };

        assert!(status.is_success());
        assert!(!status.is_failed());
    }

    #[test]
    fn test_build_status_failed() {
        let status = BuildStatus::Failed {
            checks_failed: 1,
            total_violations: 3,
            execution_time: Duration::from_secs(5),
        };

        assert!(!status.is_success());
        assert!(status.is_failed());
    }
}
