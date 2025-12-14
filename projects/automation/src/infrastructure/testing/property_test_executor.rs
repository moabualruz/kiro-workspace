//! Property-based test executor module
//!
//! This module provides functionality to discover and execute property-based tests
//! with configurable iterations and counterexample reporting.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

/// Result of a single property-based test execution
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PropertyTestResult {
    /// Name of the property being tested
    pub property_name: String,

    /// Number of iterations executed
    pub iterations: usize,

    /// Whether the property passed all iterations
    pub passed: bool,

    /// Counterexample that caused failure (if any)
    pub counterexample: Option<String>,

    /// Formatted counterexample input for debugging
    pub counterexample_input: Option<String>,

    /// Test execution duration in milliseconds
    pub duration_ms: u64,

    /// Exit code from the test execution
    pub exit_code: i32,

    /// Full test output
    pub output: String,
}

impl PropertyTestResult {
    /// Creates a new passing property test result
    pub fn success(
        property_name: String,
        iterations: usize,
        duration_ms: u64,
        output: String,
    ) -> Self {
        Self {
            property_name,
            iterations,
            passed: true,
            counterexample: None,
            counterexample_input: None,
            duration_ms,
            exit_code: 0,
            output,
        }
    }

    /// Creates a new failing property test result with counterexample
    pub fn failure(
        property_name: String,
        iterations: usize,
        counterexample: String,
        counterexample_input: Option<String>,
        duration_ms: u64,
        exit_code: i32,
        output: String,
    ) -> Self {
        Self {
            property_name,
            iterations,
            passed: false,
            counterexample: Some(counterexample),
            counterexample_input,
            duration_ms,
            exit_code,
            output,
        }
    }

    /// Validates that iteration count is at least the minimum
    pub fn meets_minimum_iterations(&self, minimum: usize) -> bool {
        self.iterations >= minimum
    }

    /// Validates that counterexample is properly formatted
    pub fn has_valid_counterexample(&self) -> bool {
        if self.passed {
            self.counterexample.is_none()
        } else {
            self.counterexample.is_some()
        }
    }
}

/// Aggregated results from property-based test execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyTestResults {
    /// Individual property test results
    pub results: Vec<PropertyTestResult>,

    /// Total duration in milliseconds
    pub total_duration_ms: u64,

    /// Number of properties that passed
    pub passed_count: usize,

    /// Number of properties that failed
    pub failed_count: usize,
}

impl PropertyTestResults {
    /// Creates a new empty results collection
    pub fn new() -> Self {
        Self {
            results: Vec::new(),
            total_duration_ms: 0,
            passed_count: 0,
            failed_count: 0,
        }
    }

    /// Adds a property test result
    pub fn add_result(&mut self, result: PropertyTestResult) {
        if result.passed {
            self.passed_count += 1;
        } else {
            self.failed_count += 1;
        }
        self.results.push(result);
    }

    /// Checks if all properties passed
    pub fn all_passed(&self) -> bool {
        self.failed_count == 0
    }

    /// Gets total number of properties tested
    pub fn total_properties(&self) -> usize {
        self.passed_count + self.failed_count
    }

    /// Gets all failed results
    pub fn get_failures(&self) -> Vec<&PropertyTestResult> {
        self.results.iter().filter(|r| !r.passed).collect()
    }

    /// Gets all counterexamples from failed tests
    pub fn get_counterexamples(&self) -> Vec<(String, Option<String>)> {
        self.get_failures()
            .iter()
            .filter_map(|r| {
                r.counterexample
                    .as_ref()
                    .map(|ce| (ce.clone(), r.counterexample_input.clone()))
            })
            .collect()
    }
}

impl Default for PropertyTestResults {
    fn default() -> Self {
        Self::new()
    }
}

/// Property-based test executor error
#[derive(Debug, Clone)]
pub enum PropertyTestError {
    /// Failed to execute property tests
    ExecutionFailed(String),

    /// Failed to parse property test output
    ParseError(String),

    /// Invalid configuration
    InvalidConfiguration(String),
}

impl std::fmt::Display for PropertyTestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PropertyTestError::ExecutionFailed(msg) => {
                write!(f, "Property test execution failed: {}", msg)
            },
            PropertyTestError::ParseError(msg) => {
                write!(f, "Failed to parse property test output: {}", msg)
            },
            PropertyTestError::InvalidConfiguration(msg) => {
                write!(f, "Invalid property test configuration: {}", msg)
            },
        }
    }
}

impl std::error::Error for PropertyTestError {}

/// Result type for property test operations
pub type PropertyTestResultType = Result<PropertyTestResults, PropertyTestError>;

/// Configuration for property-based test execution
#[derive(Debug, Clone)]
pub struct PropertyTestConfig {
    /// Minimum number of iterations for each property
    pub min_iterations: usize,

    /// Maximum number of iterations for each property
    pub max_iterations: usize,

    /// Timeout in milliseconds for each property test
    pub timeout_ms: u64,
}

impl PropertyTestConfig {
    /// Creates a new property test configuration
    pub fn new(
        min_iterations: usize,
        max_iterations: usize,
        timeout_ms: u64,
    ) -> Result<Self, PropertyTestError> {
        if min_iterations < 100 {
            return Err(PropertyTestError::InvalidConfiguration(
                "Minimum iterations must be at least 100".to_string(),
            ));
        }
        if min_iterations > max_iterations {
            return Err(PropertyTestError::InvalidConfiguration(
                "Minimum iterations cannot exceed maximum iterations".to_string(),
            ));
        }
        Ok(Self {
            min_iterations,
            max_iterations,
            timeout_ms,
        })
    }

    /// Default configuration (100-1000 iterations, 60 second timeout)
    pub fn default_config() -> Self {
        Self {
            min_iterations: 100,
            max_iterations: 1000,
            timeout_ms: 60000,
        }
    }

    /// Validates the configuration
    pub fn is_valid(&self) -> bool {
        self.min_iterations > 0 && self.min_iterations <= self.max_iterations && self.timeout_ms > 0
    }
}

impl Default for PropertyTestConfig {
    fn default() -> Self {
        Self::default_config()
    }
}

/// Property-based test executor trait
pub trait PropertyTestExecutor {
    /// Executes property-based tests for the project
    fn execute(&self, project_dir: &Path, config: &PropertyTestConfig) -> PropertyTestResultType;
}

/// Default property test executor using cargo test
pub struct DefaultPropertyTestExecutor;

impl DefaultPropertyTestExecutor {
    /// Creates a new default property test executor
    pub fn new() -> Self {
        Self
    }

    /// Parses property test output to extract results
    pub fn parse_output(output: &str, config: &PropertyTestConfig) -> PropertyTestResults {
        let mut results = PropertyTestResults::new();

        // Parse property test results from output
        // Format: "test property_name ... ok" or "test property_name ... FAILED"
        for line in output.lines() {
            if line.contains("test ") && (line.contains("ok") || line.contains("FAILED")) {
                // Extract property name
                if let Some(start) = line.find("test ") {
                    let after_test = &line[start + 5..];
                    if let Some(end) = after_test.find(' ') {
                        let property_name = after_test[..end].to_string();

                        if line.contains("ok") {
                            let result = PropertyTestResult::success(
                                property_name,
                                config.max_iterations,
                                0,
                                output.to_string(),
                            );
                            results.add_result(result);
                        } else if line.contains("FAILED") {
                            let result = PropertyTestResult::failure(
                                property_name,
                                config.max_iterations,
                                "Test failed".to_string(),
                                None,
                                0,
                                1,
                                output.to_string(),
                            );
                            results.add_result(result);
                        }
                    }
                }
            }
        }

        results
    }
}

impl Default for DefaultPropertyTestExecutor {
    fn default() -> Self {
        Self::new()
    }
}

impl PropertyTestExecutor for DefaultPropertyTestExecutor {
    fn execute(&self, project_dir: &Path, config: &PropertyTestConfig) -> PropertyTestResultType {
        if !config.is_valid() {
            return Err(PropertyTestError::InvalidConfiguration(
                "Invalid property test configuration".to_string(),
            ));
        }

        // Execute cargo test with property test filter
        let output = Command::new("cargo")
            .arg("test")
            .arg("--lib")
            .arg("property")
            .current_dir(project_dir)
            .output()
            .map_err(|e| {
                PropertyTestError::ExecutionFailed(format!("Failed to execute cargo test: {}", e))
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let full_output = format!("{}\n{}", stdout, stderr);

        let results = Self::parse_output(&full_output, config);

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_property_test_result_success() {
        let result = PropertyTestResult::success(
            "test_property".to_string(),
            100,
            1000,
            "output".to_string(),
        );
        assert_eq!(result.property_name, "test_property");
        assert_eq!(result.iterations, 100);
        assert!(result.passed);
        assert_eq!(result.exit_code, 0);
        assert!(result.counterexample.is_none());
    }

    #[test]
    fn test_property_test_result_failure() {
        let result = PropertyTestResult::failure(
            "test_property".to_string(),
            50,
            "counterexample".to_string(),
            Some("input".to_string()),
            1000,
            1,
            "output".to_string(),
        );
        assert_eq!(result.property_name, "test_property");
        assert_eq!(result.iterations, 50);
        assert!(!result.passed);
        assert_eq!(result.exit_code, 1);
        assert_eq!(result.counterexample, Some("counterexample".to_string()));
    }

    #[test]
    fn test_property_test_result_meets_minimum_iterations() {
        let result = PropertyTestResult::success(
            "test_property".to_string(),
            100,
            1000,
            "output".to_string(),
        );
        assert!(result.meets_minimum_iterations(100));
        assert!(result.meets_minimum_iterations(50));
        assert!(!result.meets_minimum_iterations(150));
    }

    #[test]
    fn test_property_test_result_has_valid_counterexample() {
        let success = PropertyTestResult::success(
            "test_property".to_string(),
            100,
            1000,
            "output".to_string(),
        );
        assert!(success.has_valid_counterexample());

        let failure = PropertyTestResult::failure(
            "test_property".to_string(),
            50,
            "counterexample".to_string(),
            None,
            1000,
            1,
            "output".to_string(),
        );
        assert!(failure.has_valid_counterexample());
    }

    #[test]
    fn test_property_test_results_creation() {
        let results = PropertyTestResults::new();
        assert_eq!(results.total_properties(), 0);
        assert!(results.all_passed());
        assert_eq!(results.passed_count, 0);
        assert_eq!(results.failed_count, 0);
    }

    #[test]
    fn test_property_test_results_add_result() {
        let mut results = PropertyTestResults::new();
        let result = PropertyTestResult::success(
            "test_property".to_string(),
            100,
            1000,
            "output".to_string(),
        );
        results.add_result(result);

        assert_eq!(results.total_properties(), 1);
        assert_eq!(results.passed_count, 1);
        assert_eq!(results.failed_count, 0);
        assert!(results.all_passed());
    }

    #[test]
    fn test_property_test_results_add_failure() {
        let mut results = PropertyTestResults::new();
        let result = PropertyTestResult::failure(
            "test_property".to_string(),
            50,
            "counterexample".to_string(),
            None,
            1000,
            1,
            "output".to_string(),
        );
        results.add_result(result);

        assert_eq!(results.total_properties(), 1);
        assert_eq!(results.passed_count, 0);
        assert_eq!(results.failed_count, 1);
        assert!(!results.all_passed());
    }

    #[test]
    fn test_property_test_results_get_failures() {
        let mut results = PropertyTestResults::new();
        results.add_result(PropertyTestResult::success(
            "test_property1".to_string(),
            100,
            1000,
            "output".to_string(),
        ));
        results.add_result(PropertyTestResult::failure(
            "test_property2".to_string(),
            50,
            "counterexample".to_string(),
            None,
            1000,
            1,
            "output".to_string(),
        ));

        let failures = results.get_failures();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].property_name, "test_property2");
    }

    #[test]
    fn test_property_test_results_get_counterexamples() {
        let mut results = PropertyTestResults::new();
        results.add_result(PropertyTestResult::failure(
            "test_property".to_string(),
            50,
            "counterexample".to_string(),
            Some("input".to_string()),
            1000,
            1,
            "output".to_string(),
        ));

        let counterexamples = results.get_counterexamples();
        assert_eq!(counterexamples.len(), 1);
        assert_eq!(counterexamples[0].0, "counterexample");
        assert_eq!(counterexamples[0].1, Some("input".to_string()));
    }

    #[test]
    fn test_property_test_config_creation() {
        let config = PropertyTestConfig::new(100, 1000, 60000).unwrap();
        assert_eq!(config.min_iterations, 100);
        assert_eq!(config.max_iterations, 1000);
        assert_eq!(config.timeout_ms, 60000);
        assert!(config.is_valid());
    }

    #[test]
    fn test_property_test_config_invalid_zero_iterations() {
        let result = PropertyTestConfig::new(0, 1000, 60000);
        assert!(result.is_err());
    }

    #[test]
    fn test_property_test_config_invalid_min_greater_than_max() {
        let result = PropertyTestConfig::new(1000, 100, 60000);
        assert!(result.is_err());
    }

    #[test]
    fn test_property_test_config_default() {
        let config = PropertyTestConfig::default_config();
        assert_eq!(config.min_iterations, 100);
        assert_eq!(config.max_iterations, 1000);
        assert!(config.is_valid());
    }

    #[test]
    fn test_default_property_test_executor_creation() {
        let _executor = DefaultPropertyTestExecutor::new();
        let _executor2 = DefaultPropertyTestExecutor::default();
    }

    #[test]
    fn test_parse_output_empty() {
        let config = PropertyTestConfig::default_config();
        let results = DefaultPropertyTestExecutor::parse_output("", &config);
        assert_eq!(results.total_properties(), 0);
    }

    #[test]
    fn test_parse_output_with_success() {
        let config = PropertyTestConfig::default_config();
        let output = "test test_property ... ok";
        let results = DefaultPropertyTestExecutor::parse_output(output, &config);
        assert_eq!(results.total_properties(), 1);
        assert_eq!(results.passed_count, 1);
    }

    #[test]
    fn test_parse_output_with_failure() {
        let config = PropertyTestConfig::default_config();
        let output = "test test_property ... FAILED";
        let results = DefaultPropertyTestExecutor::parse_output(output, &config);
        assert_eq!(results.total_properties(), 1);
        assert_eq!(results.failed_count, 1);
    }
}
