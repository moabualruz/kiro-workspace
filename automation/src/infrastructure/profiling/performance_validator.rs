//! Performance validation utilities
//!
//! Provides utilities for validating performance improvements against targets
//! and generating comprehensive performance reports.

use std::fs;
use std::path::Path;
use crate::infrastructure::profiling::performance_measurement::BaselineMetrics as PerfBaselineMetrics;
use crate::infrastructure::profiling::PerformanceMeasurement;
use std::time::Duration;

/// Performance validation result
#[derive(Debug, Clone)]
pub struct ValidationReport {
    /// Whether all targets were met
    pub all_targets_met: bool,
    /// Startup improvement percentage
    pub startup_improvement: f64,
    /// I/O improvement percentage
    pub io_improvement: f64,
    /// Configuration improvement percentage
    pub config_improvement: f64,
    /// Detailed message
    pub message: String,
}

impl ValidationReport {
    /// Formats the report as a string
    pub fn format(&self) -> String {
        let status = if self.all_targets_met {
            "✓ PASS"
        } else {
            "✗ FAIL"
        };

        format!(
            "{}\n\
             Startup Improvement:       {:.2}% (Target: 20%)\n\
             I/O Improvement:           {:.2}% (Target: 30%)\n\
             Configuration Improvement: {:.2}% (Target: 25%)\n\
             \n\
             {}",
            status, self.startup_improvement, self.io_improvement, self.config_improvement, self.message
        )
    }
}

/// Performance validator
pub struct PerformanceValidator;

impl PerformanceValidator {
    /// Validates performance improvements
    pub fn validate(
        baseline_startup: Duration,
        baseline_io_calls: u64,
        baseline_config_parse: Duration,
        optimized_startup: Duration,
        optimized_io_calls: u64,
        optimized_config_parse: Duration,
        cache_hit_rate: f64,
    ) -> ValidationReport {
        let baseline = PerfBaselineMetrics::new(
            baseline_startup,
            baseline_io_calls,
            baseline_config_parse,
        );

        let mut measurement = PerformanceMeasurement::new(baseline);
        measurement.set_optimized_startup(optimized_startup);
        measurement.set_optimized_io_calls(optimized_io_calls);
        measurement.set_optimized_config_parse(optimized_config_parse);
        measurement.set_cache_hit_rate(cache_hit_rate);

        let validation = measurement.validate_targets();

        let message = if validation.all_ok {
            "All performance targets met! ✓".to_string()
        } else {
            let mut failures = Vec::new();
            if !validation.startup_ok {
                failures.push(format!(
                    "Startup: {:.2}% < 20% target",
                    validation.startup_improvement
                ));
            }
            if !validation.io_ok {
                failures.push(format!(
                    "I/O: {:.2}% < 30% target",
                    validation.io_improvement
                ));
            }
            if !validation.config_ok {
                failures.push(format!(
                    "Config: {:.2}% < 25% target",
                    validation.config_improvement
                ));
            }
            format!("Failed targets: {}", failures.join(", "))
        };

        ValidationReport {
            all_targets_met: validation.all_ok,
            startup_improvement: validation.startup_improvement,
            io_improvement: validation.io_improvement,
            config_improvement: validation.config_improvement,
            message,
        }
    }

    /// Validates from baseline file and measurements
    pub fn validate_from_baseline(
        baseline_path: &Path,
        optimized_startup: Duration,
        optimized_io_calls: u64,
        optimized_config_parse: Duration,
        cache_hit_rate: f64,
    ) -> anyhow::Result<ValidationReport> {
        let baseline = PerfBaselineMetrics::load(baseline_path)?;

        Ok(Self::validate(
            baseline.startup_time,
            baseline.io_system_calls,
            baseline.config_parse_time,
            optimized_startup,
            optimized_io_calls,
            optimized_config_parse,
            cache_hit_rate,
        ))
    }

    /// Generates a comprehensive validation report
    pub fn generate_report(
        baseline_startup: Duration,
        baseline_io_calls: u64,
        baseline_config_parse: Duration,
        optimized_startup: Duration,
        optimized_io_calls: u64,
        optimized_config_parse: Duration,
        cache_hit_rate: f64,
    ) -> String {
        let baseline = PerfBaselineMetrics::new(
            baseline_startup,
            baseline_io_calls,
            baseline_config_parse,
        );

        let mut measurement = PerformanceMeasurement::new(baseline);
        measurement.set_optimized_startup(optimized_startup);
        measurement.set_optimized_io_calls(optimized_io_calls);
        measurement.set_optimized_config_parse(optimized_config_parse);
        measurement.set_cache_hit_rate(cache_hit_rate);

        let report = measurement.generate_report();
        report.format_detailed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_all_targets_met() {
        let report = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(80),
            700,
            Duration::from_millis(75),
            0.8,
        );

        assert!(report.all_targets_met);
        assert!(report.startup_improvement >= 20.0);
        assert!(report.io_improvement >= 30.0);
        assert!(report.config_improvement >= 25.0);
    }

    #[test]
    fn test_validation_partial_targets() {
        let report = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(85),
            700,
            Duration::from_millis(75),
            0.8,
        );

        assert!(!report.all_targets_met);
        assert!(report.startup_improvement < 20.0);
        assert!(report.io_improvement >= 30.0);
        assert!(report.config_improvement >= 25.0);
    }

    #[test]
    fn test_validation_report_format() {
        let report = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(80),
            700,
            Duration::from_millis(75),
            0.8,
        );

        let formatted = report.format();
        assert!(formatted.contains("✓ PASS"));
        assert!(formatted.contains("Startup Improvement"));
        assert!(formatted.contains("I/O Improvement"));
        assert!(formatted.contains("Configuration Improvement"));
    }

    #[test]
    fn test_generate_report() {
        let report = PerformanceValidator::generate_report(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(80),
            700,
            Duration::from_millis(75),
            0.8,
        );

        assert!(report.contains("Performance Optimization Report"));
        assert!(report.contains("STARTUP TIME OPTIMIZATION"));
        assert!(report.contains("I/O SYSTEM CALLS OPTIMIZATION"));
        assert!(report.contains("CONFIGURATION PARSING OPTIMIZATION"));
    }
}
