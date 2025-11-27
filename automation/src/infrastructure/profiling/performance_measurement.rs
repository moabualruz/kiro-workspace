//! Performance measurement and baseline establishment
//!
//! This module provides utilities for establishing baseline metrics and measuring
//! optimized performance for startup time, I/O operations, and configuration parsing.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use crate::infrastructure::profiling::{PerformanceMetrics, OperationMetric, IOStats, ConfigMetrics};

/// Baseline metrics for performance comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineMetrics {
    /// Baseline startup time
    pub startup_time: Duration,
    /// Baseline I/O system calls
    pub io_system_calls: u64,
    /// Baseline configuration parsing time
    pub config_parse_time: Duration,
    /// Timestamp when baseline was established
    pub timestamp: String,
}

impl BaselineMetrics {
    /// Creates new baseline metrics
    pub fn new(
        startup_time: Duration,
        io_system_calls: u64,
        config_parse_time: Duration,
    ) -> Self {
        Self {
            startup_time,
            io_system_calls,
            config_parse_time,
            timestamp: chrono::Local::now().to_rfc3339(),
        }
    }

    /// Saves baseline metrics to a file
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    /// Loads baseline metrics from a file
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let json = fs::read_to_string(path)?;
        let metrics = serde_json::from_str(&json)?;
        Ok(metrics)
    }
}

/// Performance measurement context
pub struct PerformanceMeasurement {
    /// Baseline metrics
    baseline: BaselineMetrics,
    /// Optimized startup time
    optimized_startup: Duration,
    /// Optimized I/O system calls
    optimized_io_calls: u64,
    /// Optimized configuration parsing time
    optimized_config_parse: Duration,
    /// Cache hit rate for configuration
    cache_hit_rate: f64,
}

impl PerformanceMeasurement {
    /// Creates a new performance measurement
    pub fn new(baseline: BaselineMetrics) -> Self {
        Self {
            baseline,
            optimized_startup: Duration::ZERO,
            optimized_io_calls: 0,
            optimized_config_parse: Duration::ZERO,
            cache_hit_rate: 0.0,
        }
    }

    /// Sets the optimized startup time
    pub fn set_optimized_startup(&mut self, duration: Duration) {
        self.optimized_startup = duration;
    }

    /// Sets the optimized I/O system calls
    pub fn set_optimized_io_calls(&mut self, calls: u64) {
        self.optimized_io_calls = calls;
    }

    /// Sets the optimized configuration parsing time
    pub fn set_optimized_config_parse(&mut self, duration: Duration) {
        self.optimized_config_parse = duration;
    }

    /// Sets the cache hit rate
    pub fn set_cache_hit_rate(&mut self, rate: f64) {
        self.cache_hit_rate = rate.clamp(0.0, 1.0);
    }

    /// Generates performance metrics from measurements
    pub fn generate_metrics(&self) -> PerformanceMetrics {
        let startup = OperationMetric::new(
            "startup".to_string(),
            self.baseline.startup_time,
            self.optimized_startup,
        );

        let io = IOStats::new(
            0, // total_operations not tracked here
            self.baseline.io_system_calls,
            self.optimized_io_calls,
        );

        let config = ConfigMetrics::new(
            self.baseline.config_parse_time,
            self.optimized_config_parse,
            self.cache_hit_rate,
        );

        PerformanceMetrics::new(startup, io, config)
    }

    /// Validates that all improvements meet their targets
    pub fn validate_targets(&self) -> ValidationSummary {
        let metrics = self.generate_metrics();
        let validation = metrics.validate_targets();

        ValidationSummary {
            startup_improvement: metrics.startup_improvement_percent(),
            startup_target: 20.0,
            startup_ok: validation.startup_ok,
            io_improvement: metrics.io_improvement_percent(),
            io_target: 30.0,
            io_ok: validation.io_ok,
            config_improvement: metrics.config_improvement_percent(),
            config_target: 25.0,
            config_ok: validation.config_ok,
            all_ok: validation.all_ok,
        }
    }

    /// Generates a detailed performance report
    pub fn generate_report(&self) -> PerformanceReport {
        let metrics = self.generate_metrics();
        let _report = metrics.generate_report();
        let validation = self.validate_targets();

        PerformanceReport {
            baseline_startup: self.baseline.startup_time,
            optimized_startup: self.optimized_startup,
            startup_improvement: validation.startup_improvement,
            startup_target: validation.startup_target,
            startup_met: validation.startup_ok,
            baseline_io_calls: self.baseline.io_system_calls,
            optimized_io_calls: self.optimized_io_calls,
            io_improvement: validation.io_improvement,
            io_target: validation.io_target,
            io_met: validation.io_ok,
            baseline_config_parse: self.baseline.config_parse_time,
            optimized_config_parse: self.optimized_config_parse,
            config_improvement: validation.config_improvement,
            config_target: validation.config_target,
            config_met: validation.config_ok,
            cache_hit_rate: self.cache_hit_rate,
            all_targets_met: validation.all_ok,
            baseline_timestamp: self.baseline.timestamp.clone(),
        }
    }
}

/// Validation summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationSummary {
    /// Startup improvement percentage
    pub startup_improvement: f64,
    /// Startup target percentage
    pub startup_target: f64,
    /// Startup target met
    pub startup_ok: bool,
    /// I/O improvement percentage
    pub io_improvement: f64,
    /// I/O target percentage
    pub io_target: f64,
    /// I/O target met
    pub io_ok: bool,
    /// Configuration improvement percentage
    pub config_improvement: f64,
    /// Configuration target percentage
    pub config_target: f64,
    /// Configuration target met
    pub config_ok: bool,
    /// All targets met
    pub all_ok: bool,
}

/// Detailed performance report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceReport {
    /// Baseline startup time
    pub baseline_startup: Duration,
    /// Optimized startup time
    pub optimized_startup: Duration,
    /// Startup improvement percentage
    pub startup_improvement: f64,
    /// Startup target percentage
    pub startup_target: f64,
    /// Startup target met
    pub startup_met: bool,
    /// Baseline I/O system calls
    pub baseline_io_calls: u64,
    /// Optimized I/O system calls
    pub optimized_io_calls: u64,
    /// I/O improvement percentage
    pub io_improvement: f64,
    /// I/O target percentage
    pub io_target: f64,
    /// I/O target met
    pub io_met: bool,
    /// Baseline configuration parsing time
    pub baseline_config_parse: Duration,
    /// Optimized configuration parsing time
    pub optimized_config_parse: Duration,
    /// Configuration improvement percentage
    pub config_improvement: f64,
    /// Configuration target percentage
    pub config_target: f64,
    /// Configuration target met
    pub config_met: bool,
    /// Cache hit rate
    pub cache_hit_rate: f64,
    /// All targets met
    pub all_targets_met: bool,
    /// Baseline timestamp
    pub baseline_timestamp: String,
}

impl PerformanceReport {
    /// Formats the report as a detailed string
    pub fn format_detailed(&self) -> String {
        let status_icon = |met: bool| if met { "✓" } else { "✗" };

        format!(
            "Performance Optimization Report\n\
             ================================\n\
             \n\
             Baseline Timestamp: {}\n\
             \n\
             STARTUP TIME OPTIMIZATION\n\
             -------------------------\n\
             Baseline:     {:?}\n\
             Optimized:    {:?}\n\
             Improvement:  {:.2}% (Target: {:.2}%) {}\n\
             \n\
             I/O SYSTEM CALLS OPTIMIZATION\n\
             ----------------------------\n\
             Baseline:     {} calls\n\
             Optimized:    {} calls\n\
             Improvement:  {:.2}% (Target: {:.2}%) {}\n\
             \n\
             CONFIGURATION PARSING OPTIMIZATION\n\
             ----------------------------------\n\
             Baseline:     {:?}\n\
             Optimized:    {:?}\n\
             Improvement:  {:.2}% (Target: {:.2}%) {}\n\
             Cache Hit Rate: {:.2}%\n\
             \n\
             OVERALL RESULT\n\
             ---------------\n\
             All Targets Met: {} {}\n",
            self.baseline_timestamp,
            self.baseline_startup,
            self.optimized_startup,
            self.startup_improvement,
            self.startup_target,
            status_icon(self.startup_met),
            self.baseline_io_calls,
            self.optimized_io_calls,
            self.io_improvement,
            self.io_target,
            status_icon(self.io_met),
            self.baseline_config_parse,
            self.optimized_config_parse,
            self.config_improvement,
            self.config_target,
            status_icon(self.config_met),
            self.cache_hit_rate * 100.0,
            if self.all_targets_met { "YES" } else { "NO" },
            status_icon(self.all_targets_met)
        )
    }

    /// Saves the report to a JSON file
    pub fn save_json(&self, path: &Path) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    /// Saves the report to a text file
    pub fn save_text(&self, path: &Path) -> anyhow::Result<()> {
        let text = self.format_detailed();
        fs::write(path, text)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_baseline_metrics_creation() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(50),
        );

        assert_eq!(baseline.startup_time, Duration::from_millis(100));
        assert_eq!(baseline.io_system_calls, 1000);
        assert_eq!(baseline.config_parse_time, Duration::from_millis(50));
    }

    #[test]
    fn test_performance_measurement_creation() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(50),
        );
        let measurement = PerformanceMeasurement::new(baseline);

        assert_eq!(measurement.optimized_startup, Duration::ZERO);
        assert_eq!(measurement.optimized_io_calls, 0);
    }

    #[test]
    fn test_performance_measurement_setters() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(50),
        );
        let mut measurement = PerformanceMeasurement::new(baseline);

        measurement.set_optimized_startup(Duration::from_millis(80));
        measurement.set_optimized_io_calls(700);
        measurement.set_optimized_config_parse(Duration::from_millis(37));
        measurement.set_cache_hit_rate(0.8);

        assert_eq!(measurement.optimized_startup, Duration::from_millis(80));
        assert_eq!(measurement.optimized_io_calls, 700);
        assert_eq!(measurement.optimized_config_parse, Duration::from_millis(37));
        assert_eq!(measurement.cache_hit_rate, 0.8);
    }

    #[test]
    fn test_validation_summary_all_targets_met() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );
        let mut measurement = PerformanceMeasurement::new(baseline);

        // Set optimized values that meet all targets
        measurement.set_optimized_startup(Duration::from_millis(80)); // 20% improvement
        measurement.set_optimized_io_calls(700); // 30% improvement
        measurement.set_optimized_config_parse(Duration::from_millis(75)); // 25% improvement
        measurement.set_cache_hit_rate(0.8);

        let validation = measurement.validate_targets();

        assert!(validation.startup_ok);
        assert!(validation.io_ok);
        assert!(validation.config_ok);
        assert!(validation.all_ok);
    }

    #[test]
    fn test_validation_summary_partial_targets() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );
        let mut measurement = PerformanceMeasurement::new(baseline);

        // Set optimized values that only partially meet targets
        measurement.set_optimized_startup(Duration::from_millis(85)); // 15% improvement (target 20%)
        measurement.set_optimized_io_calls(700); // 30% improvement
        measurement.set_optimized_config_parse(Duration::from_millis(75)); // 25% improvement

        let validation = measurement.validate_targets();

        assert!(!validation.startup_ok);
        assert!(validation.io_ok);
        assert!(validation.config_ok);
        assert!(!validation.all_ok);
    }

    #[test]
    fn test_performance_report_generation() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );
        let mut measurement = PerformanceMeasurement::new(baseline);

        measurement.set_optimized_startup(Duration::from_millis(80));
        measurement.set_optimized_io_calls(700);
        measurement.set_optimized_config_parse(Duration::from_millis(75));
        measurement.set_cache_hit_rate(0.8);

        let report = measurement.generate_report();

        assert_eq!(report.baseline_startup, Duration::from_millis(100));
        assert_eq!(report.optimized_startup, Duration::from_millis(80));
        assert!(report.startup_met);
        assert!(report.io_met);
        assert!(report.config_met);
        assert!(report.all_targets_met);
    }

    #[test]
    fn test_performance_report_formatting() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );
        let mut measurement = PerformanceMeasurement::new(baseline);

        measurement.set_optimized_startup(Duration::from_millis(80));
        measurement.set_optimized_io_calls(700);
        measurement.set_optimized_config_parse(Duration::from_millis(75));
        measurement.set_cache_hit_rate(0.8);

        let report = measurement.generate_report();
        let formatted = report.format_detailed();

        assert!(formatted.contains("Performance Optimization Report"));
        assert!(formatted.contains("STARTUP TIME OPTIMIZATION"));
        assert!(formatted.contains("I/O SYSTEM CALLS OPTIMIZATION"));
        assert!(formatted.contains("CONFIGURATION PARSING OPTIMIZATION"));
        assert!(formatted.contains("All Targets Met: YES"));
    }

    #[test]
    fn test_cache_hit_rate_clamping() {
        let baseline = BaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(50),
        );
        let mut measurement = PerformanceMeasurement::new(baseline);

        measurement.set_cache_hit_rate(1.5); // Should be clamped to 1.0
        assert_eq!(measurement.cache_hit_rate, 1.0);

        measurement.set_cache_hit_rate(-0.5); // Should be clamped to 0.0
        assert_eq!(measurement.cache_hit_rate, 0.0);
    }
}
