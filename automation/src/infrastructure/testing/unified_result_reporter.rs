//! Unified test result reporting module
//!
//! This module provides a unified interface for reporting results from all test types
//! (unit, integration, property-based, and benchmarks) in consistent formats.

use super::coverage::CoverageReport;
use super::property_test_executor::PropertyTestResults;
use crate::infrastructure::benchmarking::baseline::BenchmarkResult;
use crate::infrastructure::dependency_updates::test_executor::TestResult;
use serde_json::json;

/// Aggregated test results from all test types
#[derive(Debug, Clone)]
pub struct AggregatedTestResult {
    /// Unit test results
    pub unit_tests: Option<TestResult>,

    /// Integration test results
    pub integration_tests: Option<TestResult>,

    /// Property-based test results
    pub property_tests: Option<PropertyTestResults>,

    /// Benchmark results
    pub benchmarks: Option<Vec<BenchmarkResult>>,

    /// Overall exit code (0 = success, non-zero = failure)
    pub exit_code: i32,

    /// Total duration in milliseconds
    pub total_duration_ms: u64,
}

impl AggregatedTestResult {
    /// Creates a new empty aggregated result
    pub fn new() -> Self {
        Self {
            unit_tests: None,
            integration_tests: None,
            property_tests: None,
            benchmarks: None,
            exit_code: 0,
            total_duration_ms: 0,
        }
    }

    /// Sets unit test results
    pub fn with_unit_tests(mut self, result: TestResult) -> Self {
        self.unit_tests = Some(result);
        self
    }

    /// Sets integration test results
    pub fn with_integration_tests(mut self, result: TestResult) -> Self {
        self.integration_tests = Some(result);
        self
    }

    /// Sets property test results
    pub fn with_property_tests(mut self, result: PropertyTestResults) -> Self {
        self.property_tests = Some(result);
        self
    }

    /// Sets benchmark results
    pub fn with_benchmarks(mut self, results: Vec<BenchmarkResult>) -> Self {
        self.benchmarks = Some(results);
        self
    }

    /// Calculates overall exit code based on all test results
    pub fn calculate_exit_code(&mut self) -> i32 {
        let mut has_failures = false;

        // Check unit tests
        if let Some(ref tests) = self.unit_tests {
            if !tests.all_passed() {
                has_failures = true;
            }
        }

        // Check integration tests
        if let Some(ref tests) = self.integration_tests {
            if !tests.all_passed() {
                has_failures = true;
            }
        }

        // Check property tests
        if let Some(ref tests) = self.property_tests {
            if !tests.all_passed() {
                has_failures = true;
            }
        }

        self.exit_code = if has_failures { 1 } else { 0 };
        self.exit_code
    }

    /// Checks if all tests passed
    pub fn all_passed(&self) -> bool {
        let unit_passed = self.unit_tests.as_ref().is_none_or(|t| t.all_passed());
        let integration_passed = self
            .integration_tests
            .as_ref()
            .is_none_or(|t| t.all_passed());
        let property_passed = self.property_tests.as_ref().is_none_or(|t| t.all_passed());

        unit_passed && integration_passed && property_passed
    }

    /// Gets total number of tests executed
    pub fn total_tests(&self) -> usize {
        let mut total = 0;

        if let Some(ref tests) = self.unit_tests {
            total += tests.total_tests();
        }

        if let Some(ref tests) = self.integration_tests {
            total += tests.total_tests();
        }

        if let Some(ref tests) = self.property_tests {
            total += tests.total_properties();
        }

        total
    }

    /// Gets total number of failures
    pub fn total_failures(&self) -> usize {
        let mut total = 0;

        if let Some(ref tests) = self.unit_tests {
            total += tests.failed;
        }

        if let Some(ref tests) = self.integration_tests {
            total += tests.failed;
        }

        if let Some(ref tests) = self.property_tests {
            total += tests.failed_count;
        }

        total
    }
}

impl Default for AggregatedTestResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Unified test result reporter trait
pub trait UnifiedResultReporter {
    /// Formats aggregated results for console output
    fn format_console(&self, result: &AggregatedTestResult) -> String;

    /// Generates JSON report for CI/CD integration
    fn format_json(&self, result: &AggregatedTestResult) -> String;

    /// Gets exit code from aggregated results
    fn get_exit_code(&self, result: &AggregatedTestResult) -> i32;
}

/// Default unified result reporter implementation
pub struct DefaultUnifiedResultReporter;

impl DefaultUnifiedResultReporter {
    /// Creates a new default unified result reporter
    pub fn new() -> Self {
        Self
    }

    /// Formats a test summary line
    fn format_test_summary(passed: usize, failed: usize, skipped: usize) -> String {
        format!(
            "  Passed: {}, Failed: {}, Skipped: {}",
            passed, failed, skipped
        )
    }

    /// Formats coverage summary
    fn format_coverage_summary(coverage: &CoverageReport) -> String {
        format!(
            "  Line: {:.2}%, Branch: {:.2}%, Function: {:.2}%",
            coverage.line_coverage, coverage.branch_coverage, coverage.function_coverage
        )
    }
}

impl Default for DefaultUnifiedResultReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl UnifiedResultReporter for DefaultUnifiedResultReporter {
    fn format_console(&self, result: &AggregatedTestResult) -> String {
        let mut output = String::new();

        output.push_str("=== Test Automation Report ===\n\n");

        // Unit tests
        if let Some(ref tests) = result.unit_tests {
            output.push_str("Unit Tests:\n");
            output.push_str(&Self::format_test_summary(
                tests.passed,
                tests.failed,
                tests.skipped,
            ));
            output.push('\n');

            if let Some(ref coverage) = tests.coverage {
                output.push_str("Coverage:\n");
                output.push_str(&Self::format_coverage_summary(coverage));
                output.push('\n');
            }
            output.push('\n');
        }

        // Integration tests
        if let Some(ref tests) = result.integration_tests {
            output.push_str("Integration Tests:\n");
            output.push_str(&Self::format_test_summary(
                tests.passed,
                tests.failed,
                tests.skipped,
            ));
            output.push('\n');

            if let Some(ref coverage) = tests.coverage {
                output.push_str("Coverage:\n");
                output.push_str(&Self::format_coverage_summary(coverage));
                output.push('\n');
            }
            output.push('\n');
        }

        // Property tests
        if let Some(ref tests) = result.property_tests {
            output.push_str("Property-Based Tests:\n");
            output.push_str(&format!(
                "  Passed: {}, Failed: {}\n",
                tests.passed_count, tests.failed_count
            ));

            if !tests.get_failures().is_empty() {
                output.push_str("  Failures:\n");
                for failure in tests.get_failures() {
                    output.push_str(&format!("    - {}\n", failure.property_name));
                    if let Some(ref ce) = failure.counterexample {
                        output.push_str(&format!("      Counterexample: {}\n", ce));
                    }
                }
            }
            output.push('\n');
        }

        // Benchmarks
        if let Some(ref benchmarks) = result.benchmarks {
            output.push_str("Benchmarks:\n");
            output.push_str(&format!("  Total: {}\n", benchmarks.len()));
            output.push('\n');
        }

        // Summary
        output.push_str("=== Summary ===\n");
        output.push_str(&format!("Total Tests: {}\n", result.total_tests()));
        output.push_str(&format!("Total Failures: {}\n", result.total_failures()));
        output.push_str(&format!(
            "Status: {}\n",
            if result.all_passed() {
                "PASSED"
            } else {
                "FAILED"
            }
        ));
        output.push_str(&format!("Exit Code: {}\n", result.exit_code));

        output
    }

    fn format_json(&self, result: &AggregatedTestResult) -> String {
        let mut unit_tests_json = None;
        if let Some(ref tests) = result.unit_tests {
            unit_tests_json = Some(json!({
                "passed": tests.passed,
                "failed": tests.failed,
                "skipped": tests.skipped,
                "duration_ms": tests.duration_ms,
                "coverage": tests.coverage.as_ref().map(|c| json!({
                    "line": c.line_coverage,
                    "branch": c.branch_coverage,
                    "function": c.function_coverage,
                }))
            }));
        }

        let mut integration_tests_json = None;
        if let Some(ref tests) = result.integration_tests {
            integration_tests_json = Some(json!({
                "passed": tests.passed,
                "failed": tests.failed,
                "skipped": tests.skipped,
                "duration_ms": tests.duration_ms,
                "coverage": tests.coverage.as_ref().map(|c| json!({
                    "line": c.line_coverage,
                    "branch": c.branch_coverage,
                    "function": c.function_coverage,
                }))
            }));
        }

        let mut property_tests_json = None;
        if let Some(ref tests) = result.property_tests {
            property_tests_json = Some(json!({
                "passed": tests.passed_count,
                "failed": tests.failed_count,
                "total": tests.total_properties(),
            }));
        }

        let json_report = json!({
            "unit_tests": unit_tests_json,
            "integration_tests": integration_tests_json,
            "property_tests": property_tests_json,
            "total_tests": result.total_tests(),
            "total_failures": result.total_failures(),
            "all_passed": result.all_passed(),
            "exit_code": result.exit_code,
            "total_duration_ms": result.total_duration_ms,
        });

        serde_json::to_string_pretty(&json_report).unwrap_or_else(|_| "{}".to_string())
    }

    fn get_exit_code(&self, result: &AggregatedTestResult) -> i32 {
        result.exit_code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggregated_result_creation() {
        let result = AggregatedTestResult::new();
        assert_eq!(result.exit_code, 0);
        assert_eq!(result.total_duration_ms, 0);
        assert!(result.unit_tests.is_none());
        assert!(result.integration_tests.is_none());
        assert!(result.property_tests.is_none());
        assert!(result.benchmarks.is_none());
    }

    #[test]
    fn test_aggregated_result_builder() {
        let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
        let result = AggregatedTestResult::new().with_unit_tests(unit_result.clone());

        assert!(result.unit_tests.is_some());
        assert_eq!(result.unit_tests.unwrap().passed, 10);
    }

    #[test]
    fn test_aggregated_result_all_passed() {
        let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
        let result = AggregatedTestResult::new().with_unit_tests(unit_result);

        assert!(result.all_passed());
    }

    #[test]
    fn test_aggregated_result_has_failures() {
        let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());
        let result = AggregatedTestResult::new().with_unit_tests(unit_result);

        assert!(!result.all_passed());
    }

    #[test]
    fn test_aggregated_result_calculate_exit_code_success() {
        let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
        let mut result = AggregatedTestResult::new().with_unit_tests(unit_result);

        let exit_code = result.calculate_exit_code();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_aggregated_result_calculate_exit_code_failure() {
        let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());
        let mut result = AggregatedTestResult::new().with_unit_tests(unit_result);

        let exit_code = result.calculate_exit_code();
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_aggregated_result_total_tests() {
        let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
        let integration_result = TestResult::success(5, 0, 1000, "output".to_string());
        let result = AggregatedTestResult::new()
            .with_unit_tests(unit_result)
            .with_integration_tests(integration_result);

        assert_eq!(result.total_tests(), 15);
    }

    #[test]
    fn test_aggregated_result_total_failures() {
        let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());
        let integration_result = TestResult::failure(4, 1, 0, vec![], 1000, "output".to_string());
        let result = AggregatedTestResult::new()
            .with_unit_tests(unit_result)
            .with_integration_tests(integration_result);

        assert_eq!(result.total_failures(), 2);
    }

    #[test]
    fn test_default_unified_result_reporter_creation() {
        let _reporter = DefaultUnifiedResultReporter::new();
        let _reporter2 = DefaultUnifiedResultReporter::default();
    }

    #[test]
    fn test_format_console_empty_result() {
        let reporter = DefaultUnifiedResultReporter::new();
        let result = AggregatedTestResult::new();
        let output = reporter.format_console(&result);

        assert!(output.contains("Test Automation Report"));
        assert!(output.contains("Summary"));
        assert!(output.contains("Exit Code: 0"));
    }

    #[test]
    fn test_format_console_with_unit_tests() {
        let reporter = DefaultUnifiedResultReporter::new();
        let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
        let result = AggregatedTestResult::new().with_unit_tests(unit_result);
        let output = reporter.format_console(&result);

        assert!(output.contains("Unit Tests:"));
        assert!(output.contains("Passed: 10"));
    }

    #[test]
    fn test_format_json_empty_result() {
        let reporter = DefaultUnifiedResultReporter::new();
        let result = AggregatedTestResult::new();
        let json_output = reporter.format_json(&result);

        assert!(json_output.contains("unit_tests"));
        assert!(json_output.contains("exit_code"));
    }

    #[test]
    fn test_format_json_with_unit_tests() {
        let reporter = DefaultUnifiedResultReporter::new();
        let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
        let result = AggregatedTestResult::new().with_unit_tests(unit_result);
        let json_output = reporter.format_json(&result);

        assert!(json_output.contains("\"passed\": 10") || json_output.contains("\"passed\":10"));
    }

    #[test]
    fn test_get_exit_code() {
        let reporter = DefaultUnifiedResultReporter::new();
        let mut result = AggregatedTestResult::new();
        result.exit_code = 1;

        assert_eq!(reporter.get_exit_code(&result), 1);
    }

    #[test]
    fn test_format_test_summary() {
        let summary = DefaultUnifiedResultReporter::format_test_summary(10, 1, 2);
        assert!(summary.contains("Passed: 10"));
        assert!(summary.contains("Failed: 1"));
        assert!(summary.contains("Skipped: 2"));
    }
}
