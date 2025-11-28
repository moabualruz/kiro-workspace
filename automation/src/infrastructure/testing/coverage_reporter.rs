//! Coverage reporting module
//!
//! This module provides functionality to format and report coverage data
//! in various formats (console, JSON, etc.)

use super::coverage::{CoverageReport, FileCoverage};
use serde_json::json;
use std::collections::HashMap;

/// Coverage threshold configuration
#[derive(Debug, Clone)]
pub struct CoverageThresholds {
    /// Minimum line coverage percentage required
    pub line_coverage: f64,

    /// Minimum branch coverage percentage required
    pub branch_coverage: f64,

    /// Minimum function coverage percentage required
    pub function_coverage: f64,
}

impl CoverageThresholds {
    /// Creates new coverage thresholds
    pub fn new(line_coverage: f64, branch_coverage: f64, function_coverage: f64) -> Self {
        Self {
            line_coverage,
            branch_coverage,
            function_coverage,
        }
    }

    /// Default thresholds (80% for all metrics)
    pub fn default_thresholds() -> Self {
        Self {
            line_coverage: 80.0,
            branch_coverage: 80.0,
            function_coverage: 80.0,
        }
    }

    /// Validates that thresholds are in valid range
    pub fn is_valid(&self) -> bool {
        self.line_coverage >= 0.0
            && self.line_coverage <= 100.0
            && self.branch_coverage >= 0.0
            && self.branch_coverage <= 100.0
            && self.function_coverage >= 0.0
            && self.function_coverage <= 100.0
    }
}

/// Threshold validation result
#[derive(Debug, Clone)]
pub struct ThresholdValidationResult {
    /// Whether all thresholds were met
    pub passed: bool,

    /// Line coverage threshold met
    pub line_coverage_met: bool,

    /// Branch coverage threshold met
    pub branch_coverage_met: bool,

    /// Function coverage threshold met
    pub function_coverage_met: bool,

    /// Failures (if any)
    pub failures: Vec<String>,
}

impl ThresholdValidationResult {
    /// Creates a new validation result
    pub fn new(
        line_coverage_met: bool,
        branch_coverage_met: bool,
        function_coverage_met: bool,
    ) -> Self {
        let passed = line_coverage_met && branch_coverage_met && function_coverage_met;
        let mut failures = Vec::new();

        if !line_coverage_met {
            failures.push("Line coverage threshold not met".to_string());
        }
        if !branch_coverage_met {
            failures.push("Branch coverage threshold not met".to_string());
        }
        if !function_coverage_met {
            failures.push("Function coverage threshold not met".to_string());
        }

        Self {
            passed,
            line_coverage_met,
            branch_coverage_met,
            function_coverage_met,
            failures,
        }
    }
}

/// Coverage reporter trait
pub trait CoverageReporter {
    /// Formats coverage report for console output
    fn format_console(&self, report: &CoverageReport) -> String;

    /// Generates JSON coverage report
    fn format_json(&self, report: &CoverageReport) -> String;

    /// Validates coverage against thresholds
    fn validate_thresholds(
        &self,
        report: &CoverageReport,
        thresholds: &CoverageThresholds,
    ) -> ThresholdValidationResult;
}

/// Default coverage reporter implementation
pub struct DefaultCoverageReporter;

impl DefaultCoverageReporter {
    /// Creates a new default coverage reporter
    pub fn new() -> Self {
        Self
    }

    /// Formats a percentage value with color coding
    fn format_percentage(value: f64) -> String {
        if value >= 80.0 {
            format!("{:.2}%", value)
        } else if value >= 60.0 {
            format!("{:.2}%", value)
        } else {
            format!("{:.2}%", value)
        }
    }
}

impl Default for DefaultCoverageReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl CoverageReporter for DefaultCoverageReporter {
    fn format_console(&self, report: &CoverageReport) -> String {
        let mut output = String::new();

        output.push_str("=== Coverage Report ===\n");
        output.push_str(&format!(
            "Line Coverage:     {}\n",
            Self::format_percentage(report.line_coverage)
        ));
        output.push_str(&format!(
            "Branch Coverage:   {}\n",
            Self::format_percentage(report.branch_coverage)
        ));
        output.push_str(&format!(
            "Function Coverage: {}\n",
            Self::format_percentage(report.function_coverage)
        ));

        if !report.files.is_empty() {
            output.push_str("\n=== Coverage by File ===\n");
            for (path, coverage) in &report.files {
                output.push_str(&format!(
                    "{}: Line {}, Branch {}, Function {}\n",
                    path,
                    Self::format_percentage(coverage.line_coverage),
                    Self::format_percentage(coverage.branch_coverage),
                    Self::format_percentage(coverage.function_coverage)
                ));
            }
        }

        let uncovered_lines = report.get_uncovered_lines();
        if !uncovered_lines.is_empty() {
            output.push_str("\n=== Uncovered Lines ===\n");
            for (path, lines) in uncovered_lines {
                output.push_str(&format!("{}: {:?}\n", path, lines));
            }
        }

        let uncovered_branches = report.get_uncovered_branches();
        if !uncovered_branches.is_empty() {
            output.push_str("\n=== Uncovered Branches ===\n");
            for (path, branches) in uncovered_branches {
                output.push_str(&format!("{}: {:?}\n", path, branches));
            }
        }

        output
    }

    fn format_json(&self, report: &CoverageReport) -> String {
        let mut files_json = HashMap::new();

        for (path, coverage) in &report.files {
            files_json.insert(
                path.clone(),
                json!({
                    "line_coverage": coverage.line_coverage,
                    "branch_coverage": coverage.branch_coverage,
                    "function_coverage": coverage.function_coverage,
                    "uncovered_lines": coverage.uncovered_lines,
                    "uncovered_branches": coverage.uncovered_branches,
                }),
            );
        }

        let json_report = json!({
            "line_coverage": report.line_coverage,
            "branch_coverage": report.branch_coverage,
            "function_coverage": report.function_coverage,
            "total_lines": report.total_lines,
            "covered_lines": report.covered_lines,
            "total_branches": report.total_branches,
            "covered_branches": report.covered_branches,
            "total_functions": report.total_functions,
            "covered_functions": report.covered_functions,
            "files": files_json,
        });

        serde_json::to_string_pretty(&json_report).unwrap_or_else(|_| "{}".to_string())
    }

    fn validate_thresholds(
        &self,
        report: &CoverageReport,
        thresholds: &CoverageThresholds,
    ) -> ThresholdValidationResult {
        let line_coverage_met = report.line_coverage >= thresholds.line_coverage;
        let branch_coverage_met = report.branch_coverage >= thresholds.branch_coverage;
        let function_coverage_met = report.function_coverage >= thresholds.function_coverage;

        ThresholdValidationResult::new(line_coverage_met, branch_coverage_met, function_coverage_met)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coverage_thresholds_creation() {
        let thresholds = CoverageThresholds::new(80.0, 75.0, 85.0);
        assert_eq!(thresholds.line_coverage, 80.0);
        assert_eq!(thresholds.branch_coverage, 75.0);
        assert_eq!(thresholds.function_coverage, 85.0);
        assert!(thresholds.is_valid());
    }

    #[test]
    fn test_coverage_thresholds_default() {
        let thresholds = CoverageThresholds::default_thresholds();
        assert_eq!(thresholds.line_coverage, 80.0);
        assert_eq!(thresholds.branch_coverage, 80.0);
        assert_eq!(thresholds.function_coverage, 80.0);
    }

    #[test]
    fn test_coverage_thresholds_invalid_high() {
        let thresholds = CoverageThresholds::new(105.0, 75.0, 85.0);
        assert!(!thresholds.is_valid());
    }

    #[test]
    fn test_coverage_thresholds_invalid_negative() {
        let thresholds = CoverageThresholds::new(-5.0, 75.0, 85.0);
        assert!(!thresholds.is_valid());
    }

    #[test]
    fn test_threshold_validation_result_all_passed() {
        let result = ThresholdValidationResult::new(true, true, true);
        assert!(result.passed);
        assert!(result.failures.is_empty());
    }

    #[test]
    fn test_threshold_validation_result_line_failed() {
        let result = ThresholdValidationResult::new(false, true, true);
        assert!(!result.passed);
        assert_eq!(result.failures.len(), 1);
        assert!(result.failures[0].contains("Line coverage"));
    }

    #[test]
    fn test_threshold_validation_result_all_failed() {
        let result = ThresholdValidationResult::new(false, false, false);
        assert!(!result.passed);
        assert_eq!(result.failures.len(), 3);
    }

    #[test]
    fn test_format_percentage() {
        assert_eq!(DefaultCoverageReporter::format_percentage(85.5), "85.50%");
        assert_eq!(DefaultCoverageReporter::format_percentage(0.0), "0.00%");
        assert_eq!(DefaultCoverageReporter::format_percentage(100.0), "100.00%");
    }

    #[test]
    fn test_format_console_empty_report() {
        let reporter = DefaultCoverageReporter::new();
        let report = CoverageReport::new();
        let output = reporter.format_console(&report);

        assert!(output.contains("Coverage Report"));
        assert!(output.contains("0.00%"));
    }

    #[test]
    fn test_format_console_with_files() {
        let reporter = DefaultCoverageReporter::new();
        let mut report = CoverageReport::new();
        report.line_coverage = 85.0;
        report.branch_coverage = 75.0;
        report.function_coverage = 90.0;
        report.add_file(
            "src/main.rs".to_string(),
            FileCoverage::new("src/main.rs".to_string(), 85.0, 75.0, 90.0),
        );

        let output = reporter.format_console(&report);

        assert!(output.contains("85.00%"));
        assert!(output.contains("src/main.rs"));
        assert!(output.contains("Coverage by File"));
    }

    #[test]
    fn test_format_json_empty_report() {
        let reporter = DefaultCoverageReporter::new();
        let report = CoverageReport::new();
        let json_output = reporter.format_json(&report);

        assert!(json_output.contains("line_coverage"));
        assert!(json_output.contains("0"));
    }

    #[test]
    fn test_format_json_with_files() {
        let reporter = DefaultCoverageReporter::new();
        let mut report = CoverageReport::new();
        report.line_coverage = 85.0;
        report.add_file(
            "src/main.rs".to_string(),
            FileCoverage::new("src/main.rs".to_string(), 85.0, 75.0, 90.0),
        );

        let json_output = reporter.format_json(&report);

        assert!(json_output.contains("src/main.rs"));
        assert!(json_output.contains("85"));
    }

    #[test]
    fn test_validate_thresholds_all_passed() {
        let reporter = DefaultCoverageReporter::new();
        let mut report = CoverageReport::new();
        report.line_coverage = 85.0;
        report.branch_coverage = 80.0;
        report.function_coverage = 90.0;

        let thresholds = CoverageThresholds::new(80.0, 75.0, 85.0);
        let result = reporter.validate_thresholds(&report, &thresholds);

        assert!(result.passed);
        assert!(result.line_coverage_met);
        assert!(result.branch_coverage_met);
        assert!(result.function_coverage_met);
    }

    #[test]
    fn test_validate_thresholds_line_failed() {
        let reporter = DefaultCoverageReporter::new();
        let mut report = CoverageReport::new();
        report.line_coverage = 75.0;
        report.branch_coverage = 80.0;
        report.function_coverage = 90.0;

        let thresholds = CoverageThresholds::new(80.0, 75.0, 85.0);
        let result = reporter.validate_thresholds(&report, &thresholds);

        assert!(!result.passed);
        assert!(!result.line_coverage_met);
        assert!(result.branch_coverage_met);
    }

    #[test]
    fn test_validate_thresholds_all_failed() {
        let reporter = DefaultCoverageReporter::new();
        let mut report = CoverageReport::new();
        report.line_coverage = 50.0;
        report.branch_coverage = 50.0;
        report.function_coverage = 50.0;

        let thresholds = CoverageThresholds::new(80.0, 75.0, 85.0);
        let result = reporter.validate_thresholds(&report, &thresholds);

        assert!(!result.passed);
        assert_eq!(result.failures.len(), 3);
    }

    #[test]
    fn test_default_coverage_reporter_creation() {
        let _reporter = DefaultCoverageReporter::new();
        let _reporter2 = DefaultCoverageReporter::default();
    }
}
