//! Property-based tests for regression detection
//!
//! **Feature: f16-benchmarks, Property 5: Regression Detection Threshold**
//! **Validates: Requirements F16-4.3**
//!
//! **Feature: f16-benchmarks, Property 6: Regression Reporting**
//! **Validates: Requirements F16-4.4**

use workspace_tools::infrastructure::benchmarking::prelude::*;

// ============================================================================
// Property 5: Regression Detection Threshold
// ============================================================================
//
// **Property**: *For any* benchmark result compared against a baseline,
// performance changes exceeding 5% SHALL be flagged as potential regressions.
// Changes within 5% are considered acceptable variance.
//
// **Validates: Requirements F16-4.3**
//
// Test Strategy: Create baselines with various benchmark results and compare
// against current results with different change percentages to verify that
// the 5% threshold is correctly applied.

#[test]
fn property_regression_detection_threshold_exceeds_5_percent() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));
    baseline.add_result(BenchmarkResult::new(
        "core/generation".to_string(),
        5000.0,
        4950.0,
        200.0,
        4500.0,
        5500.0,
    ));

    // Create current results with 6% slowdown (exceeds 5% threshold)
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1060.0, // 6% slower
            1010.0,
            50.0,
            960.0,
            1160.0,
        ),
        BenchmarkResult::new(
            "core/generation".to_string(),
            5300.0, // 6% slower
            5250.0,
            200.0,
            4800.0,
            5800.0,
        ),
    ];

    let result = detect_regressions(&baseline, &current_results, 5.0);

    // All benchmarks should be flagged as regressions
    assert_eq!(
        result.regression_count, 2,
        "All benchmarks with 6% slowdown should be flagged as regressions"
    );

    // Verify each regression report has is_regression = true
    for report in result.regressions() {
        assert!(
            report.is_regression,
            "Regression report should have is_regression = true"
        );
        assert!(
            report.change_percent > 5.0,
            "Regression change should exceed 5% threshold"
        );
    }
}

#[test]
fn property_regression_detection_threshold_within_5_percent() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));

    // Create current results with 3% slowdown (within 5% threshold)
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1030.0, // 3% slower
            980.0,
            50.0,
            930.0,
            1130.0,
        ),
    ];

    let result = detect_regressions(&baseline, &current_results, 5.0);

    // No benchmarks should be flagged as regressions
    assert_eq!(
        result.regression_count, 0,
        "Benchmarks with 3% slowdown should not be flagged as regressions"
    );

    // All should be stable
    assert_eq!(
        result.stable_count, 1,
        "All benchmarks within threshold should be stable"
    );
}

#[test]
fn property_regression_detection_threshold_exactly_5_percent() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));

    // Create current results with exactly 5% slowdown (boundary case)
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1050.0, // exactly 5% slower
            1000.0,
            50.0,
            950.0,
            1150.0,
        ),
    ];

    let result = detect_regressions(&baseline, &current_results, 5.0);

    // At exactly 5%, should not be flagged as regression (threshold is >5%)
    assert_eq!(
        result.regression_count, 0,
        "Benchmarks with exactly 5% slowdown should not be flagged as regressions"
    );
}

// ============================================================================
// Property 6: Regression Reporting
// ============================================================================
//
// **Property**: *For any* benchmark that has degraded compared to baseline
// (exceeding 5% threshold), the system SHALL generate a clear report
// indicating which operations have degraded and provide optimization suggestions.
//
// **Validates: Requirements F16-4.4**
//
// Test Strategy: Create baselines and current results with regressions,
// generate reports, and verify that all regressions are reported with
// appropriate suggestions and formatting.

#[test]
fn property_regression_reporting_with_regressions() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));

    // Create current results with 10% slowdown
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1100.0, // 10% slower
            1050.0,
            50.0,
            1000.0,
            1200.0,
        ),
    ];

    let detection_result = detect_regressions(&baseline, &current_results, 5.0);

    // Verify all regressions have suggestions
    for regression in detection_result.regressions() {
        assert!(
            !regression.suggestion.is_empty(),
            "Regression should have a suggestion"
        );
        assert!(
            regression.suggestion.contains("degraded") || regression.suggestion.contains("profiling"),
            "Suggestion should mention degradation or profiling"
        );
    }

    // Generate report and verify it contains regression information
    let report_output = generate_report(&detection_result);

    assert_eq!(
        report_output.regressions.len(), 1,
        "Report should contain all regressions"
    );

    assert_eq!(
        report_output.summary.overall_status, "FAIL",
        "Report status should be FAIL when regressions exist"
    );

    // Verify each formatted report has all required fields
    for formatted_report in &report_output.regressions {
        assert!(
            !formatted_report.name.is_empty(),
            "Report should have benchmark name"
        );
        assert!(
            !formatted_report.baseline_formatted.is_empty(),
            "Report should have formatted baseline"
        );
        assert!(
            !formatted_report.current_formatted.is_empty(),
            "Report should have formatted current"
        );
        assert!(
            !formatted_report.change_formatted.is_empty(),
            "Report should have formatted change"
        );
        assert_eq!(
            formatted_report.status, "REGRESSION",
            "Report status should be REGRESSION"
        );
        assert!(
            !formatted_report.suggestion.is_empty(),
            "Report should have suggestion"
        );
    }
}

#[test]
fn property_regression_reporting_with_improvements() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));

    // Create current results with 10% improvement
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            900.0, // 10% faster
            850.0,
            40.0,
            800.0,
            950.0,
        ),
    ];

    let detection_result = detect_regressions(&baseline, &current_results, 5.0);

    // Verify all improvements have suggestions
    for improvement in detection_result.improvements() {
        assert!(
            !improvement.suggestion.is_empty(),
            "Improvement should have a suggestion"
        );
        assert!(
            improvement.suggestion.contains("improved") || improvement.suggestion.contains("optimization"),
            "Suggestion should mention improvement or optimization"
        );
    }

    // Generate report and verify it contains improvement information
    let report_output = generate_report(&detection_result);

    assert_eq!(
        report_output.improvements.len(), 1,
        "Report should contain all improvements"
    );

    assert_eq!(
        report_output.summary.overall_status, "PASS",
        "Report status should be PASS when only improvements exist"
    );

    // Verify each formatted report has correct status
    for formatted_report in &report_output.improvements {
        assert_eq!(
            formatted_report.status, "IMPROVEMENT",
            "Report status should be IMPROVEMENT"
        );
    }
}

#[test]
fn property_regression_reporting_with_stable_benchmarks() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));

    // Create current results with 2% slowdown (within 5% threshold)
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1020.0, // 2% slower
            970.0,
            50.0,
            920.0,
            1120.0,
        ),
    ];

    let detection_result = detect_regressions(&baseline, &current_results, 5.0);

    // Verify no regressions or improvements
    assert_eq!(
        detection_result.regression_count, 0,
        "Should have no regressions"
    );
    assert_eq!(
        detection_result.improvement_count, 0,
        "Should have no improvements"
    );

    // Generate report and verify it contains stable information
    let report_output = generate_report(&detection_result);

    assert_eq!(
        report_output.stable.len(), 1,
        "Report should contain all stable benchmarks"
    );

    assert_eq!(
        report_output.summary.overall_status, "PASS",
        "Report status should be PASS when all benchmarks are stable"
    );

    // Verify each formatted report has correct status
    for formatted_report in &report_output.stable {
        assert_eq!(
            formatted_report.status, "STABLE",
            "Report status should be STABLE"
        );
    }
}

#[test]
fn property_regression_reporting_mixed_results() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));
    baseline.add_result(BenchmarkResult::new(
        "core/generation".to_string(),
        5000.0,
        4950.0,
        200.0,
        4500.0,
        5500.0,
    ));
    baseline.add_result(BenchmarkResult::new(
        "infrastructure/validation".to_string(),
        2000.0,
        1950.0,
        100.0,
        1800.0,
        2200.0,
    ));

    // Create current results with mixed changes
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1100.0, // 10% slower (regression)
            1050.0,
            50.0,
            1000.0,
            1200.0,
        ),
        BenchmarkResult::new(
            "core/generation".to_string(),
            4500.0, // 10% faster (improvement)
            4450.0,
            180.0,
            4000.0,
            5000.0,
        ),
        BenchmarkResult::new(
            "infrastructure/validation".to_string(),
            2030.0, // 1.5% slower (stable)
            1980.0,
            100.0,
            1830.0,
            2230.0,
        ),
    ];

    let detection_result = detect_regressions(&baseline, &current_results, 5.0);

    // Verify counts
    assert_eq!(detection_result.regression_count, 1, "Should have 1 regression");
    assert_eq!(detection_result.improvement_count, 1, "Should have 1 improvement");
    assert_eq!(detection_result.stable_count, 1, "Should have 1 stable");

    // Generate report and verify it contains all categories
    let report_output = generate_report(&detection_result);

    assert_eq!(report_output.regressions.len(), 1, "Should have 1 regression");
    assert_eq!(report_output.improvements.len(), 1, "Should have 1 improvement");
    assert_eq!(report_output.stable.len(), 1, "Should have 1 stable");

    assert_eq!(
        report_output.summary.overall_status, "FAIL",
        "Report status should be FAIL when regressions exist"
    );
}

#[test]
fn property_regression_reporting_console_format() {
    // Create baseline
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);
    baseline.add_result(BenchmarkResult::new(
        "cli/startup".to_string(),
        1000.0,
        950.0,
        50.0,
        900.0,
        1100.0,
    ));

    // Create current results with regression
    let current_results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1100.0, // 10% slower
            1050.0,
            50.0,
            1000.0,
            1200.0,
        ),
    ];

    let detection_result = detect_regressions(&baseline, &current_results, 5.0);
    let report_output = generate_report(&detection_result);
    let console_report = format_console_report(&report_output);

    // Verify console report contains expected content
    assert!(
        console_report.contains("BENCHMARK REGRESSION REPORT"),
        "Report should have title"
    );
    assert!(
        console_report.contains("FAIL"),
        "Report should show FAIL status"
    );
    assert!(
        console_report.contains("REGRESSIONS DETECTED"),
        "Report should have regressions section"
    );
    assert!(
        console_report.contains("cli/startup"),
        "Report should contain benchmark name"
    );
    assert!(
        console_report.contains("+10.00%"),
        "Report should show percentage change"
    );
}
