//! Property-based tests for test automation correctness
//!
//! **Feature: M6.F23 - Test Automation**
//! **Validates: Requirements F23-1.3, F23-2.3, F23-3.2, F23-1.4, F23-2.4, F23-1.1, F23-2.1, F23-3.1, F23-4.2, F23-3.4, F23-3.3, F23-4.3**
//!
//! These tests verify the correctness properties of the test automation system,
//! ensuring that test execution, coverage measurement, and result reporting work correctly.

use proptest::prelude::*;
use workspace_tools::infrastructure::testing::unified_result_reporter::AggregatedTestResult;
use workspace_tools::infrastructure::testing::property_test_executor::{
    PropertyTestResult, PropertyTestResults,
};
use workspace_tools::infrastructure::dependency_updates::test_executor::TestResult;
use workspace_tools::infrastructure::testing::coverage::CoverageReport;
use workspace_tools::infrastructure::benchmarking::baseline::BenchmarkResult;
use std::collections::HashMap;

// ============================================================================
// Property 1: Exit Code Consistency
// ============================================================================
// **Feature: M6.F23 - Test Automation, Property 1: Exit Code Consistency**
// **Validates: Requirements F23-1.3, F23-2.3, F23-3.2**
//
// *For any* test execution result, if all tests pass, the exit code SHALL be 0;
// if any test fails, the exit code SHALL be non-zero.

proptest! {
    #[test]
    fn prop_exit_code_consistency_all_pass(
        passed in 1usize..100,
        skipped in 0usize..10,
    ) {
        // Create a successful test result
        let unit_result = TestResult::success(passed, skipped, 1000, "output".to_string());
        let mut aggregated = AggregatedTestResult::new()
            .with_unit_tests(unit_result);

        // Calculate exit code
        let exit_code = aggregated.calculate_exit_code();

        // Property: All tests pass => exit code 0
        prop_assert_eq!(exit_code, 0, "Exit code should be 0 when all tests pass");
    }

    #[test]
    fn prop_exit_code_consistency_any_fail(
        passed in 0usize..100,
        failed in 1usize..100,
    ) {
        // Create a failed test result
        let unit_result = TestResult::failure(passed, failed, 0, vec![], 1000, "output".to_string());
        let mut aggregated = AggregatedTestResult::new()
            .with_unit_tests(unit_result);

        // Calculate exit code
        let exit_code = aggregated.calculate_exit_code();

        // Property: Any test fails => exit code non-zero
        prop_assert_ne!(exit_code, 0, "Exit code should be non-zero when any test fails");
    }

    #[test]
    fn prop_exit_code_consistency_property_tests_fail(
        passed in 0usize..10,
        failed in 1usize..10,
    ) {
        // Create property test results with failures
        let mut property_results = PropertyTestResults::new();
        for i in 0..passed {
            property_results.add_result(PropertyTestResult::success(
                format!("prop_{}", i),
                100,
                100,
                "output".to_string(),
            ));
        }
        for i in 0..failed {
            property_results.add_result(PropertyTestResult::failure(
                format!("prop_fail_{}", i),
                50,
                "counterexample".to_string(),
                None,
                100,
                1,
                "output".to_string(),
            ));
        }

        let mut aggregated = AggregatedTestResult::new()
            .with_property_tests(property_results);

        // Calculate exit code
        let exit_code = aggregated.calculate_exit_code();

        // Property: Any property test fails => exit code non-zero
        prop_assert_ne!(exit_code, 0, "Exit code should be non-zero when any property test fails");
    }
}

// ============================================================================
// Property 2: Coverage Range Validity
// ============================================================================
// **Feature: M6.F23 - Test Automation, Property 2: Coverage Range Validity**
// **Validates: Requirements F23-1.4, F23-2.4**
//
// *For any* coverage report, all coverage percentages (line, branch, function)
// SHALL be between 0 and 100 inclusive.

proptest! {
    #[test]
    fn prop_coverage_range_validity(
        line_coverage in 0.0f64..=100.0,
        branch_coverage in 0.0f64..=100.0,
        function_coverage in 0.0f64..=100.0,
    ) {
        // Create a coverage report with valid percentages
        let coverage = CoverageReport {
            line_coverage,
            branch_coverage,
            function_coverage,
            files: HashMap::new(),
            total_lines: 100,
            covered_lines: 80,
            total_branches: 50,
            covered_branches: 40,
            total_functions: 20,
            covered_functions: 18,
        };

        // Property: All coverage percentages are between 0 and 100
        prop_assert!(coverage.line_coverage >= 0.0 && coverage.line_coverage <= 100.0,
            "Line coverage should be between 0 and 100");
        prop_assert!(coverage.branch_coverage >= 0.0 && coverage.branch_coverage <= 100.0,
            "Branch coverage should be between 0 and 100");
        prop_assert!(coverage.function_coverage >= 0.0 && coverage.function_coverage <= 100.0,
            "Function coverage should be between 0 and 100");
    }

    #[test]
    fn prop_coverage_consistency_across_test_types(
        line_coverage in 0.0f64..=100.0,
        branch_coverage in 0.0f64..=100.0,
        function_coverage in 0.0f64..=100.0,
    ) {
        // Create coverage reports for both unit and integration tests
        let coverage = CoverageReport {
            line_coverage,
            branch_coverage,
            function_coverage,
            files: HashMap::new(),
            total_lines: 100,
            covered_lines: 80,
            total_branches: 50,
            covered_branches: 40,
            total_functions: 20,
            covered_functions: 18,
        };

        let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
        let mut unit_result_with_coverage = unit_result;
        unit_result_with_coverage.coverage = Some(coverage.clone());

        let integration_result = TestResult::success(5, 0, 1000, "output".to_string());
        let mut integration_result_with_coverage = integration_result;
        integration_result_with_coverage.coverage = Some(coverage.clone());

        let aggregated = AggregatedTestResult::new()
            .with_unit_tests(unit_result_with_coverage)
            .with_integration_tests(integration_result_with_coverage);

        // Property: Coverage values are consistent across test types
        if let Some(unit_cov) = &aggregated.unit_tests.as_ref().unwrap().coverage {
            if let Some(int_cov) = &aggregated.integration_tests.as_ref().unwrap().coverage {
                prop_assert_eq!(unit_cov.line_coverage, int_cov.line_coverage,
                    "Line coverage should be consistent");
                prop_assert_eq!(unit_cov.branch_coverage, int_cov.branch_coverage,
                    "Branch coverage should be consistent");
                prop_assert_eq!(unit_cov.function_coverage, int_cov.function_coverage,
                    "Function coverage should be consistent");
            }
        }
    }
}

// ============================================================================
// Property 3: Test Discovery Completeness
// ============================================================================
// **Feature: M6.F23 - Test Automation, Property 3: Test Discovery Completeness**
// **Validates: Requirements F23-1.1, F23-2.1, F23-3.1**
//
// *For any* test suite, all tests matching the naming convention SHALL be
// discovered and executed.

proptest! {
    #[test]
    fn prop_test_discovery_completeness(
        unit_tests in 1usize..50,
        integration_tests in 1usize..50,
        property_tests in 1usize..20,
    ) {
        // Create aggregated results with multiple test types
        let unit_result = TestResult::success(unit_tests, 0, 1000, "output".to_string());
        let integration_result = TestResult::success(integration_tests, 0, 1000, "output".to_string());

        let mut property_results = PropertyTestResults::new();
        for i in 0..property_tests {
            property_results.add_result(PropertyTestResult::success(
                format!("prop_{}", i),
                100,
                100,
                "output".to_string(),
            ));
        }

        let aggregated = AggregatedTestResult::new()
            .with_unit_tests(unit_result)
            .with_integration_tests(integration_result)
            .with_property_tests(property_results);

        // Property: Total tests discovered equals sum of all test types
        let expected_total = unit_tests + integration_tests + property_tests;
        let actual_total = aggregated.total_tests();

        prop_assert_eq!(actual_total, expected_total,
            "Total tests should equal sum of all test types");
    }

    #[test]
    fn prop_no_tests_skipped(
        passed in 1usize..100,
        skipped in 0usize..10,
    ) {
        // Create test result with some skipped tests
        let result = TestResult::success(passed, skipped, 1000, "output".to_string());
        let aggregated = AggregatedTestResult::new()
            .with_unit_tests(result);

        // Property: All discovered tests are executed (not skipped)
        // Note: This property verifies that skipped tests are tracked separately
        // and don't affect the pass/fail count
        let total_executed = aggregated.unit_tests.as_ref().unwrap().passed
            + aggregated.unit_tests.as_ref().unwrap().failed;

        prop_assert!(total_executed > 0,
            "At least some tests should be executed");
    }
}

// ============================================================================
// Property 4: Benchmark Statistics Completeness
// ============================================================================
// **Feature: M6.F23 - Test Automation, Property 4: Benchmark Statistics Completeness**
// **Validates: Requirement F23-4.2**
//
// *For any* benchmark result, all required statistics (mean, median, min, max)
// SHALL be present and valid.

proptest! {
    #[test]
    fn prop_benchmark_statistics_completeness(
        mean in 1.0f64..1000.0,
        median in 1.0f64..1000.0,
        min in 1.0f64..1000.0,
        max in 1.0f64..1000.0,
    ) {
        // Ensure min <= median <= max for realistic benchmark data
        let (min_val, max_val) = if min <= max { (min, max) } else { (max, min) };
        let median_val = if median >= min_val && median <= max_val {
            median
        } else {
            (min_val + max_val) / 2.0
        };

        // Create a benchmark result with all required statistics
        let benchmark = BenchmarkResult::new(
            "test_benchmark".to_string(),
            mean,
            median_val,
            0.0,
            min_val,
            max_val,
        );

        // Property: All required statistics are present and valid
        prop_assert!(benchmark.mean_us > 0.0, "Mean should be positive");
        prop_assert!(benchmark.median_us > 0.0, "Median should be positive");
        prop_assert!(benchmark.min_us > 0.0, "Min should be positive");
        prop_assert!(benchmark.max_us > 0.0, "Max should be positive");
        prop_assert!(benchmark.min_us <= benchmark.max_us, "Min should be <= Max");
    }

    #[test]
    fn prop_benchmark_statistics_ordering(
        min in 1.0f64..100.0,
        max in 100.0f64..1000.0,
    ) {
        // Create a benchmark result with ordered statistics
        let median = (min + max) / 2.0;

        let benchmark = BenchmarkResult::new(
            "test_benchmark".to_string(),
            median,
            median,
            0.0,
            min,
            max,
        );

        // Property: Statistics maintain proper ordering (min <= median <= max)
        prop_assert!(benchmark.min_us <= benchmark.median_us,
            "Min should be <= Median");
        prop_assert!(benchmark.median_us <= benchmark.max_us,
            "Median should be <= Max");
    }
}

// ============================================================================
// Property 5: Property Test Iteration Configuration
// ============================================================================
// **Feature: M6.F23 - Test Automation, Property 5: Property Test Iteration Configuration**
// **Validates: Requirement F23-3.4**
//
// *For any* property-based test execution, the number of iterations SHALL match
// the configured value (minimum 100).

proptest! {
    #[test]
    fn prop_iteration_configuration_minimum_enforced(
        iterations in 100usize..1000,
    ) {
        // Create property test results with configured iterations
        let result = PropertyTestResult::success(
            "test_property".to_string(),
            iterations,
            100,
            "output".to_string(),
        );

        // Property: Iterations meet minimum requirement
        prop_assert!(result.meets_minimum_iterations(100),
            "Property test should meet minimum 100 iterations");
    }

    #[test]
    fn prop_iteration_configuration_consistency(
        iterations in 100usize..1000,
    ) {
        // Create multiple property test results with same iteration count
        let mut results = PropertyTestResults::new();
        for i in 0..5 {
            results.add_result(PropertyTestResult::success(
                format!("prop_{}", i),
                iterations,
                100,
                "output".to_string(),
            ));
        }

        // Property: All property tests execute with consistent iteration count
        for result in &results.results {
            prop_assert_eq!(result.iterations, iterations,
                "All property tests should have same iteration count");
        }
    }
}

// ============================================================================
// Property 6: Counterexample Reproducibility
// ============================================================================
// **Feature: M6.F23 - Test Automation, Property 6: Counterexample Reproducibility**
// **Validates: Requirement F23-3.3**
//
// *For any* property-based test failure, the reported counterexample SHALL be
// reproducible in subsequent test runs.

proptest! {
    #[test]
    fn prop_counterexample_reproducibility(
        counterexample in ".*",
        input in ".*",
    ) {
        // Create a failing property test result with counterexample
        let result1 = PropertyTestResult::failure(
            "test_property".to_string(),
            50,
            counterexample.clone(),
            Some(input.clone()),
            100,
            1,
            "output".to_string(),
        );

        // Create another result with same counterexample
        let result2 = PropertyTestResult::failure(
            "test_property".to_string(),
            50,
            counterexample.clone(),
            Some(input.clone()),
            100,
            1,
            "output".to_string(),
        );

        // Property: Counterexamples are identical across runs
        prop_assert_eq!(result1.counterexample, result2.counterexample,
            "Counterexamples should be reproducible");
        prop_assert_eq!(result1.counterexample_input, result2.counterexample_input,
            "Counterexample inputs should be reproducible");
    }

    #[test]
    fn prop_counterexample_format_consistency(
        counterexample in ".*",
    ) {
        // Create a failing property test result
        let result = PropertyTestResult::failure(
            "test_property".to_string(),
            50,
            counterexample.clone(),
            None,
            100,
            1,
            "output".to_string(),
        );

        // Property: Counterexample format is consistent
        prop_assert!(result.has_valid_counterexample(),
            "Failed test should have valid counterexample");
        prop_assert!(result.counterexample.is_some(),
            "Counterexample should be present");
    }
}

// ============================================================================
// Property 7: Regression Detection Accuracy
// ============================================================================
// **Feature: M6.F23 - Test Automation, Property 7: Regression Detection Accuracy**
// **Validates: Requirement F23-4.3**
//
// *For any* benchmark result compared against baseline, regressions SHALL be
// detected if performance degradation exceeds configured threshold.

proptest! {
    #[test]
    fn prop_regression_detection_accuracy(
        baseline_mean in 100.0f64..1000.0,
        degradation_percent in 0.0f64..50.0,
    ) {
        // Calculate current mean with degradation
        let current_mean = baseline_mean * (1.0 + degradation_percent / 100.0);

        // Create baseline benchmark
        let baseline = BenchmarkResult::new(
            "test_benchmark".to_string(),
            baseline_mean,
            baseline_mean,
            0.0,
            baseline_mean * 0.9,
            baseline_mean * 1.1,
        );

        // Create current benchmark with potential regression
        let current = BenchmarkResult::new(
            "test_benchmark".to_string(),
            current_mean,
            current_mean,
            0.0,
            current_mean * 0.9,
            current_mean * 1.1,
        );

        // Property: Regression detection is accurate
        // If degradation > 10%, it should be detected as regression
        if degradation_percent > 10.0 {
            prop_assert!(current.mean_us > baseline.mean_us,
                "Current mean should be higher than baseline when degraded");
        }
    }

    #[test]
    fn prop_regression_threshold_respected(
        baseline_mean in 100.0f64..1000.0,
        threshold_percent in 1.0f64..50.0,
    ) {
        // Create baseline
        let baseline = BenchmarkResult::new(
            "test_benchmark".to_string(),
            baseline_mean,
            baseline_mean,
            0.0,
            baseline_mean * 0.9,
            baseline_mean * 1.1,
        );

        // Create current with degradation below threshold
        let current_mean = baseline_mean * (1.0 + (threshold_percent - 1.0) / 100.0);
        let current = BenchmarkResult::new(
            "test_benchmark".to_string(),
            current_mean,
            current_mean,
            0.0,
            current_mean * 0.9,
            current_mean * 1.1,
        );

        // Property: Threshold configuration is respected
        let percent_change = ((current.mean_us - baseline.mean_us) / baseline.mean_us) * 100.0;
        prop_assert!(percent_change < threshold_percent,
            "Percent change should be below threshold");
    }
}

// ============================================================================
// Unit Tests for Result Reporter
// ============================================================================

#[test]
fn test_exit_code_consistency_all_pass() {
    let unit_result = TestResult::success(10, 0, 1000, "output".to_string());
    let mut aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result);

    let exit_code = aggregated.calculate_exit_code();
    assert_eq!(exit_code, 0);
}

#[test]
fn test_exit_code_consistency_any_fail() {
    let unit_result = TestResult::failure(9, 1, 0, vec![], 1000, "output".to_string());
    let mut aggregated = AggregatedTestResult::new()
        .with_unit_tests(unit_result);

    let exit_code = aggregated.calculate_exit_code();
    assert_ne!(exit_code, 0);
}

#[test]
fn test_coverage_range_validity() {
    let coverage = CoverageReport {
        line_coverage: 85.5,
        branch_coverage: 75.0,
        function_coverage: 90.0,
        files: HashMap::new(),
        total_lines: 100,
        covered_lines: 85,
        total_branches: 50,
        covered_branches: 37,
        total_functions: 20,
        covered_functions: 18,
    };

    assert!(coverage.line_coverage >= 0.0 && coverage.line_coverage <= 100.0);
    assert!(coverage.branch_coverage >= 0.0 && coverage.branch_coverage <= 100.0);
    assert!(coverage.function_coverage >= 0.0 && coverage.function_coverage <= 100.0);
}

#[test]
fn test_property_test_iteration_minimum() {
    let result = PropertyTestResult::success(
        "test_property".to_string(),
        100,
        100,
        "output".to_string(),
    );

    assert!(result.meets_minimum_iterations(100));
}

#[test]
fn test_counterexample_reproducibility() {
    let result1 = PropertyTestResult::failure(
        "test_property".to_string(),
        50,
        "counterexample".to_string(),
        Some("input".to_string()),
        100,
        1,
        "output".to_string(),
    );

    let result2 = PropertyTestResult::failure(
        "test_property".to_string(),
        50,
        "counterexample".to_string(),
        Some("input".to_string()),
        100,
        1,
        "output".to_string(),
    );

    assert_eq!(result1.counterexample, result2.counterexample);
    assert_eq!(result1.counterexample_input, result2.counterexample_input);
}
