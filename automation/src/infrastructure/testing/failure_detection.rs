//! Test failure detection and reporting module
//!
//! This module provides functionality to detect test failures, generate clear error messages,
//! and produce structured reports for CI/CD systems.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Test failure information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TestFailure {
    /// Name of the failed test
    pub test_name: String,
    /// Error message
    pub error_message: String,
    /// Stack trace (if available)
    pub stack_trace: Option<String>,
    /// Duration in milliseconds
    pub duration_ms: u64,
    /// Test type (unit, integration, property, benchmark)
    pub test_type: String,
}

impl TestFailure {
    /// Create a new test failure
    pub fn new(
        test_name: String,
        error_message: String,
        test_type: String,
        duration_ms: u64,
    ) -> Self {
        Self {
            test_name,
            error_message,
            stack_trace: None,
            duration_ms,
            test_type,
        }
    }

    /// Add stack trace to failure
    pub fn with_stack_trace(mut self, stack_trace: String) -> Self {
        self.stack_trace = Some(stack_trace);
        self
    }
}

impl fmt::Display for TestFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {} failed: {} ({}ms)",
            self.test_type, self.test_name, self.error_message, self.duration_ms
        )
    }
}

/// Test failure detection result
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FailureDetectionResult {
    /// All detected failures
    pub failures: Vec<TestFailure>,
    /// Total number of failures
    pub failure_count: usize,
    /// Whether any failures were detected
    pub has_failures: bool,
    /// Suggested exit code
    pub exit_code: i32,
}

impl FailureDetectionResult {
    /// Create a new failure detection result
    pub fn new(failures: Vec<TestFailure>) -> Self {
        let failure_count = failures.len();
        let has_failures = failure_count > 0;
        let exit_code = if has_failures { 1 } else { 0 };

        Self {
            failures,
            failure_count,
            has_failures,
            exit_code,
        }
    }

    /// Get failures by test type
    pub fn failures_by_type(&self, test_type: &str) -> Vec<&TestFailure> {
        self.failures
            .iter()
            .filter(|f| f.test_type == test_type)
            .collect()
    }

    /// Get unit test failures
    pub fn unit_test_failures(&self) -> Vec<&TestFailure> {
        self.failures_by_type("unit")
    }

    /// Get integration test failures
    pub fn integration_test_failures(&self) -> Vec<&TestFailure> {
        self.failures_by_type("integration")
    }

    /// Get property test failures
    pub fn property_test_failures(&self) -> Vec<&TestFailure> {
        self.failures_by_type("property")
    }

    /// Get benchmark failures
    pub fn benchmark_failures(&self) -> Vec<&TestFailure> {
        self.failures_by_type("benchmark")
    }
}

/// Test failure reporter
pub trait FailureReporter {
    /// Generate console report for failures
    fn format_console(&self, result: &FailureDetectionResult) -> String;

    /// Generate JSON report for failures
    fn format_json(&self, result: &FailureDetectionResult) -> String;

    /// Generate CI/CD report for failures
    fn format_cicd(&self, result: &FailureDetectionResult) -> String;

    /// Get exit code from result
    fn get_exit_code(&self, result: &FailureDetectionResult) -> i32;
}

/// Default failure reporter implementation
#[derive(Debug, Clone, Default)]
pub struct DefaultFailureReporter;

impl DefaultFailureReporter {
    /// Create a new default failure reporter
    pub fn new() -> Self {
        Self
    }

    /// Format a single failure for console output
    fn format_failure_console(failure: &TestFailure) -> String {
        let mut output = format!(
            "  ✗ [{}] {}\n    Error: {}\n    Duration: {}ms",
            failure.test_type, failure.test_name, failure.error_message, failure.duration_ms
        );

        if let Some(stack_trace) = &failure.stack_trace {
            output.push_str("\n    Stack Trace:\n");
            for line in stack_trace.lines() {
                output.push_str(&format!("      {}\n", line));
            }
        }

        output
    }

    /// Format failures by type
    fn format_failures_by_type(failures: &[&TestFailure], test_type: &str) -> String {
        if failures.is_empty() {
            return String::new();
        }

        let mut output = format!(
            "\n{} Test Failures ({}):\n",
            test_type.to_uppercase(),
            failures.len()
        );
        for failure in failures {
            output.push_str(&Self::format_failure_console(failure));
            output.push('\n');
        }
        output
    }
}

impl FailureReporter for DefaultFailureReporter {
    fn format_console(&self, result: &FailureDetectionResult) -> String {
        if !result.has_failures {
            return "✓ All tests passed!\n".to_string();
        }

        let mut output = format!(
            "✗ Test Failures Detected ({} total)\n",
            result.failure_count
        );

        // Group failures by type
        let unit_failures = result.unit_test_failures();
        let integration_failures = result.integration_test_failures();
        let property_failures = result.property_test_failures();
        let benchmark_failures = result.benchmark_failures();

        if !unit_failures.is_empty() {
            output.push_str(&Self::format_failures_by_type(&unit_failures, "unit"));
        }

        if !integration_failures.is_empty() {
            output.push_str(&Self::format_failures_by_type(
                &integration_failures,
                "integration",
            ));
        }

        if !property_failures.is_empty() {
            output.push_str(&Self::format_failures_by_type(
                &property_failures,
                "property",
            ));
        }

        if !benchmark_failures.is_empty() {
            output.push_str(&Self::format_failures_by_type(
                &benchmark_failures,
                "benchmark",
            ));
        }

        output.push_str(&format!("\nExit Code: {}\n", result.exit_code));
        output
    }

    fn format_json(&self, result: &FailureDetectionResult) -> String {
        match serde_json::to_string_pretty(result) {
            Ok(json) => json,
            Err(_) => "{}".to_string(),
        }
    }

    fn format_cicd(&self, result: &FailureDetectionResult) -> String {
        if !result.has_failures {
            return "::notice::All tests passed!".to_string();
        }

        let mut output = format!(
            "::error::Test failures detected: {} failures\n",
            result.failure_count
        );

        for failure in &result.failures {
            output.push_str(&format!(
                "::error file={},title={}::{}\n",
                failure.test_name, failure.test_type, failure.error_message
            ));
        }

        output
    }

    fn get_exit_code(&self, result: &FailureDetectionResult) -> i32 {
        result.exit_code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_test_failure_creation() {
        let failure = TestFailure::new(
            "test_name".to_string(),
            "error message".to_string(),
            "unit".to_string(),
            1000,
        );

        assert_eq!(failure.test_name, "test_name");
        assert_eq!(failure.error_message, "error message");
        assert_eq!(failure.test_type, "unit");
        assert_eq!(failure.duration_ms, 1000);
        assert!(failure.stack_trace.is_none());
    }

    #[test]
    fn test_test_failure_with_stack_trace() {
        let failure = TestFailure::new(
            "test_name".to_string(),
            "error message".to_string(),
            "unit".to_string(),
            1000,
        )
        .with_stack_trace("stack trace".to_string());

        assert_eq!(failure.stack_trace, Some("stack trace".to_string()));
    }

    #[test]
    fn test_failure_detection_result_no_failures() {
        let result = FailureDetectionResult::new(vec![]);

        assert!(!result.has_failures);
        assert_eq!(result.failure_count, 0);
        assert_eq!(result.exit_code, 0);
    }

    #[test]
    fn test_failure_detection_result_with_failures() {
        let failure = TestFailure::new(
            "test_name".to_string(),
            "error message".to_string(),
            "unit".to_string(),
            1000,
        );

        let result = FailureDetectionResult::new(vec![failure]);

        assert!(result.has_failures);
        assert_eq!(result.failure_count, 1);
        assert_eq!(result.exit_code, 1);
    }

    #[test]
    fn test_failure_detection_result_failures_by_type() {
        let unit_failure = TestFailure::new(
            "unit_test".to_string(),
            "error".to_string(),
            "unit".to_string(),
            1000,
        );

        let integration_failure = TestFailure::new(
            "integration_test".to_string(),
            "error".to_string(),
            "integration".to_string(),
            2000,
        );

        let result = FailureDetectionResult::new(vec![unit_failure, integration_failure]);

        assert_eq!(result.unit_test_failures().len(), 1);
        assert_eq!(result.integration_test_failures().len(), 1);
        assert_eq!(result.property_test_failures().len(), 0);
    }

    #[test]
    fn test_default_failure_reporter_creation() {
        let _reporter = DefaultFailureReporter::new();
        let _reporter2 = DefaultFailureReporter::default();
    }

    #[test]
    fn test_format_console_no_failures() {
        let reporter = DefaultFailureReporter::new();
        let result = FailureDetectionResult::new(vec![]);
        let output = reporter.format_console(&result);

        assert!(output.contains("All tests passed"));
    }

    #[test]
    fn test_format_console_with_failures() {
        let reporter = DefaultFailureReporter::new();
        let failure = TestFailure::new(
            "test_name".to_string(),
            "error message".to_string(),
            "unit".to_string(),
            1000,
        );

        let result = FailureDetectionResult::new(vec![failure]);
        let output = reporter.format_console(&result);

        assert!(output.contains("Test Failures Detected"));
        assert!(output.contains("test_name"));
        assert!(output.contains("error message"));
    }

    #[test]
    fn test_format_json() {
        let reporter = DefaultFailureReporter::new();
        let failure = TestFailure::new(
            "test_name".to_string(),
            "error message".to_string(),
            "unit".to_string(),
            1000,
        );

        let result = FailureDetectionResult::new(vec![failure]);
        let json = reporter.format_json(&result);

        assert!(json.contains("test_name"));
        assert!(json.contains("error_message"));
    }

    #[test]
    fn test_format_cicd() {
        let reporter = DefaultFailureReporter::new();
        let failure = TestFailure::new(
            "test_name".to_string(),
            "error message".to_string(),
            "unit".to_string(),
            1000,
        );

        let result = FailureDetectionResult::new(vec![failure]);
        let cicd_output = reporter.format_cicd(&result);

        assert!(cicd_output.contains("::error"));
    }

    #[test]
    fn test_get_exit_code() {
        let reporter = DefaultFailureReporter::new();
        let result = FailureDetectionResult::new(vec![]);

        assert_eq!(reporter.get_exit_code(&result), 0);

        let failure = TestFailure::new(
            "test_name".to_string(),
            "error message".to_string(),
            "unit".to_string(),
            1000,
        );

        let result_with_failure = FailureDetectionResult::new(vec![failure]);
        assert_eq!(reporter.get_exit_code(&result_with_failure), 1);
    }
}
