//! Performance metrics collection and reporting
//!
//! This module provides performance metrics collection for startup time, I/O operations,
//! and configuration parsing, with improvement percentage calculations and report generation.

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Performance metrics for a specific operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationMetric {
    /// Name of the operation
    pub name: String,
    /// Baseline duration
    pub baseline: Duration,
    /// Optimized duration
    pub optimized: Duration,
}

impl OperationMetric {
    /// Creates a new operation metric
    pub fn new(name: String, baseline: Duration, optimized: Duration) -> Self {
        Self {
            name,
            baseline,
            optimized,
        }
    }

    /// Calculates the improvement percentage
    pub fn improvement_percent(&self) -> f64 {
        if self.baseline.as_secs_f64() == 0.0 {
            0.0
        } else {
            ((self.baseline.as_secs_f64() - self.optimized.as_secs_f64())
                / self.baseline.as_secs_f64())
                * 100.0
        }
    }

    /// Checks if improvement meets the target percentage
    pub fn meets_target(&self, target_percent: f64) -> bool {
        self.improvement_percent() >= target_percent
    }
}

/// I/O statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IOStats {
    /// Total I/O operations
    pub total_operations: u64,
    /// Baseline system calls
    pub baseline_calls: u64,
    /// Optimized system calls
    pub optimized_calls: u64,
}

impl IOStats {
    /// Creates new I/O statistics
    pub fn new(total_operations: u64, baseline_calls: u64, optimized_calls: u64) -> Self {
        Self {
            total_operations,
            baseline_calls,
            optimized_calls,
        }
    }

    /// Calculates the improvement percentage
    pub fn improvement_percent(&self) -> f64 {
        if self.baseline_calls == 0 {
            0.0
        } else {
            ((self.baseline_calls as f64 - self.optimized_calls as f64)
                / self.baseline_calls as f64)
                * 100.0
        }
    }

    /// Checks if improvement meets the target percentage
    pub fn meets_target(&self, target_percent: f64) -> bool {
        self.improvement_percent() >= target_percent
    }
}

/// Configuration metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigMetrics {
    /// Baseline parsing time
    pub baseline_parse_time: Duration,
    /// Optimized parsing time
    pub optimized_parse_time: Duration,
    /// Cache hit rate (0.0 to 1.0)
    pub cache_hit_rate: f64,
}

impl ConfigMetrics {
    /// Creates new configuration metrics
    pub fn new(
        baseline_parse_time: Duration,
        optimized_parse_time: Duration,
        cache_hit_rate: f64,
    ) -> Self {
        Self {
            baseline_parse_time,
            optimized_parse_time,
            cache_hit_rate,
        }
    }

    /// Calculates the improvement percentage
    pub fn improvement_percent(&self) -> f64 {
        if self.baseline_parse_time.as_secs_f64() == 0.0 {
            0.0
        } else {
            ((self.baseline_parse_time.as_secs_f64()
                - self.optimized_parse_time.as_secs_f64())
                / self.baseline_parse_time.as_secs_f64())
                * 100.0
        }
    }

    /// Checks if improvement meets the target percentage
    pub fn meets_target(&self, target_percent: f64) -> bool {
        self.improvement_percent() >= target_percent
    }
}

/// Overall performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Startup time metrics
    pub startup: OperationMetric,
    /// I/O statistics
    pub io: IOStats,
    /// Configuration metrics
    pub config: ConfigMetrics,
}

impl PerformanceMetrics {
    /// Creates new performance metrics
    pub fn new(startup: OperationMetric, io: IOStats, config: ConfigMetrics) -> Self {
        Self { startup, io, config }
    }

    /// Calculates startup improvement percentage
    pub fn startup_improvement_percent(&self) -> f64 {
        self.startup.improvement_percent()
    }

    /// Calculates I/O improvement percentage
    pub fn io_improvement_percent(&self) -> f64 {
        self.io.improvement_percent()
    }

    /// Calculates configuration improvement percentage
    pub fn config_improvement_percent(&self) -> f64 {
        self.config.improvement_percent()
    }

    /// Generates a performance report
    pub fn generate_report(&self) -> PerformanceReport {
        PerformanceReport {
            startup_baseline: self.startup.baseline,
            startup_optimized: self.startup.optimized,
            startup_improvement: self.startup_improvement_percent(),
            io_baseline_calls: self.io.baseline_calls,
            io_optimized_calls: self.io.optimized_calls,
            io_improvement: self.io_improvement_percent(),
            config_baseline: self.config.baseline_parse_time,
            config_optimized: self.config.optimized_parse_time,
            config_improvement: self.config_improvement_percent(),
            cache_hit_rate: self.config.cache_hit_rate,
        }
    }

    /// Validates that all improvements meet their targets
    pub fn validate_targets(&self) -> ValidationResult {
        let startup_ok = self.startup.meets_target(20.0);
        let io_ok = self.io.meets_target(30.0);
        let config_ok = self.config.meets_target(25.0);

        ValidationResult {
            startup_ok,
            io_ok,
            config_ok,
            all_ok: startup_ok && io_ok && config_ok,
        }
    }
}

/// Performance report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceReport {
    /// Baseline startup time
    pub startup_baseline: Duration,
    /// Optimized startup time
    pub startup_optimized: Duration,
    /// Startup improvement percentage
    pub startup_improvement: f64,
    /// Baseline I/O system calls
    pub io_baseline_calls: u64,
    /// Optimized I/O system calls
    pub io_optimized_calls: u64,
    /// I/O improvement percentage
    pub io_improvement: f64,
    /// Baseline configuration parsing time
    pub config_baseline: Duration,
    /// Optimized configuration parsing time
    pub config_optimized: Duration,
    /// Configuration improvement percentage
    pub config_improvement: f64,
    /// Cache hit rate
    pub cache_hit_rate: f64,
}

impl PerformanceReport {
    /// Formats the report as a string
    pub fn format(&self) -> String {
        format!(
            "Performance Report\n\
             ==================\n\
             \n\
             Startup Time:\n\
             - Baseline: {:?}\n\
             - Optimized: {:?}\n\
             - Improvement: {:.2}%\n\
             \n\
             I/O Operations:\n\
             - Baseline Calls: {}\n\
             - Optimized Calls: {}\n\
             - Improvement: {:.2}%\n\
             \n\
             Configuration Parsing:\n\
             - Baseline: {:?}\n\
             - Optimized: {:?}\n\
             - Improvement: {:.2}%\n\
             - Cache Hit Rate: {:.2}%\n",
            self.startup_baseline,
            self.startup_optimized,
            self.startup_improvement,
            self.io_baseline_calls,
            self.io_optimized_calls,
            self.io_improvement,
            self.config_baseline,
            self.config_optimized,
            self.config_improvement,
            self.cache_hit_rate * 100.0
        )
    }
}

/// Validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Startup improvement meets 20% target
    pub startup_ok: bool,
    /// I/O improvement meets 30% target
    pub io_ok: bool,
    /// Configuration improvement meets 25% target
    pub config_ok: bool,
    /// All targets met
    pub all_ok: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operation_metric_improvement() {
        let metric = OperationMetric::new(
            "test".to_string(),
            Duration::from_millis(100),
            Duration::from_millis(80),
        );
        let improvement = metric.improvement_percent();
        assert!((improvement - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_operation_metric_meets_target() {
        let metric = OperationMetric::new(
            "test".to_string(),
            Duration::from_millis(100),
            Duration::from_millis(75),
        );
        assert!(metric.meets_target(20.0));
        assert!(!metric.meets_target(30.0));
    }

    #[test]
    fn test_io_stats_improvement() {
        let stats = IOStats::new(100, 1000, 700);
        assert_eq!(stats.improvement_percent(), 30.0);
    }

    #[test]
    fn test_io_stats_meets_target() {
        let stats = IOStats::new(100, 1000, 650);
        assert!(stats.meets_target(30.0));
        assert!(!stats.meets_target(40.0));
    }

    #[test]
    fn test_config_metrics_improvement() {
        let metrics = ConfigMetrics::new(
            Duration::from_millis(100),
            Duration::from_millis(75),
            0.8,
        );
        let improvement = metrics.improvement_percent();
        assert!((improvement - 25.0).abs() < 0.01);
    }

    #[test]
    fn test_config_metrics_meets_target() {
        let metrics = ConfigMetrics::new(
            Duration::from_millis(100),
            Duration::from_millis(74),
            0.8,
        );
        assert!(metrics.meets_target(25.0));
    }

    #[test]
    fn test_performance_metrics_validation() {
        let startup = OperationMetric::new(
            "startup".to_string(),
            Duration::from_millis(100),
            Duration::from_millis(80),
        );
        let io = IOStats::new(100, 1000, 700);
        let config = ConfigMetrics::new(
            Duration::from_millis(100),
            Duration::from_millis(75),
            0.8,
        );

        let metrics = PerformanceMetrics::new(startup, io, config);
        let result = metrics.validate_targets();

        assert!(result.startup_ok);
        assert!(result.io_ok);
        assert!(result.config_ok);
        assert!(result.all_ok);
    }

    #[test]
    fn test_performance_report_generation() {
        let startup = OperationMetric::new(
            "startup".to_string(),
            Duration::from_millis(100),
            Duration::from_millis(80),
        );
        let io = IOStats::new(100, 1000, 700);
        let config = ConfigMetrics::new(
            Duration::from_millis(100),
            Duration::from_millis(75),
            0.8,
        );

        let metrics = PerformanceMetrics::new(startup, io, config);
        let report = metrics.generate_report();

        assert!((report.startup_improvement - 20.0).abs() < 0.01);
        assert!((report.io_improvement - 30.0).abs() < 0.01);
        assert!((report.config_improvement - 25.0).abs() < 0.01);
    }

    #[test]
    fn test_zero_baseline_handling() {
        let metric = OperationMetric::new(
            "test".to_string(),
            Duration::from_millis(0),
            Duration::from_millis(0),
        );
        assert_eq!(metric.improvement_percent(), 0.0);
    }

    #[test]
    fn test_performance_report_format() {
        let startup = OperationMetric::new(
            "startup".to_string(),
            Duration::from_millis(100),
            Duration::from_millis(80),
        );
        let io = IOStats::new(100, 1000, 700);
        let config = ConfigMetrics::new(
            Duration::from_millis(100),
            Duration::from_millis(75),
            0.8,
        );

        let metrics = PerformanceMetrics::new(startup, io, config);
        let report = metrics.generate_report();
        let formatted = report.format();

        assert!(formatted.contains("Performance Report"));
        assert!(formatted.contains("Startup Time"));
        assert!(formatted.contains("I/O Operations"));
        assert!(formatted.contains("Configuration Parsing"));
    }
}
