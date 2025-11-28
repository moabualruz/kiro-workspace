//! Test executor for dependency updates
//!
//! This module provides functionality to execute the test suite after dependency
//! updates by running `cargo test --all` and capturing test results, failures,
//! and performance metrics.

use crate::infrastructure::dependency_updates::{Error, Result};
use crate::infrastructure::testing::coverage::CoverageReport;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

/// Result of test execution
#[derive(Debug, Clone)]
pub struct TestResult {
    /// Number of tests that passed
    pub passed: usize,

    /// Number of tests that failed
    pub failed: usize,

    /// Number of tests that were skipped
    pub skipped: usize,

    /// Test execution duration in milliseconds
    pub duration_ms: u64,

    /// Details of test failures
    pub failures: Vec<String>,

    /// Full test output
    pub output: String,

    /// Coverage report (optional)
    pub coverage: Option<CoverageReport>,
}

impl TestResult {
    /// Creates a new successful test result
    pub fn success(passed: usize, skipped: usize, duration_ms: u64, output: String) -> Self {
        Self {
            passed,
            failed: 0,
            skipped,
            duration_ms,
            failures: Vec::new(),
            output,
            coverage: None,
        }
    }

    /// Creates a new failed test result
    pub fn failure(
        passed: usize,
        failed: usize,
        skipped: usize,
        failures: Vec<String>,
        duration_ms: u64,
        output: String,
    ) -> Self {
        Self {
            passed,
            failed,
            skipped,
            duration_ms,
            failures,
            output,
            coverage: None,
        }
    }

    /// Creates a new test result with coverage data
    pub fn with_coverage(
        passed: usize,
        failed: usize,
        skipped: usize,
        failures: Vec<String>,
        duration_ms: u64,
        output: String,
        coverage: CoverageReport,
    ) -> Self {
        Self {
            passed,
            failed,
            skipped,
            duration_ms,
            failures,
            output,
            coverage: Some(coverage),
        }
    }

    /// Sets coverage data on the result
    pub fn set_coverage(&mut self, coverage: CoverageReport) {
        self.coverage = Some(coverage);
    }

    /// Gets coverage data if available
    pub fn get_coverage(&self) -> Option<&CoverageReport> {
        self.coverage.as_ref()
    }

    /// Checks if all tests passed
    pub fn all_passed(&self) -> bool {
        self.failed == 0
    }

    /// Gets the total number of tests
    pub fn total_tests(&self) -> usize {
        self.passed + self.failed + self.skipped
    }

    /// Adds a failure to the test result
    pub fn add_failure(&mut self, failure: String) {
        self.failures.push(failure);
    }
}

/// Trait for executing tests
pub trait TestExecutor {
    /// Executes the test suite for the project
    fn execute_tests(&self, project_dir: &Path) -> Result<TestResult>;
}

/// Default test executor implementation
pub struct DefaultTestExecutor;

impl DefaultTestExecutor {
    /// Creates a new default test executor
    pub fn new() -> Self {
        Self
    }

    /// Parses test output to extract test counts and failures
    pub fn parse_test_output(output: &str) -> (usize, usize, usize, Vec<String>) {
        let mut passed = 0;
        let mut failed = 0;
        let mut skipped = 0;
        let mut failures = Vec::new();

        for line in output.lines() {
            let line_lower = line.to_lowercase();

            // Parse test result summary line
            // Format: "test result: ok. X passed; Y failed; Z skipped; W measured; V filtered out"
            if line_lower.contains("test result:") {
                // Extract passed count
                if let Some(pos) = line_lower.find("passed") {
                    let before = &line[..pos];
                    if let Some(num_str) = before.split_whitespace().last() {
                        if let Ok(num) = num_str.parse::<usize>() {
                            passed = num;
                        }
                    }
                }

                // Extract failed count
                if let Some(pos) = line_lower.find("failed") {
                    let before = &line[..pos];
                    if let Some(num_str) = before.split_whitespace().last() {
                        if let Ok(num) = num_str.parse::<usize>() {
                            failed = num;
                        }
                    }
                }

                // Extract skipped count
                if let Some(pos) = line_lower.find("skipped") {
                    let before = &line[..pos];
                    if let Some(num_str) = before.split_whitespace().last() {
                        if let Ok(num) = num_str.parse::<usize>() {
                            skipped = num;
                        }
                    }
                }
            }

            // Capture test failures (but not the summary line)
            if !line_lower.contains("test result:")
                && ((line_lower.contains("test ") && line_lower.contains("failed"))
                    || (line_lower.contains("thread") && line_lower.contains("panicked")))
            {
                failures.push(line.to_string());
            }
        }

        (passed, failed, skipped, failures)
    }
}

impl Default for DefaultTestExecutor {
    fn default() -> Self {
        Self::new()
    }
}

impl TestExecutor for DefaultTestExecutor {
    fn execute_tests(&self, project_dir: &Path) -> Result<TestResult> {
        let start = Instant::now();

        // Execute cargo test --all
        let output = Command::new("cargo")
            .arg("test")
            .arg("--all")
            .current_dir(project_dir)
            .output()
            .map_err(|e| Error::TestFailure(format!("Failed to execute cargo test: {}", e)))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let full_output = format!("{}\n{}", stdout, stderr);

        let (passed, failed, skipped, failures) = Self::parse_test_output(&full_output);

        if output.status.success() {
            Ok(TestResult::success(
                passed,
                skipped,
                duration_ms,
                full_output,
            ))
        } else {
            Ok(TestResult::failure(
                passed,
                failed,
                skipped,
                failures,
                duration_ms,
                full_output,
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_result_success() {
        let result = TestResult::success(10, 0, 5000, "All tests passed".to_string());
        assert_eq!(result.passed, 10);
        assert_eq!(result.failed, 0);
        assert_eq!(result.skipped, 0);
        assert!(result.all_passed());
        assert_eq!(result.total_tests(), 10);
    }

    #[test]
    fn test_result_failure() {
        let failures = vec!["test_foo failed".to_string()];
        let result = TestResult::failure(
            9,
            1,
            0,
            failures.clone(),
            5000,
            "Some tests failed".to_string(),
        );
        assert_eq!(result.passed, 9);
        assert_eq!(result.failed, 1);
        assert_eq!(result.skipped, 0);
        assert!(!result.all_passed());
        assert_eq!(result.total_tests(), 10);
        assert_eq!(result.failures, failures);
    }

    #[test]
    fn test_result_with_skipped() {
        let result = TestResult::success(8, 2, 5000, "Tests completed".to_string());
        assert_eq!(result.passed, 8);
        assert_eq!(result.skipped, 2);
        assert_eq!(result.total_tests(), 10);
    }

    #[test]
    fn test_result_add_failure() {
        let mut result = TestResult::success(10, 0, 5000, "".to_string());
        result.add_failure("test_bar failed".to_string());
        assert_eq!(result.failures.len(), 1);
        assert_eq!(result.failures[0], "test_bar failed");
    }

    #[test]
    fn test_parse_test_output_success() {
        let output = r#"
running 10 tests

test test_one ... ok
test test_two ... ok
test test_three ... ok
test test_four ... ok
test test_five ... ok
test test_six ... ok
test test_seven ... ok
test test_eight ... ok
test test_nine ... ok
test test_ten ... ok

test result: ok. 10 passed; 0 failed; 0 skipped; 0 measured; 0 filtered out
"#;
        let (passed, failed, skipped, failures) = DefaultTestExecutor::parse_test_output(output);
        assert_eq!(passed, 10);
        assert_eq!(failed, 0);
        assert_eq!(skipped, 0);
        assert!(failures.is_empty());
    }

    #[test]
    fn test_parse_test_output_with_failures() {
        let output = r#"
running 10 tests

test test_one ... ok
test test_two ... FAILED
test test_three ... ok

failures:

---- test_two stdout ----
thread 'test_two' panicked at 'assertion failed'

test result: ok. 2 passed; 1 failed; 0 skipped; 0 measured; 0 filtered out
"#;
        let (passed, failed, skipped, failures) = DefaultTestExecutor::parse_test_output(output);
        assert_eq!(passed, 2);
        assert_eq!(failed, 1);
        assert_eq!(skipped, 0);
        assert!(!failures.is_empty());
    }

    #[test]
    fn test_parse_test_output_with_skipped() {
        let output = r#"
running 10 tests

test test_one ... ok
test test_two ... ignored
test test_three ... ok

test result: ok. 2 passed; 0 failed; 1 skipped; 0 measured; 0 filtered out
"#;
        let (passed, failed, skipped, _failures) = DefaultTestExecutor::parse_test_output(output);
        assert_eq!(passed, 2);
        assert_eq!(failed, 0);
        assert_eq!(skipped, 1);
    }

    #[test]
    fn test_parse_test_output_empty() {
        let output = "";
        let (passed, failed, skipped, failures) = DefaultTestExecutor::parse_test_output(output);
        assert_eq!(passed, 0);
        assert_eq!(failed, 0);
        assert_eq!(skipped, 0);
        assert!(failures.is_empty());
    }

    #[test]
    fn test_default_test_executor_creation() {
        let _executor = DefaultTestExecutor;
        let _executor2 = DefaultTestExecutor::new();
        // Just verify they can be created
    }

    #[test]
    fn test_result_total_tests() {
        let result = TestResult::success(5, 2, 1000, "".to_string());
        assert_eq!(result.total_tests(), 7);
    }

    #[test]
    fn test_result_all_passed_true() {
        let result = TestResult::success(10, 0, 5000, "".to_string());
        assert!(result.all_passed());
    }

    #[test]
    fn test_result_all_passed_false() {
        let result = TestResult::failure(9, 1, 0, vec![], 5000, "".to_string());
        assert!(!result.all_passed());
    }
}
