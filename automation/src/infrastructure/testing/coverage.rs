//! Coverage measurement and analysis module
//!
//! This module provides functionality to measure and report code coverage
//! from test execution using cargo tarpaulin or llvm-cov.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

/// Coverage metrics for a single file or module
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileCoverage {
    /// Path to the file
    pub file_path: String,

    /// Line coverage percentage (0-100)
    pub line_coverage: f64,

    /// Branch coverage percentage (0-100)
    pub branch_coverage: f64,

    /// Function coverage percentage (0-100)
    pub function_coverage: f64,

    /// Lines that are not covered
    pub uncovered_lines: Vec<usize>,

    /// Branches that are not covered
    pub uncovered_branches: Vec<String>,
}

impl FileCoverage {
    /// Creates a new file coverage report
    pub fn new(
        file_path: String,
        line_coverage: f64,
        branch_coverage: f64,
        function_coverage: f64,
    ) -> Self {
        Self {
            file_path,
            line_coverage,
            branch_coverage,
            function_coverage,
            uncovered_lines: Vec::new(),
            uncovered_branches: Vec::new(),
        }
    }

    /// Validates that coverage percentages are in valid range (0-100)
    pub fn is_valid(&self) -> bool {
        self.line_coverage >= 0.0
            && self.line_coverage <= 100.0
            && self.branch_coverage >= 0.0
            && self.branch_coverage <= 100.0
            && self.function_coverage >= 0.0
            && self.function_coverage <= 100.0
    }
}

/// Overall coverage report for the entire project
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CoverageReport {
    /// Overall line coverage percentage (0-100)
    pub line_coverage: f64,

    /// Overall branch coverage percentage (0-100)
    pub branch_coverage: f64,

    /// Overall function coverage percentage (0-100)
    pub function_coverage: f64,

    /// Coverage by file
    pub files: HashMap<String, FileCoverage>,

    /// Total lines in project
    pub total_lines: usize,

    /// Total covered lines
    pub covered_lines: usize,

    /// Total branches
    pub total_branches: usize,

    /// Total covered branches
    pub covered_branches: usize,

    /// Total functions
    pub total_functions: usize,

    /// Total covered functions
    pub covered_functions: usize,
}

impl CoverageReport {
    /// Creates a new empty coverage report
    pub fn new() -> Self {
        Self {
            line_coverage: 0.0,
            branch_coverage: 0.0,
            function_coverage: 0.0,
            files: HashMap::new(),
            total_lines: 0,
            covered_lines: 0,
            total_branches: 0,
            covered_branches: 0,
            total_functions: 0,
            covered_functions: 0,
        }
    }

    /// Adds a file coverage report
    pub fn add_file(&mut self, file_path: String, coverage: FileCoverage) {
        self.files.insert(file_path, coverage);
    }

    /// Calculates overall coverage percentages from file data
    pub fn calculate_totals(&mut self) {
        if self.files.is_empty() {
            return;
        }

        let mut total_line_coverage = 0.0;
        let mut total_branch_coverage = 0.0;
        let mut total_function_coverage = 0.0;

        for coverage in self.files.values() {
            total_line_coverage += coverage.line_coverage;
            total_branch_coverage += coverage.branch_coverage;
            total_function_coverage += coverage.function_coverage;
        }

        let file_count = self.files.len() as f64;
        self.line_coverage = total_line_coverage / file_count;
        self.branch_coverage = total_branch_coverage / file_count;
        self.function_coverage = total_function_coverage / file_count;
    }

    /// Validates that all coverage percentages are in valid range
    pub fn is_valid(&self) -> bool {
        self.line_coverage >= 0.0
            && self.line_coverage <= 100.0
            && self.branch_coverage >= 0.0
            && self.branch_coverage <= 100.0
            && self.function_coverage >= 0.0
            && self.function_coverage <= 100.0
            && self.files.values().all(|f| f.is_valid())
    }

    /// Gets all uncovered lines across all files
    pub fn get_uncovered_lines(&self) -> Vec<(String, Vec<usize>)> {
        self.files
            .iter()
            .filter(|(_, coverage)| !coverage.uncovered_lines.is_empty())
            .map(|(path, coverage)| (path.clone(), coverage.uncovered_lines.clone()))
            .collect()
    }

    /// Gets all uncovered branches across all files
    pub fn get_uncovered_branches(&self) -> Vec<(String, Vec<String>)> {
        self.files
            .iter()
            .filter(|(_, coverage)| !coverage.uncovered_branches.is_empty())
            .map(|(path, coverage)| (path.clone(), coverage.uncovered_branches.clone()))
            .collect()
    }
}

impl Default for CoverageReport {
    fn default() -> Self {
        Self::new()
    }
}

/// Coverage measurement error
#[derive(Debug, Clone)]
pub enum CoverageError {
    /// Failed to execute coverage tool
    ExecutionFailed(String),

    /// Failed to parse coverage output
    ParseError(String),

    /// Invalid coverage data
    InvalidData(String),
}

impl std::fmt::Display for CoverageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoverageError::ExecutionFailed(msg) => write!(f, "Coverage execution failed: {}", msg),
            CoverageError::ParseError(msg) => write!(f, "Failed to parse coverage: {}", msg),
            CoverageError::InvalidData(msg) => write!(f, "Invalid coverage data: {}", msg),
        }
    }
}

impl std::error::Error for CoverageError {}

/// Result type for coverage operations
pub type CoverageResult<T> = Result<T, CoverageError>;

/// Coverage measurement tool
pub trait CoverageMeasurer {
    /// Measures coverage for the project
    fn measure(&self, project_dir: &Path) -> CoverageResult<CoverageReport>;
}

/// Default coverage measurer using cargo tarpaulin
pub struct DefaultCoverageMeasurer;

impl DefaultCoverageMeasurer {
    /// Creates a new default coverage measurer
    pub fn new() -> Self {
        Self
    }

    /// Parses tarpaulin output to extract coverage data
    pub fn parse_tarpaulin_output(output: &str) -> CoverageResult<CoverageReport> {
        let mut report = CoverageReport::new();

        // Parse coverage summary line
        // Format: "Coverage: XX.XX% (covered: Y, uncovered: Z)"
        for line in output.lines() {
            if line.contains("Coverage:") {
                // Extract coverage percentage
                if let Some(start) = line.find("Coverage: ") {
                    let after_label = &line[start + 10..];
                    if let Some(end) = after_label.find('%') {
                        if let Ok(coverage) = after_label[..end].parse::<f64>() {
                            report.line_coverage = coverage;
                        }
                    }
                }
            }
        }

        // Validate coverage is in valid range
        if !report.is_valid() {
            return Err(CoverageError::InvalidData(
                "Coverage percentages out of valid range".to_string(),
            ));
        }

        Ok(report)
    }
}

impl Default for DefaultCoverageMeasurer {
    fn default() -> Self {
        Self::new()
    }
}

impl CoverageMeasurer for DefaultCoverageMeasurer {
    fn measure(&self, project_dir: &Path) -> CoverageResult<CoverageReport> {
        // Try to run cargo tarpaulin
        let output = Command::new("cargo")
            .arg("tarpaulin")
            .arg("--out")
            .arg("Json")
            .current_dir(project_dir)
            .output()
            .map_err(|e| {
                CoverageError::ExecutionFailed(format!("Failed to execute cargo tarpaulin: {}", e))
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);

        // Parse the output
        Self::parse_tarpaulin_output(&stdout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_coverage_creation() {
        let coverage = FileCoverage::new("src/main.rs".to_string(), 85.5, 75.0, 90.0);
        assert_eq!(coverage.file_path, "src/main.rs");
        assert_eq!(coverage.line_coverage, 85.5);
        assert_eq!(coverage.branch_coverage, 75.0);
        assert_eq!(coverage.function_coverage, 90.0);
        assert!(coverage.is_valid());
    }

    #[test]
    fn test_file_coverage_invalid_line_coverage() {
        let coverage = FileCoverage::new("src/main.rs".to_string(), 105.0, 75.0, 90.0);
        assert!(!coverage.is_valid());
    }

    #[test]
    fn test_file_coverage_invalid_negative_coverage() {
        let coverage = FileCoverage::new("src/main.rs".to_string(), -5.0, 75.0, 90.0);
        assert!(!coverage.is_valid());
    }

    #[test]
    fn test_coverage_report_creation() {
        let report = CoverageReport::new();
        assert_eq!(report.line_coverage, 0.0);
        assert_eq!(report.branch_coverage, 0.0);
        assert_eq!(report.function_coverage, 0.0);
        assert!(report.files.is_empty());
        assert!(report.is_valid());
    }

    #[test]
    fn test_coverage_report_add_file() {
        let mut report = CoverageReport::new();
        let coverage = FileCoverage::new("src/main.rs".to_string(), 85.5, 75.0, 90.0);
        report.add_file("src/main.rs".to_string(), coverage.clone());

        assert_eq!(report.files.len(), 1);
        assert_eq!(report.files.get("src/main.rs"), Some(&coverage));
    }

    #[test]
    fn test_coverage_report_calculate_totals() {
        let mut report = CoverageReport::new();
        report.add_file(
            "src/main.rs".to_string(),
            FileCoverage::new("src/main.rs".to_string(), 80.0, 70.0, 85.0),
        );
        report.add_file(
            "src/lib.rs".to_string(),
            FileCoverage::new("src/lib.rs".to_string(), 90.0, 80.0, 95.0),
        );

        report.calculate_totals();

        assert_eq!(report.line_coverage, 85.0);
        assert_eq!(report.branch_coverage, 75.0);
        assert_eq!(report.function_coverage, 90.0);
    }

    #[test]
    fn test_coverage_report_is_valid() {
        let mut report = CoverageReport::new();
        report.line_coverage = 85.0;
        report.branch_coverage = 75.0;
        report.function_coverage = 90.0;
        assert!(report.is_valid());
    }

    #[test]
    fn test_coverage_report_is_invalid_high() {
        let mut report = CoverageReport::new();
        report.line_coverage = 105.0;
        assert!(!report.is_valid());
    }

    #[test]
    fn test_coverage_report_is_invalid_negative() {
        let mut report = CoverageReport::new();
        report.branch_coverage = -5.0;
        assert!(!report.is_valid());
    }

    #[test]
    fn test_coverage_report_get_uncovered_lines() {
        let mut report = CoverageReport::new();
        let mut coverage = FileCoverage::new("src/main.rs".to_string(), 85.5, 75.0, 90.0);
        coverage.uncovered_lines = vec![10, 20, 30];
        report.add_file("src/main.rs".to_string(), coverage);

        let uncovered = report.get_uncovered_lines();
        assert_eq!(uncovered.len(), 1);
        assert_eq!(uncovered[0].0, "src/main.rs");
        assert_eq!(uncovered[0].1, vec![10, 20, 30]);
    }

    #[test]
    fn test_coverage_report_get_uncovered_branches() {
        let mut report = CoverageReport::new();
        let mut coverage = FileCoverage::new("src/main.rs".to_string(), 85.5, 75.0, 90.0);
        coverage.uncovered_branches = vec!["if condition".to_string(), "else branch".to_string()];
        report.add_file("src/main.rs".to_string(), coverage);

        let uncovered = report.get_uncovered_branches();
        assert_eq!(uncovered.len(), 1);
        assert_eq!(uncovered[0].0, "src/main.rs");
        assert_eq!(uncovered[0].1.len(), 2);
    }

    #[test]
    fn test_parse_tarpaulin_output_valid() {
        let output = "Coverage: 85.50%\nCovered: 100, Uncovered: 20";
        let report = DefaultCoverageMeasurer::parse_tarpaulin_output(output).unwrap();
        assert_eq!(report.line_coverage, 85.50);
        assert!(report.is_valid());
    }

    #[test]
    fn test_parse_tarpaulin_output_zero_coverage() {
        let output = "Coverage: 0.00%\nCovered: 0, Uncovered: 100";
        let report = DefaultCoverageMeasurer::parse_tarpaulin_output(output).unwrap();
        assert_eq!(report.line_coverage, 0.0);
        assert!(report.is_valid());
    }

    #[test]
    fn test_parse_tarpaulin_output_full_coverage() {
        let output = "Coverage: 100.00%\nCovered: 100, Uncovered: 0";
        let report = DefaultCoverageMeasurer::parse_tarpaulin_output(output).unwrap();
        assert_eq!(report.line_coverage, 100.0);
        assert!(report.is_valid());
    }

    #[test]
    fn test_coverage_error_display() {
        let err = CoverageError::ExecutionFailed("test error".to_string());
        assert_eq!(err.to_string(), "Coverage execution failed: test error");
    }

    #[test]
    fn test_default_coverage_measurer_creation() {
        let _measurer = DefaultCoverageMeasurer::new();
        let _measurer2 = DefaultCoverageMeasurer::default();
    }
}
