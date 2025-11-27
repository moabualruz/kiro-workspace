//! Regression detection for benchmark results
//!
//! This module provides functionality to detect performance regressions by comparing
//! current benchmark results against baseline metrics with a configurable threshold.

use super::baseline::{Baseline, BenchmarkResult};
use serde::{Deserialize, Serialize};

/// A regression report for a single benchmark
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RegressionReport {
    /// Name of the benchmark
    pub benchmark_name: String,
    /// Baseline mean time in microseconds
    pub baseline_mean_us: f64,
    /// Current mean time in microseconds
    pub current_mean_us: f64,
    /// Percentage change (positive = slower, negative = faster)
    pub change_percent: f64,
    /// Whether this is a regression (change > threshold)
    pub is_regression: bool,
    /// Optimization suggestion for regressions
    pub suggestion: String,
}

impl RegressionReport {
    /// Create a new regression report
    pub fn new(
        benchmark_name: String,
        baseline_mean_us: f64,
        current_mean_us: f64,
        change_percent: f64,
        is_regression: bool,
        suggestion: String,
    ) -> Self {
        Self {
            benchmark_name,
            baseline_mean_us,
            current_mean_us,
            change_percent,
            is_regression,
            suggestion,
        }
    }
}

/// Regression detection result containing all comparisons
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RegressionDetectionResult {
    /// All regression reports (regressions, improvements, and stable)
    pub reports: Vec<RegressionReport>,
    /// Number of regressions detected
    pub regression_count: usize,
    /// Number of improvements detected
    pub improvement_count: usize,
    /// Number of stable benchmarks
    pub stable_count: usize,
}

impl RegressionDetectionResult {
    /// Create a new regression detection result
    pub fn new(reports: Vec<RegressionReport>) -> Self {
        let regression_count = reports.iter().filter(|r| r.is_regression && r.change_percent > 0.0).count();
        let improvement_count = reports.iter().filter(|r| !r.is_regression && r.change_percent < 0.0).count();
        let stable_count = reports.iter().filter(|r| !r.is_regression && r.change_percent.abs() <= 5.0).count();

        Self {
            reports,
            regression_count,
            improvement_count,
            stable_count,
        }
    }

    /// Get only the regression reports
    pub fn regressions(&self) -> Vec<&RegressionReport> {
        self.reports
            .iter()
            .filter(|r| r.is_regression && r.change_percent > 0.0)
            .collect()
    }

    /// Get only the improvement reports
    pub fn improvements(&self) -> Vec<&RegressionReport> {
        self.reports
            .iter()
            .filter(|r| !r.is_regression && r.change_percent < 0.0)
            .collect()
    }

    /// Get only the stable reports
    pub fn stable(&self) -> Vec<&RegressionReport> {
        self.reports
            .iter()
            .filter(|r| !r.is_regression && r.change_percent.abs() <= 5.0)
            .collect()
    }
}

/// Detect regressions by comparing current results against baseline
///
/// # Arguments
///
/// * `baseline` - The baseline to compare against
/// * `current_results` - Current benchmark results
/// * `threshold_percent` - Regression threshold as a percentage (default 5.0)
///
/// # Returns
///
/// A RegressionDetectionResult containing all comparisons
pub fn detect_regressions(
    baseline: &Baseline,
    current_results: &[BenchmarkResult],
    threshold_percent: f64,
) -> RegressionDetectionResult {
    let mut reports = Vec::new();

    for current in current_results {
        if let Some(baseline_result) = baseline.get_result(&current.name) {
            let change_percent = calculate_change_percent(baseline_result.mean_us, current.mean_us);
            let is_regression = change_percent > threshold_percent;

            let suggestion = if is_regression {
                format!(
                    "Performance degraded by {:.2}%. Consider profiling to identify bottlenecks.",
                    change_percent
                )
            } else if change_percent < -threshold_percent {
                format!(
                    "Performance improved by {:.2}%. Consider documenting optimization.",
                    -change_percent
                )
            } else {
                "Performance is stable within acceptable variance.".to_string()
            };

            reports.push(RegressionReport::new(
                current.name.clone(),
                baseline_result.mean_us,
                current.mean_us,
                change_percent,
                is_regression,
                suggestion,
            ));
        }
    }

    RegressionDetectionResult::new(reports)
}

/// Calculate percentage change from baseline to current
///
/// # Arguments
///
/// * `baseline_value` - The baseline value
/// * `current_value` - The current value
///
/// # Returns
///
/// Percentage change (positive = increase, negative = decrease)
fn calculate_change_percent(baseline_value: f64, current_value: f64) -> f64 {
    if baseline_value == 0.0 {
        return 0.0;
    }
    ((current_value - baseline_value) / baseline_value) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_baseline() -> Baseline {
        let metadata = super::super::baseline::BaselineMetadata::new(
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
        baseline
    }

    #[test]
    fn test_calculate_change_percent_increase() {
        let change = calculate_change_percent(1000.0, 1100.0);
        assert!((change - 10.0).abs() < 0.01);
    }

    #[test]
    fn test_calculate_change_percent_decrease() {
        let change = calculate_change_percent(1000.0, 900.0);
        assert!((change - (-10.0)).abs() < 0.01);
    }

    #[test]
    fn test_calculate_change_percent_no_change() {
        let change = calculate_change_percent(1000.0, 1000.0);
        assert!((change - 0.0).abs() < 0.01);
    }

    #[test]
    fn test_regression_report_creation() {
        let report = RegressionReport::new(
            "cli/startup".to_string(),
            1000.0,
            1100.0,
            10.0,
            true,
            "Performance degraded by 10.00%. Consider profiling to identify bottlenecks.".to_string(),
        );

        assert_eq!(report.benchmark_name, "cli/startup");
        assert_eq!(report.baseline_mean_us, 1000.0);
        assert_eq!(report.current_mean_us, 1100.0);
        assert_eq!(report.change_percent, 10.0);
        assert!(report.is_regression);
    }

    #[test]
    fn test_detect_regressions_with_regression() {
        let baseline = create_test_baseline();
        let current_results = vec![
            BenchmarkResult::new(
                "cli/startup".to_string(),
                1100.0, // 10% slower
                1050.0,
                50.0,
                1000.0,
                1200.0,
            ),
            BenchmarkResult::new(
                "core/generation".to_string(),
                5000.0, // no change
                4950.0,
                200.0,
                4500.0,
                5500.0,
            ),
        ];

        let result = detect_regressions(&baseline, &current_results, 5.0);

        assert_eq!(result.regression_count, 1);
        assert_eq!(result.improvement_count, 0);
        assert_eq!(result.reports.len(), 2);

        let regression = result.regressions()[0];
        assert_eq!(regression.benchmark_name, "cli/startup");
        assert!((regression.change_percent - 10.0).abs() < 0.01);
        assert!(regression.is_regression);
    }

    #[test]
    fn test_detect_regressions_with_improvement() {
        let baseline = create_test_baseline();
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

        let result = detect_regressions(&baseline, &current_results, 5.0);

        assert_eq!(result.regression_count, 0);
        assert_eq!(result.improvement_count, 1);

        let improvement = result.improvements()[0];
        assert_eq!(improvement.benchmark_name, "cli/startup");
        assert!(improvement.change_percent < 0.0);
        assert!(!improvement.is_regression);
    }

    #[test]
    fn test_detect_regressions_within_threshold() {
        let baseline = create_test_baseline();
        let current_results = vec![
            BenchmarkResult::new(
                "cli/startup".to_string(),
                1030.0, // 3% slower (within 5% threshold)
                980.0,
                50.0,
                930.0,
                1130.0,
            ),
        ];

        let result = detect_regressions(&baseline, &current_results, 5.0);

        assert_eq!(result.regression_count, 0);
        assert_eq!(result.stable_count, 1);

        let stable = result.stable()[0];
        assert!(!stable.is_regression);
    }

    #[test]
    fn test_detect_regressions_exceeds_threshold() {
        let baseline = create_test_baseline();
        let current_results = vec![
            BenchmarkResult::new(
                "cli/startup".to_string(),
                1060.0, // 6% slower (exceeds 5% threshold)
                1010.0,
                50.0,
                960.0,
                1160.0,
            ),
        ];

        let result = detect_regressions(&baseline, &current_results, 5.0);

        assert_eq!(result.regression_count, 1);
        let regression = result.regressions()[0];
        assert!(regression.is_regression);
    }

    #[test]
    fn test_regression_detection_result_counts() {
        let reports = vec![
            RegressionReport::new(
                "bench1".to_string(),
                1000.0,
                1100.0,
                10.0,
                true,
                "Regression".to_string(),
            ),
            RegressionReport::new(
                "bench2".to_string(),
                1000.0,
                900.0,
                -10.0,
                false,
                "Improvement".to_string(),
            ),
            RegressionReport::new(
                "bench3".to_string(),
                1000.0,
                1020.0,
                2.0,
                false,
                "Stable".to_string(),
            ),
        ];

        let result = RegressionDetectionResult::new(reports);

        assert_eq!(result.regression_count, 1);
        assert_eq!(result.improvement_count, 1);
        assert_eq!(result.stable_count, 1);
    }

    #[test]
    fn test_detect_regressions_missing_baseline() {
        let baseline = create_test_baseline();
        let current_results = vec![
            BenchmarkResult::new(
                "unknown/benchmark".to_string(),
                1000.0,
                1100.0,
                50.0,
                900.0,
                1200.0,
            ),
        ];

        let result = detect_regressions(&baseline, &current_results, 5.0);

        // Should not include benchmarks not in baseline
        assert_eq!(result.reports.len(), 0);
    }
}
