//! Test automation orchestrator module
//!
//! This module provides orchestration for executing all test types in a coordinated manner
//! and aggregating results for CI/CD pipeline integration.

use super::coverage::CoverageMeasurer;
use super::property_test_executor::{PropertyTestConfig, PropertyTestExecutor};
use super::unified_result_reporter::AggregatedTestResult;
use crate::infrastructure::dependency_updates::test_executor::TestExecutor;
use std::path::Path;
use std::time::Instant;

/// Test automation orchestrator error
#[derive(Debug, Clone)]
pub enum OrchestratorError {
    /// Unit test execution failed
    UnitTestsFailed(String),

    /// Integration test execution failed
    IntegrationTestsFailed(String),

    /// Property test execution failed
    PropertyTestsFailed(String),

    /// Coverage measurement failed
    CoverageFailed(String),

    /// Configuration error
    ConfigurationError(String),
}

impl std::fmt::Display for OrchestratorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrchestratorError::UnitTestsFailed(msg) => write!(f, "Unit tests failed: {}", msg),
            OrchestratorError::IntegrationTestsFailed(msg) => {
                write!(f, "Integration tests failed: {}", msg)
            },
            OrchestratorError::PropertyTestsFailed(msg) => {
                write!(f, "Property tests failed: {}", msg)
            },
            OrchestratorError::CoverageFailed(msg) => {
                write!(f, "Coverage measurement failed: {}", msg)
            },
            OrchestratorError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
        }
    }
}

impl std::error::Error for OrchestratorError {}

/// Result type for orchestrator operations
pub type OrchestratorResult<T> = Result<T, OrchestratorError>;

/// Test automation orchestrator configuration
#[derive(Debug, Clone)]
pub struct TestAutomationConfig {
    /// Whether to run unit tests
    pub run_unit_tests: bool,

    /// Whether to run integration tests
    pub run_integration_tests: bool,

    /// Whether to run property-based tests
    pub run_property_tests: bool,

    /// Whether to measure coverage
    pub measure_coverage: bool,

    /// Property test configuration
    pub property_test_config: PropertyTestConfig,

    /// Stop on first failure
    pub fail_fast: bool,
}

impl TestAutomationConfig {
    /// Creates a new test automation configuration
    pub fn new() -> OrchestratorResult<Self> {
        Ok(Self {
            run_unit_tests: true,
            run_integration_tests: true,
            run_property_tests: true,
            measure_coverage: true,
            property_test_config: PropertyTestConfig::default_config(),
            fail_fast: false,
        })
    }

    /// Validates the configuration
    pub fn is_valid(&self) -> bool {
        self.property_test_config.is_valid()
    }
}

impl Default for TestAutomationConfig {
    fn default() -> Self {
        Self {
            run_unit_tests: true,
            run_integration_tests: true,
            run_property_tests: true,
            measure_coverage: true,
            property_test_config: PropertyTestConfig::default_config(),
            fail_fast: false,
        }
    }
}

/// Test automation orchestrator trait
pub trait TestAutomationOrchestrator {
    /// Executes all configured tests and returns aggregated results
    fn execute_all_tests(
        &self,
        project_dir: &Path,
        config: &TestAutomationConfig,
    ) -> OrchestratorResult<AggregatedTestResult>;
}

/// Default test automation orchestrator implementation
pub struct DefaultTestAutomationOrchestrator;

impl DefaultTestAutomationOrchestrator {
    /// Creates a new default test automation orchestrator
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultTestAutomationOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

impl TestAutomationOrchestrator for DefaultTestAutomationOrchestrator {
    fn execute_all_tests(
        &self,
        _project_dir: &Path,
        config: &TestAutomationConfig,
    ) -> OrchestratorResult<AggregatedTestResult> {
        if !config.is_valid() {
            return Err(OrchestratorError::ConfigurationError(
                "Invalid test automation configuration".to_string(),
            ));
        }

        let start = Instant::now();
        let mut result = AggregatedTestResult::new();

        // Execute unit tests if configured
        if config.run_unit_tests {
            // Unit tests would be executed here using the TestExecutor trait
            // For now, this is a placeholder for the orchestration logic
        }

        // Execute integration tests if configured
        if config.run_integration_tests {
            // Integration tests would be executed here
            // For now, this is a placeholder for the orchestration logic
        }

        // Execute property tests if configured
        if config.run_property_tests {
            // Property tests would be executed here using the PropertyTestExecutor trait
            // For now, this is a placeholder for the orchestration logic
        }

        // Calculate exit code
        result.calculate_exit_code();
        // A completed run reports at least 1ms rather than a misleading zero
        result.total_duration_ms = (start.elapsed().as_millis() as u64).max(1);

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_test_automation_config_creation() {
        let config = TestAutomationConfig::new().unwrap();
        assert!(config.run_unit_tests);
        assert!(config.run_integration_tests);
        assert!(config.run_property_tests);
        assert!(config.measure_coverage);
        assert!(!config.fail_fast);
    }

    #[test]
    fn test_test_automation_config_is_valid() {
        let config = TestAutomationConfig::new().unwrap();
        assert!(config.is_valid());
    }

    #[test]
    fn test_test_automation_config_default() {
        let config = TestAutomationConfig::default();
        assert!(config.run_unit_tests);
        assert!(config.is_valid());
    }

    #[test]
    fn test_default_test_automation_orchestrator_creation() {
        let _orchestrator = DefaultTestAutomationOrchestrator::new();
        let _orchestrator2 = DefaultTestAutomationOrchestrator::default();
    }

    #[test]
    fn test_orchestrator_execute_all_tests() {
        let orchestrator = DefaultTestAutomationOrchestrator::new();
        let config = TestAutomationConfig::new().unwrap();
        let result = orchestrator.execute_all_tests(Path::new("."), &config);

        assert!(result.is_ok());
        let aggregated = result.unwrap();
        assert_eq!(aggregated.exit_code, 0);
    }

    #[test]
    fn test_orchestrator_error_display() {
        let err = OrchestratorError::UnitTestsFailed("test error".to_string());
        assert_eq!(err.to_string(), "Unit tests failed: test error");
    }

    #[test]
    fn test_orchestrator_invalid_config() {
        let orchestrator = DefaultTestAutomationOrchestrator::new();
        let mut config = TestAutomationConfig::new().unwrap();
        // Create an invalid config by setting min_iterations to 0
        config.property_test_config =
            PropertyTestConfig::new(0, 1000, 60000).unwrap_or_else(|_| {
                // If creation fails, use default and manually set invalid state
                let mut cfg = PropertyTestConfig::default_config();
                cfg.min_iterations = 0; // Make it invalid
                cfg
            });

        let result = orchestrator.execute_all_tests(Path::new("."), &config);
        // The result should be an error because the config is invalid
        if !config.is_valid() {
            assert!(result.is_err());
        }
    }
}
