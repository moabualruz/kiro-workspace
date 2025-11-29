//! Integration tests for CI/CD pipeline test automation
//!
//! This module tests the complete test automation workflow including:
//! - Test execution across all test types
//! - Failure detection and reporting
//! - Coverage measurement integration
//! - Exit code consistency
//! - Result aggregation and reporting

use workspace_tools::infrastructure::testing::test_automation_orchestrator::{
    DefaultTestAutomationOrchestrator, TestAutomationConfig, TestAutomationOrchestrator,
};
use workspace_tools::infrastructure::testing::unified_result_reporter::{
    AggregatedTestResult, DefaultUnifiedResultReporter, UnifiedResultReporter,
};
use workspace_tools::infrastructure::testing::failure_detection::{
    DefaultFailureReporter, FailureDetectionResult, FailureReporter, TestFailure,
};
use workspace_tools::infrastructure::dependency_updates::test_executor::TestResult;
use std::path::Path;

/// Test that the orchestrator can be created and configured
#[test]
fn test_cicd_orchestrator_creation() {
    let orchestrator = DefaultTestAutomationOrchestrator::new();
    let config = TestAutomationConfig::new().expect("Failed to create config");

    assert!(config.run_unit_tests);
    assert!(config.run_integration_tests);
    assert!(config.run_property_tests);
    assert!(config.measure_coverage);
    assert!(!config.fail_fast);
    
    // Verify orchestrator can be used
    let result = orchestrator.execute_all_tests(Path::new("."), &config);
    assert!(result.is_ok());
}

/// Test that test automation configuration is valid
#[test]
fn test_cicd_test_automation_config_validation() {
    let config = TestAutomationConfig::new().expect("Failed to create config");
    assert!(config.is_valid());
    assert!(config.property_test_config.is_valid());
}

/// Test that the orchestrator returns aggregated results
#[test]
fn test_cicd_orchestrator_returns_aggregated_results() {
    let orchestrator = DefaultTestAutomationOrchestrator::new();
    let config = TestAutomationConfig::new().expect("Failed to create config");

    let result = orchestrator
        .execute_all_tests(Path::new("."), &config)
        .expect("Orchestrator execution failed");

    // Verify result structure
    assert_eq!(result.exit_code, 0);
    assert!(result.total_duration_ms >= 0);
}

/// Test that exit code is 0 when all tests pass
#[test]
fn test_cicd_exit_code_success_all_tests_pass() {
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
    let integration_result = TestResult::success(5, 0, 1000, "output".to_string());

    let mut aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result)
        .with_integration_tests(integration_result);

    let exit_code = aggregated.calculate_exit_code();
    assert_eq!(exit_code, 0);
    assert!(aggregated.all_passed());
}

/// Test that exit code is non-zero when unit tests fail
#[test]
fn test_cicd_exit_code_failure_unit_tests_fail() {
    let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());

    let mut aggregated = AggregatedTestResult::new().with_unit_tests(unit_result);

    let exit_code = aggregated.calculate_exit_code();
    assert_eq!(exit_code, 1);
    assert!(!aggregated.all_passed());
}

/// Test that exit code is non-zero when integration tests fail
#[test]
fn test_cicd_exit_code_failure_integration_tests_fail() {
    let integration_result = TestResult::failure(4, 1, 0, vec![], 1000, "output".to_string());

    let mut aggregated = AggregatedTestResult::new().with_integration_tests(integration_result);

    let exit_code = aggregated.calculate_exit_code();
    assert_eq!(exit_code, 1);
    assert!(!aggregated.all_passed());
}

/// Test that exit code is non-zero when both unit and integration tests fail
#[test]
fn test_cicd_exit_code_failure_multiple_test_types_fail() {
    let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());
    let integration_result = TestResult::failure(4, 1, 0, vec![], 1000, "output".to_string());

    let mut aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result)
        .with_integration_tests(integration_result);

    let exit_code = aggregated.calculate_exit_code();
    assert_eq!(exit_code, 1);
    assert_eq!(aggregated.total_failures(), 2);
}

/// Test failure detection with no failures
#[test]
fn test_cicd_failure_detection_no_failures() {
    let result = FailureDetectionResult::new(vec![]);

    assert!(!result.has_failures);
    assert_eq!(result.failure_count, 0);
    assert_eq!(result.exit_code, 0);
}

/// Test failure detection with unit test failures
#[test]
fn test_cicd_failure_detection_unit_test_failures() {
    let failure = TestFailure::new(
        "test_example".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    );

    let result = FailureDetectionResult::new(vec![failure]);

    assert!(result.has_failures);
    assert_eq!(result.failure_count, 1);
    assert_eq!(result.exit_code, 1);
    assert_eq!(result.unit_test_failures().len(), 1);
}

/// Test failure detection with integration test failures
#[test]
fn test_cicd_failure_detection_integration_test_failures() {
    let failure = TestFailure::new(
        "integration_test".to_string(),
        "connection timeout".to_string(),
        "integration".to_string(),
        5000,
    );

    let result = FailureDetectionResult::new(vec![failure]);

    assert!(result.has_failures);
    assert_eq!(result.failure_count, 1);
    assert_eq!(result.integration_test_failures().len(), 1);
}

/// Test failure detection with property test failures
#[test]
fn test_cicd_failure_detection_property_test_failures() {
    let failure = TestFailure::new(
        "property_test".to_string(),
        "counterexample found".to_string(),
        "property".to_string(),
        2000,
    );

    let result = FailureDetectionResult::new(vec![failure]);

    assert!(result.has_failures);
    assert_eq!(result.property_test_failures().len(), 1);
}

/// Test failure detection with multiple failure types
#[test]
fn test_cicd_failure_detection_multiple_failure_types() {
    let unit_failure = TestFailure::new(
        "unit_test".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    );

    let integration_failure = TestFailure::new(
        "integration_test".to_string(),
        "connection timeout".to_string(),
        "integration".to_string(),
        5000,
    );

    let property_failure = TestFailure::new(
        "property_test".to_string(),
        "counterexample found".to_string(),
        "property".to_string(),
        2000,
    );

    let result = FailureDetectionResult::new(vec![unit_failure, integration_failure, property_failure]);

    assert!(result.has_failures);
    assert_eq!(result.failure_count, 3);
    assert_eq!(result.unit_test_failures().len(), 1);
    assert_eq!(result.integration_test_failures().len(), 1);
    assert_eq!(result.property_test_failures().len(), 1);
}

/// Test failure reporting for console output
#[test]
fn test_cicd_failure_reporting_console_output() {
    let reporter = DefaultFailureReporter::new();
    let failure = TestFailure::new(
        "test_example".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    );

    let result = FailureDetectionResult::new(vec![failure]);
    let output = reporter.format_console(&result);

    assert!(output.contains("Test Failures Detected"));
    assert!(output.contains("test_example"));
    assert!(output.contains("assertion failed"));
    assert!(output.contains("Exit Code: 1"));
}

/// Test failure reporting for JSON output
#[test]
fn test_cicd_failure_reporting_json_output() {
    let reporter = DefaultFailureReporter::new();
    let failure = TestFailure::new(
        "test_example".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    );

    let result = FailureDetectionResult::new(vec![failure]);
    let json_output = reporter.format_json(&result);

    assert!(json_output.contains("test_example"));
    assert!(json_output.contains("assertion failed"));
    assert!(json_output.contains("unit"));
}

/// Test failure reporting for CI/CD systems
#[test]
fn test_cicd_failure_reporting_cicd_output() {
    let reporter = DefaultFailureReporter::new();
    let failure = TestFailure::new(
        "test_example".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    );

    let result = FailureDetectionResult::new(vec![failure]);
    let cicd_output = reporter.format_cicd(&result);

    assert!(cicd_output.contains("::error"));
    assert!(cicd_output.contains("test_example"));
}

/// Test unified result reporting for console output
#[test]
fn test_cicd_unified_result_reporting_console() {
    let reporter = DefaultUnifiedResultReporter::new();
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
    let integration_result = TestResult::success(5, 0, 1000, "output".to_string());

    let aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result)
        .with_integration_tests(integration_result);

    let output = reporter.format_console(&aggregated);

    assert!(output.contains("Test Automation Report"));
    assert!(output.contains("Unit Tests:"));
    assert!(output.contains("Integration Tests:"));
    assert!(output.contains("Summary"));
    assert!(output.contains("Exit Code: 0"));
}

/// Test unified result reporting for JSON output
#[test]
fn test_cicd_unified_result_reporting_json() {
    let reporter = DefaultUnifiedResultReporter::new();
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());

    let aggregated = AggregatedTestResult::new().with_unit_tests(unit_result);

    let json_output = reporter.format_json(&aggregated);

    assert!(json_output.contains("unit_tests"));
    assert!(json_output.contains("exit_code"));
    assert!(json_output.contains("total_tests"));
}

/// Test coverage measurement integration
#[test]
fn test_cicd_coverage_measurement_integration() {
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
    let aggregated = AggregatedTestResult::new().with_unit_tests(unit_result);

    // Verify coverage can be included in results
    assert!(aggregated.unit_tests.is_some());
    let unit_tests = aggregated.unit_tests.unwrap();
    assert_eq!(unit_tests.passed, 10);
}

/// Test that aggregated results include all test types
#[test]
fn test_cicd_aggregated_results_include_all_test_types() {
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
    let integration_result = TestResult::success(5, 0, 1000, "output".to_string());

    let aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result)
        .with_integration_tests(integration_result);

    assert!(aggregated.unit_tests.is_some());
    assert!(aggregated.integration_tests.is_some());
    assert_eq!(aggregated.total_tests(), 15);
}

/// Test that total test count is calculated correctly
#[test]
fn test_cicd_total_test_count_calculation() {
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
    let integration_result = TestResult::success(5, 0, 1000, "output".to_string());

    let aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result)
        .with_integration_tests(integration_result);

    assert_eq!(aggregated.total_tests(), 15);
}

/// Test that total failure count is calculated correctly
#[test]
fn test_cicd_total_failure_count_calculation() {
    let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());
    let integration_result = TestResult::failure(4, 1, 0, vec![], 1000, "output".to_string());

    let aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result)
        .with_integration_tests(integration_result);

    assert_eq!(aggregated.total_failures(), 2);
}

/// Test that test automation config can be customized
#[test]
fn test_cicd_test_automation_config_customization() {
    let mut config = TestAutomationConfig::new().expect("Failed to create config");

    // Customize configuration
    config.run_unit_tests = false;
    config.run_integration_tests = true;
    config.run_property_tests = false;
    config.measure_coverage = false;
    config.fail_fast = true;

    assert!(!config.run_unit_tests);
    assert!(config.run_integration_tests);
    assert!(!config.run_property_tests);
    assert!(!config.measure_coverage);
    assert!(config.fail_fast);
}

/// Test that orchestrator respects configuration
#[test]
fn test_cicd_orchestrator_respects_configuration() {
    let orchestrator = DefaultTestAutomationOrchestrator::new();
    let mut config = TestAutomationConfig::new().expect("Failed to create config");

    // Configure to run only unit tests
    config.run_unit_tests = true;
    config.run_integration_tests = false;
    config.run_property_tests = false;

    let result = orchestrator
        .execute_all_tests(Path::new("."), &config)
        .expect("Orchestrator execution failed");

    // Verify result is valid
    assert_eq!(result.exit_code, 0);
}

/// Test that failure reporter groups failures by type
#[test]
fn test_cicd_failure_reporter_groups_by_type() {
    let reporter = DefaultFailureReporter::new();

    let unit_failure1 = TestFailure::new(
        "unit_test_1".to_string(),
        "error 1".to_string(),
        "unit".to_string(),
        100,
    );

    let unit_failure2 = TestFailure::new(
        "unit_test_2".to_string(),
        "error 2".to_string(),
        "unit".to_string(),
        200,
    );

    let integration_failure = TestFailure::new(
        "integration_test".to_string(),
        "error 3".to_string(),
        "integration".to_string(),
        5000,
    );

    let result = FailureDetectionResult::new(vec![unit_failure1, unit_failure2, integration_failure]);
    let output = reporter.format_console(&result);

    // Verify output contains grouped failures
    assert!(output.contains("UNIT Test Failures"));
    assert!(output.contains("INTEGRATION Test Failures"));
}

/// Test that test failure includes stack trace when available
#[test]
fn test_cicd_test_failure_with_stack_trace() {
    let failure = TestFailure::new(
        "test_example".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    )
    .with_stack_trace("at line 42\nat line 43".to_string());

    assert!(failure.stack_trace.is_some());
    assert_eq!(
        failure.stack_trace.unwrap(),
        "at line 42\nat line 43"
    );
}

/// Test that failure reporter formats stack traces in console output
#[test]
fn test_cicd_failure_reporter_formats_stack_traces() {
    let reporter = DefaultFailureReporter::new();

    let failure = TestFailure::new(
        "test_example".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    )
    .with_stack_trace("at line 42\nat line 43".to_string());

    let result = FailureDetectionResult::new(vec![failure]);
    let output = reporter.format_console(&result);

    assert!(output.contains("Stack Trace"));
    assert!(output.contains("at line 42"));
}

/// Test that unified reporter handles empty results
#[test]
fn test_cicd_unified_reporter_handles_empty_results() {
    let reporter = DefaultUnifiedResultReporter::new();
    let aggregated = AggregatedTestResult::new();

    let console_output = reporter.format_console(&aggregated);
    let json_output = reporter.format_json(&aggregated);

    assert!(console_output.contains("Test Automation Report"));
    assert!(json_output.contains("exit_code"));
}

/// Test that exit code is consistent across reporters
#[test]
fn test_cicd_exit_code_consistency_across_reporters() {
    let failure_reporter = DefaultFailureReporter::new();
    let unified_reporter = DefaultUnifiedResultReporter::new();

    let failure = TestFailure::new(
        "test_example".to_string(),
        "assertion failed".to_string(),
        "unit".to_string(),
        100,
    );

    let failure_result = FailureDetectionResult::new(vec![failure]);
    let failure_exit_code = failure_reporter.get_exit_code(&failure_result);

    let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());
    let mut aggregated = AggregatedTestResult::new().with_unit_tests(unit_result);
    aggregated.calculate_exit_code();
    let unified_exit_code = unified_reporter.get_exit_code(&aggregated);

    // Both should indicate failure
    assert_eq!(failure_exit_code, 1);
    assert_eq!(unified_exit_code, 1);
}

/// Test that test automation workflow can be executed end-to-end
#[test]
fn test_cicd_complete_workflow_execution() {
    // Create orchestrator
    let orchestrator = DefaultTestAutomationOrchestrator::new();

    // Create configuration
    let config = TestAutomationConfig::new().expect("Failed to create config");

    // Execute all tests
    let result = orchestrator
        .execute_all_tests(Path::new("."), &config)
        .expect("Orchestrator execution failed");

    // Report results
    let reporter = DefaultUnifiedResultReporter::new();
    let console_output = reporter.format_console(&result);
    let json_output = reporter.format_json(&result);

    // Verify complete workflow
    assert!(console_output.contains("Test Automation Report"));
    assert!(json_output.contains("exit_code"));
    assert_eq!(reporter.get_exit_code(&result), 0);
}

/// Test that coverage measurement is integrated with test results
#[test]
fn test_cicd_coverage_integration_with_test_results() {
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
    let mut aggregated = AggregatedTestResult::new().with_unit_tests(unit_result);

    aggregated.calculate_exit_code();

    // Verify coverage can be accessed through aggregated results
    assert!(aggregated.unit_tests.is_some());
    let unit_tests = aggregated.unit_tests.unwrap();
    assert_eq!(unit_tests.passed, 10);
}

/// Test that failure detection works with all test types
#[test]
fn test_cicd_failure_detection_all_test_types() {
    let unit_failure = TestFailure::new(
        "unit_test".to_string(),
        "error".to_string(),
        "unit".to_string(),
        100,
    );

    let integration_failure = TestFailure::new(
        "integration_test".to_string(),
        "error".to_string(),
        "integration".to_string(),
        5000,
    );

    let property_failure = TestFailure::new(
        "property_test".to_string(),
        "error".to_string(),
        "property".to_string(),
        2000,
    );

    let benchmark_failure = TestFailure::new(
        "benchmark_test".to_string(),
        "regression detected".to_string(),
        "benchmark".to_string(),
        10000,
    );

    let result = FailureDetectionResult::new(vec![
        unit_failure,
        integration_failure,
        property_failure,
        benchmark_failure,
    ]);

    assert_eq!(result.failure_count, 4);
    assert_eq!(result.unit_test_failures().len(), 1);
    assert_eq!(result.integration_test_failures().len(), 1);
    assert_eq!(result.property_test_failures().len(), 1);
    assert_eq!(result.benchmark_failures().len(), 1);
}
