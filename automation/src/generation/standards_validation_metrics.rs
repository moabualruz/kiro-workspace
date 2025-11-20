//! Standards Validation Metrics
//!
//! Tracks and reports metrics for standards validation in the generation pipeline.

use crate::generation::PipelineValidationResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Metrics for standards validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationMetrics {
    /// Total files validated
    pub total_files: usize,

    /// Files with violations
    pub files_with_violations: usize,

    /// Total violations found
    pub total_violations: usize,

    /// Critical violations
    pub critical_violations: usize,

    /// Error violations
    pub error_violations: usize,

    /// Warning violations
    pub warning_violations: usize,

    /// Info violations
    pub info_violations: usize,

    /// Validation duration in milliseconds
    pub duration_ms: u64,

    /// Violations per file (average)
    pub violations_per_file: f64,

    /// Pass rate (percentage)
    pub pass_rate: f64,

    /// Timestamp of validation
    pub timestamp: String,

    /// Violations by rule
    pub violations_by_rule: HashMap<String, usize>,

    /// Violations by file
    pub violations_by_file: HashMap<String, usize>,
}

impl ValidationMetrics {
    /// Create metrics from validation result
    pub fn from_result(result: &PipelineValidationResult, duration: Duration) -> Self {
        let mut violations_by_rule: HashMap<String, usize> = HashMap::new();
        let mut violations_by_file: HashMap<String, usize> = HashMap::new();

        for violation in &result.violations {
            *violations_by_rule
                .entry(violation.rule_id.clone())
                .or_insert(0) += 1;
            *violations_by_file
                .entry(violation.location.file.clone())
                .or_insert(0) += 1;
        }

        let violations_per_file = if result.total_files > 0 {
            result.total_violations as f64 / result.total_files as f64
        } else {
            0.0
        };

        let pass_rate = if result.total_files > 0 {
            ((result.total_files - result.files_with_violations) as f64 / result.total_files as f64)
                * 100.0
        } else {
            100.0
        };

        Self {
            total_files: result.total_files,
            files_with_violations: result.files_with_violations,
            total_violations: result.total_violations,
            critical_violations: result.summary.critical,
            error_violations: result.summary.errors,
            warning_violations: result.summary.warnings,
            info_violations: result.summary.info,
            duration_ms: duration.as_millis() as u64,
            violations_per_file,
            pass_rate,
            timestamp: chrono::Utc::now().to_rfc3339(),
            violations_by_rule,
            violations_by_file,
        }
    }

    /// Get formatted metrics report
    pub fn to_report(&self) -> String {
        let mut report = String::new();

        report.push_str("Standards Validation Metrics\n");
        report.push_str("============================\n\n");

        report.push_str(&format!("Timestamp: {}\n", self.timestamp));
        report.push_str(&format!("Duration: {}ms\n\n", self.duration_ms));

        report.push_str("File Statistics:\n");
        report.push_str(&format!("  Total Files: {}\n", self.total_files));
        report.push_str(&format!(
            "  Files with Violations: {}\n",
            self.files_with_violations
        ));
        report.push_str(&format!("  Pass Rate: {:.1}%\n\n", self.pass_rate));

        report.push_str("Violation Statistics:\n");
        report.push_str(&format!("  Total Violations: {}\n", self.total_violations));
        report.push_str(&format!(
            "  Violations per File: {:.2}\n",
            self.violations_per_file
        ));
        report.push_str(&format!("  Critical: {}\n", self.critical_violations));
        report.push_str(&format!("  Errors: {}\n", self.error_violations));
        report.push_str(&format!("  Warnings: {}\n", self.warning_violations));
        report.push_str(&format!("  Info: {}\n\n", self.info_violations));

        if !self.violations_by_rule.is_empty() {
            report.push_str("Top Violations by Rule:\n");
            let mut rules: Vec<_> = self.violations_by_rule.iter().collect();
            rules.sort_by(|a, b| b.1.cmp(a.1));

            for (rule, count) in rules.iter().take(10) {
                report.push_str(&format!("  {}: {}\n", rule, count));
            }
            report.push_str("\n");
        }

        if !self.violations_by_file.is_empty() {
            report.push_str("Top Violations by File:\n");
            let mut files: Vec<_> = self.violations_by_file.iter().collect();
            files.sort_by(|a, b| b.1.cmp(a.1));

            for (file, count) in files.iter().take(10) {
                report.push_str(&format!("  {}: {}\n", file, count));
            }
        }

        report
    }

    /// Check if metrics indicate good quality
    pub fn is_good_quality(&self) -> bool {
        self.pass_rate >= 95.0 && self.critical_violations == 0 && self.error_violations == 0
    }

    /// Check if metrics indicate acceptable quality
    pub fn is_acceptable_quality(&self) -> bool {
        self.pass_rate >= 80.0 && self.critical_violations == 0
    }

    /// Check if metrics indicate poor quality
    pub fn is_poor_quality(&self) -> bool {
        !self.is_acceptable_quality()
    }
}

/// Metrics collector for tracking validation over time
pub struct MetricsCollector {
    /// Collected metrics
    metrics: Vec<ValidationMetrics>,

    /// Start time for current validation
    start_time: Option<Instant>,
}

impl MetricsCollector {
    /// Create a new metrics collector
    pub fn new() -> Self {
        Self {
            metrics: Vec::new(),
            start_time: None,
        }
    }

    /// Start timing a validation
    pub fn start_timing(&mut self) {
        self.start_time = Some(Instant::now());
    }

    /// Record validation metrics
    pub fn record(&mut self, result: &PipelineValidationResult) {
        let duration = self
            .start_time
            .map(|start| start.elapsed())
            .unwrap_or_default();

        let metrics = ValidationMetrics::from_result(result, duration);
        self.metrics.push(metrics);
        self.start_time = None;
    }

    /// Get all collected metrics
    pub fn get_metrics(&self) -> &[ValidationMetrics] {
        &self.metrics
    }

    /// Get average metrics
    pub fn get_average_metrics(&self) -> Option<ValidationMetrics> {
        if self.metrics.is_empty() {
            return None;
        }

        let count = self.metrics.len() as f64;
        let total_files: usize = self.metrics.iter().map(|m| m.total_files).sum();
        let total_violations: usize = self.metrics.iter().map(|m| m.total_violations).sum();
        let total_critical: usize = self.metrics.iter().map(|m| m.critical_violations).sum();
        let total_errors: usize = self.metrics.iter().map(|m| m.error_violations).sum();
        let total_warnings: usize = self.metrics.iter().map(|m| m.warning_violations).sum();
        let total_info: usize = self.metrics.iter().map(|m| m.info_violations).sum();
        let total_duration: u64 = self.metrics.iter().map(|m| m.duration_ms).sum();
        let avg_pass_rate: f64 = self.metrics.iter().map(|m| m.pass_rate).sum::<f64>() / count;

        Some(ValidationMetrics {
            total_files: (total_files as f64 / count) as usize,
            files_with_violations: 0, // Not meaningful for average
            total_violations: (total_violations as f64 / count) as usize,
            critical_violations: (total_critical as f64 / count) as usize,
            error_violations: (total_errors as f64 / count) as usize,
            warning_violations: (total_warnings as f64 / count) as usize,
            info_violations: (total_info as f64 / count) as usize,
            duration_ms: (total_duration as f64 / count) as u64,
            violations_per_file: 0.0, // Recalculate
            pass_rate: avg_pass_rate,
            timestamp: chrono::Utc::now().to_rfc3339(),
            violations_by_rule: HashMap::new(),
            violations_by_file: HashMap::new(),
        })
    }

    /// Get metrics summary
    pub fn get_summary(&self) -> MetricsSummary {
        let total_validations = self.metrics.len();
        let total_files: usize = self.metrics.iter().map(|m| m.total_files).sum();
        let total_violations: usize = self.metrics.iter().map(|m| m.total_violations).sum();
        let total_duration: u64 = self.metrics.iter().map(|m| m.duration_ms).sum();

        let avg_pass_rate = if !self.metrics.is_empty() {
            self.metrics.iter().map(|m| m.pass_rate).sum::<f64>() / self.metrics.len() as f64
        } else {
            100.0
        };

        MetricsSummary {
            total_validations,
            total_files,
            total_violations,
            total_duration_ms: total_duration,
            average_pass_rate: avg_pass_rate,
        }
    }

    /// Clear collected metrics
    pub fn clear(&mut self) {
        self.metrics.clear();
        self.start_time = None;
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary of collected metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSummary {
    /// Total validations performed
    pub total_validations: usize,

    /// Total files validated
    pub total_files: usize,

    /// Total violations found
    pub total_violations: usize,

    /// Total duration in milliseconds
    pub total_duration_ms: u64,

    /// Average pass rate
    pub average_pass_rate: f64,
}

impl MetricsSummary {
    /// Get formatted summary report
    pub fn to_report(&self) -> String {
        let mut report = String::new();

        report.push_str("Validation Metrics Summary\n");
        report.push_str("==========================\n\n");

        report.push_str(&format!("Total Validations: {}\n", self.total_validations));
        report.push_str(&format!("Total Files: {}\n", self.total_files));
        report.push_str(&format!("Total Violations: {}\n", self.total_violations));
        report.push_str(&format!("Total Duration: {}ms\n", self.total_duration_ms));
        report.push_str(&format!(
            "Average Pass Rate: {:.1}%\n",
            self.average_pass_rate
        ));

        if self.total_validations > 0 {
            report.push_str(&format!(
                "Average Files per Validation: {:.1}\n",
                self.total_files as f64 / self.total_validations as f64
            ));
            report.push_str(&format!(
                "Average Violations per Validation: {:.1}\n",
                self.total_violations as f64 / self.total_validations as f64
            ));
            report.push_str(&format!(
                "Average Duration per Validation: {}ms\n",
                self.total_duration_ms / self.total_validations as u64
            ));
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_metrics_creation() {
        let metrics = ValidationMetrics {
            total_files: 10,
            files_with_violations: 2,
            total_violations: 5,
            critical_violations: 0,
            error_violations: 1,
            warning_violations: 3,
            info_violations: 1,
            duration_ms: 100,
            violations_per_file: 0.5,
            pass_rate: 80.0,
            timestamp: chrono::Utc::now().to_rfc3339(),
            violations_by_rule: HashMap::new(),
            violations_by_file: HashMap::new(),
        };

        assert_eq!(metrics.total_files, 10);
        assert_eq!(metrics.total_violations, 5);
    }

    #[test]
    fn test_metrics_quality_assessment() {
        let good_metrics = ValidationMetrics {
            total_files: 10,
            files_with_violations: 0,
            total_violations: 0,
            critical_violations: 0,
            error_violations: 0,
            warning_violations: 0,
            info_violations: 0,
            duration_ms: 100,
            violations_per_file: 0.0,
            pass_rate: 100.0,
            timestamp: chrono::Utc::now().to_rfc3339(),
            violations_by_rule: HashMap::new(),
            violations_by_file: HashMap::new(),
        };

        assert!(good_metrics.is_good_quality());
        assert!(good_metrics.is_acceptable_quality());
        assert!(!good_metrics.is_poor_quality());
    }

    #[test]
    fn test_metrics_collector() {
        let mut collector = MetricsCollector::new();
        assert_eq!(collector.get_metrics().len(), 0);

        collector.start_timing();
        // Simulate some work
        std::thread::sleep(Duration::from_millis(10));

        let result = PipelineValidationResult {
            passed: true,
            total_files: 5,
            files_with_violations: 0,
            total_violations: 0,
            violations: Vec::new(),
            file_results: HashMap::new(),
            summary: crate::standards::generation_blocker::ViolationSummary {
                total: 0,
                critical: 0,
                errors: 0,
                warnings: 0,
                info: 0,
                should_block: false,
            },
            blocking_reason: None,
        };

        collector.record(&result);
        assert_eq!(collector.get_metrics().len(), 1);
    }

    #[test]
    fn test_metrics_summary() {
        let mut collector = MetricsCollector::new();

        for _ in 0..3 {
            collector.start_timing();
            let result = PipelineValidationResult {
                passed: true,
                total_files: 5,
                files_with_violations: 0,
                total_violations: 0,
                violations: Vec::new(),
                file_results: HashMap::new(),
                summary: crate::standards::generation_blocker::ViolationSummary {
                    total: 0,
                    critical: 0,
                    errors: 0,
                    warnings: 0,
                    info: 0,
                    should_block: false,
                },
                blocking_reason: None,
            };
            collector.record(&result);
        }

        let summary = collector.get_summary();
        assert_eq!(summary.total_validations, 3);
        assert_eq!(summary.total_files, 15);
    }
}
