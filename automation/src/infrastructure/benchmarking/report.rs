//! Report generation for benchmark results and regression analysis
//!
//! This module provides functionality to generate human-readable reports from
//! benchmark results and regression detection data.

use super::regression::{RegressionDetectionResult, RegressionReport};
use serde::{Deserialize, Serialize};

/// A formatted benchmark report with timing units applied
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FormattedReport {
    /// Benchmark name
    pub name: String,
    /// Baseline time with units (e.g., "1.25 ms")
    pub baseline_formatted: String,
    /// Current time with units (e.g., "1.38 ms")
    pub current_formatted: String,
    /// Change percentage (e.g., "10.4%")
    pub change_formatted: String,
    /// Status: "REGRESSION", "IMPROVEMENT", or "STABLE"
    pub status: String,
    /// Optimization suggestion
    pub suggestion: String,
}

/// Complete regression report with all benchmarks categorized
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RegressionReportOutput {
    /// Formatted reports for regressions
    pub regressions: Vec<FormattedReport>,
    /// Formatted reports for improvements
    pub improvements: Vec<FormattedReport>,
    /// Formatted reports for stable benchmarks
    pub stable: Vec<FormattedReport>,
    /// Summary statistics
    pub summary: ReportSummary,
}

/// Summary statistics for a regression report
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReportSummary {
    /// Total number of benchmarks
    pub total_benchmarks: usize,
    /// Number of regressions
    pub regression_count: usize,
    /// Number of improvements
    pub improvement_count: usize,
    /// Number of stable benchmarks
    pub stable_count: usize,
    /// Overall status: "PASS" if no regressions, "FAIL" if regressions exist
    pub overall_status: String,
}

/// Format a timing value in microseconds to a human-readable string with appropriate units
///
/// # Arguments
///
/// * `microseconds` - Time in microseconds
///
/// # Returns
///
/// A formatted string with appropriate units (µs, ms, or s)
pub fn format_timing(microseconds: f64) -> String {
    if microseconds < 1000.0 {
        // Microseconds
        format!("{:.2} µs", microseconds)
    } else if microseconds < 1_000_000.0 {
        // Milliseconds
        format!("{:.2} ms", microseconds / 1000.0)
    } else {
        // Seconds
        format!("{:.2} s", microseconds / 1_000_000.0)
    }
}

/// Generate a formatted report from regression detection results
///
/// # Arguments
///
/// * `detection_result` - The regression detection result
///
/// # Returns
///
/// A formatted regression report output
pub fn generate_report(detection_result: &RegressionDetectionResult) -> RegressionReportOutput {
    let mut regressions = Vec::new();
    let mut improvements = Vec::new();
    let mut stable = Vec::new();

    for report in &detection_result.reports {
        let formatted = format_regression_report(report);

        if report.is_regression && report.change_percent > 0.0 {
            regressions.push(formatted);
        } else if !report.is_regression && report.change_percent < 0.0 {
            improvements.push(formatted);
        } else {
            stable.push(formatted);
        }
    }

    let summary = ReportSummary {
        total_benchmarks: detection_result.reports.len(),
        regression_count: detection_result.regression_count,
        improvement_count: detection_result.improvement_count,
        stable_count: detection_result.stable_count,
        overall_status: if detection_result.regression_count > 0 {
            "FAIL".to_string()
        } else {
            "PASS".to_string()
        },
    };

    RegressionReportOutput {
        regressions,
        improvements,
        stable,
        summary,
    }
}

/// Format a single regression report with timing units
fn format_regression_report(report: &RegressionReport) -> FormattedReport {
    let baseline_formatted = format_timing(report.baseline_mean_us);
    let current_formatted = format_timing(report.current_mean_us);
    let change_formatted = format!("{:+.2}%", report.change_percent);

    let status = if report.is_regression && report.change_percent > 0.0 {
        "REGRESSION".to_string()
    } else if !report.is_regression && report.change_percent < 0.0 {
        "IMPROVEMENT".to_string()
    } else {
        "STABLE".to_string()
    };

    FormattedReport {
        name: report.benchmark_name.clone(),
        baseline_formatted,
        current_formatted,
        change_formatted,
        status,
        suggestion: report.suggestion.clone(),
    }
}

/// Generate a console-friendly text report
///
/// # Arguments
///
/// * `report_output` - The regression report output
///
/// # Returns
///
/// A formatted string suitable for console output
pub fn format_console_report(report_output: &RegressionReportOutput) -> String {
    let mut output = String::new();

    // Header
    output.push_str("╔════════════════════════════════════════════════════════════════╗\n");
    output.push_str("║              BENCHMARK REGRESSION REPORT                       ║\n");
    output.push_str("╚════════════════════════════════════════════════════════════════╝\n\n");

    // Summary
    output.push_str(&format!(
        "Overall Status: {}\n",
        if report_output.summary.overall_status == "PASS" {
            "✓ PASS"
        } else {
            "✗ FAIL"
        }
    ));
    output.push_str(&format!(
        "Total Benchmarks: {} | Regressions: {} | Improvements: {} | Stable: {}\n\n",
        report_output.summary.total_benchmarks,
        report_output.summary.regression_count,
        report_output.summary.improvement_count,
        report_output.summary.stable_count
    ));

    // Regressions
    if !report_output.regressions.is_empty() {
        output.push_str("⚠️  REGRESSIONS DETECTED:\n");
        output.push_str("─────────────────────────────────────────────────────────────\n");
        for report in &report_output.regressions {
            output.push_str(&format!(
                "  {} ({})\n",
                report.name, report.status
            ));
            output.push_str(&format!(
                "    Baseline: {} → Current: {} ({})\n",
                report.baseline_formatted, report.current_formatted, report.change_formatted
            ));
            output.push_str(&format!("    💡 {}\n\n", report.suggestion));
        }
    }

    // Improvements
    if !report_output.improvements.is_empty() {
        output.push_str("✨ IMPROVEMENTS DETECTED:\n");
        output.push_str("─────────────────────────────────────────────────────────────\n");
        for report in &report_output.improvements {
            output.push_str(&format!(
                "  {} ({})\n",
                report.name, report.status
            ));
            output.push_str(&format!(
                "    Baseline: {} → Current: {} ({})\n",
                report.baseline_formatted, report.current_formatted, report.change_formatted
            ));
            output.push_str(&format!("    💡 {}\n\n", report.suggestion));
        }
    }

    // Stable
    if !report_output.stable.is_empty() {
        output.push_str("✓ STABLE BENCHMARKS:\n");
        output.push_str("─────────────────────────────────────────────────────────────\n");
        for report in &report_output.stable {
            output.push_str(&format!(
                "  {} ({})\n",
                report.name, report.status
            ));
            output.push_str(&format!(
                "    Baseline: {} → Current: {} ({})\n",
                report.baseline_formatted, report.current_formatted, report.change_formatted
            ));
        }
        output.push_str("\n");
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::benchmarking::baseline::{Baseline, BaselineMetadata, BenchmarkResult};
    use crate::infrastructure::benchmarking::regression::{detect_regressions, RegressionReport};

    #[test]
    fn test_format_timing_microseconds() {
        let formatted = format_timing(500.0);
        assert_eq!(formatted, "500.00 µs");
    }

    #[test]
    fn test_format_timing_milliseconds() {
        let formatted = format_timing(5000.0);
        assert_eq!(formatted, "5.00 ms");
    }

    #[test]
    fn test_format_timing_seconds() {
        let formatted = format_timing(5_000_000.0);
        assert_eq!(formatted, "5.00 s");
    }

    #[test]
    fn test_format_timing_boundary_microseconds_to_milliseconds() {
        let formatted = format_timing(999.0);
        assert_eq!(formatted, "999.00 µs");

        let formatted = format_timing(1001.0);
        assert_eq!(formatted, "1.00 ms");
    }

    #[test]
    fn test_format_regression_report() {
        let report = RegressionReport::new(
            "cli/startup".to_string(),
            1000.0,
            1100.0,
            10.0,
            true,
            "Performance degraded by 10.00%. Consider profiling to identify bottlenecks.".to_string(),
        );

        let formatted = format_regression_report(&report);

        assert_eq!(formatted.name, "cli/startup");
        assert_eq!(formatted.baseline_formatted, "1.00 ms");
        assert_eq!(formatted.current_formatted, "1.10 ms");
        assert_eq!(formatted.change_formatted, "+10.00%");
        assert_eq!(formatted.status, "REGRESSION");
    }

    #[test]
    fn test_generate_report_with_regressions() {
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
        ];

        let detection_result = RegressionDetectionResult::new(reports);
        let report_output = generate_report(&detection_result);

        assert_eq!(report_output.regressions.len(), 1);
        assert_eq!(report_output.improvements.len(), 1);
        assert_eq!(report_output.stable.len(), 0);
        assert_eq!(report_output.summary.overall_status, "FAIL");
    }

    #[test]
    fn test_generate_report_all_stable() {
        let reports = vec![
            RegressionReport::new(
                "bench1".to_string(),
                1000.0,
                1020.0,
                2.0,
                false,
                "Stable".to_string(),
            ),
        ];

        let detection_result = RegressionDetectionResult::new(reports);
        let report_output = generate_report(&detection_result);

        assert_eq!(report_output.regressions.len(), 0);
        assert_eq!(report_output.improvements.len(), 0);
        assert_eq!(report_output.stable.len(), 1);
        assert_eq!(report_output.summary.overall_status, "PASS");
    }

    #[test]
    fn test_format_console_report() {
        let reports = vec![
            RegressionReport::new(
                "cli/startup".to_string(),
                1000.0,
                1100.0,
                10.0,
                true,
                "Performance degraded by 10.00%. Consider profiling to identify bottlenecks.".to_string(),
            ),
        ];

        let detection_result = RegressionDetectionResult::new(reports);
        let report_output = generate_report(&detection_result);
        let console_report = format_console_report(&report_output);

        assert!(console_report.contains("BENCHMARK REGRESSION REPORT"));
        assert!(console_report.contains("FAIL"));
        assert!(console_report.contains("REGRESSIONS DETECTED"));
        assert!(console_report.contains("cli/startup"));
        assert!(console_report.contains("+10.00%"));
    }

    #[test]
    fn test_format_console_report_with_improvements() {
        let reports = vec![
            RegressionReport::new(
                "bench1".to_string(),
                1000.0,
                900.0,
                -10.0,
                false,
                "Performance improved by 10.00%. Consider documenting optimization.".to_string(),
            ),
        ];

        let detection_result = RegressionDetectionResult::new(reports);
        let report_output = generate_report(&detection_result);
        let console_report = format_console_report(&report_output);

        assert!(console_report.contains("IMPROVEMENTS DETECTED"));
        assert!(console_report.contains("-10.00%"));
    }

    #[test]
    fn test_report_summary_statistics() {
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

        let detection_result = RegressionDetectionResult::new(reports);
        let report_output = generate_report(&detection_result);

        assert_eq!(report_output.summary.total_benchmarks, 3);
        assert_eq!(report_output.summary.regression_count, 1);
        assert_eq!(report_output.summary.improvement_count, 1);
        assert_eq!(report_output.summary.stable_count, 1);
    }
}
