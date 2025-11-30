//! Startup Optimization Integration
//!
//! Integrates all optimization components (StartupProfiler, IOOptimizer, ConfigurationManager,
//! LazyModuleLoader) into the CLI startup sequence. Provides a unified interface for managing
//! startup performance optimization.

use crate::infrastructure::io_optimization::{IOOptimizer, LazyModuleLoader};
use crate::infrastructure::profiling::StartupProfiler;
use std::sync::Arc;
use std::time::Duration;

/// Startup optimization context that manages all optimization components
#[derive(Clone)]
pub struct StartupOptimizationContext {
    /// Profiler for measuring startup phases
    profiler: Arc<parking_lot::Mutex<StartupProfiler>>,
    /// I/O optimizer for buffering and batching operations
    io_optimizer: Arc<parking_lot::Mutex<IOOptimizer>>,
    /// Lazy module loader for deferred initialization
    lazy_loader: Arc<LazyModuleLoader>,
    /// Whether optimization is enabled
    enabled: bool,
}

impl StartupOptimizationContext {
    /// Creates a new startup optimization context
    pub fn new(enabled: bool) -> Self {
        Self {
            profiler: Arc::new(parking_lot::Mutex::new(StartupProfiler::new())),
            io_optimizer: Arc::new(parking_lot::Mutex::new(IOOptimizer::new(8192))),
            lazy_loader: Arc::new(LazyModuleLoader::new()),
            enabled,
        }
    }

    /// Marks the start of a startup phase
    pub fn mark_phase_start(&self, phase_name: &str) {
        if self.enabled {
            self.profiler.lock().mark_phase_start(phase_name);
        }
    }

    /// Marks the end of a startup phase
    pub fn mark_phase_end(&self, phase_name: &str) {
        if self.enabled {
            self.profiler.lock().mark_phase_end(phase_name);
        }
    }

    /// Executes a closure and measures its duration as a phase
    pub fn measure_phase<F, T>(&self, phase_name: &str, f: F) -> T
    where
        F: FnOnce() -> T,
    {
        if self.enabled {
            self.profiler.lock().mark_phase(phase_name, f)
        } else {
            f()
        }
    }

    /// Gets the startup profiler for direct access
    pub fn profiler(&self) -> Arc<parking_lot::Mutex<StartupProfiler>> {
        Arc::clone(&self.profiler)
    }

    /// Gets the I/O optimizer for direct access
    pub fn io_optimizer(&self) -> Arc<parking_lot::Mutex<IOOptimizer>> {
        Arc::clone(&self.io_optimizer)
    }

    /// Gets the lazy module loader for direct access
    pub fn lazy_loader(&self) -> Arc<LazyModuleLoader> {
        Arc::clone(&self.lazy_loader)
    }

    /// Generates a startup report with all metrics
    pub fn generate_report(&self) -> StartupOptimizationReport {
        let profiler = self.profiler.lock();
        let io_optimizer = self.io_optimizer.lock();

        let startup_report = profiler.report();
        let io_stats = io_optimizer.stats().clone();

        StartupOptimizationReport {
            startup_report,
            io_stats,
            enabled: self.enabled,
        }
    }

    /// Flushes all pending I/O operations
    pub fn flush_io(&self) -> Result<(), String> {
        self.io_optimizer
            .lock()
            .flush()
            .map_err(|e| format!("Failed to flush I/O buffer: {}", e))
    }

    /// Ensures a lazy module is loaded
    pub fn ensure_module_loaded(&self, module_name: &str) -> Result<(), String> {
        self.lazy_loader
            .ensure_loaded(module_name)
            .map_err(|e| format!("Failed to load module '{}': {}", module_name, e))
    }

    /// Checks if a lazy module is already loaded
    pub fn is_module_loaded(&self, module_name: &str) -> bool {
        self.lazy_loader.is_loaded(module_name)
    }
}

/// Report containing all startup optimization metrics
#[derive(Debug, Clone)]
pub struct StartupOptimizationReport {
    /// Startup profiling report
    pub startup_report: crate::infrastructure::profiling::StartupReport,
    /// I/O statistics
    pub io_stats: crate::infrastructure::io_optimization::IOStats,
    /// Whether optimization was enabled
    pub enabled: bool,
}

impl StartupOptimizationReport {
    /// Calculates the total startup time
    pub fn total_startup_time(&self) -> Duration {
        self.startup_report.total_time
    }

    /// Gets the number of I/O system calls
    pub fn io_system_calls(&self) -> u64 {
        self.io_stats.system_calls
    }

    /// Gets the number of batched I/O operations
    pub fn io_batched_operations(&self) -> u64 {
        self.io_stats.batched_operations
    }

    /// Calculates I/O improvement percentage
    pub fn io_improvement_percent(&self) -> f64 {
        if self.io_stats.baseline_calls == 0 {
            0.0
        } else {
            let reduction = self.io_stats.baseline_calls as f64 - self.io_stats.system_calls as f64;
            (reduction / self.io_stats.baseline_calls as f64) * 100.0
        }
    }

    /// Gets the slowest phase
    pub fn slowest_phase(&self) -> Option<&crate::infrastructure::profiling::PhaseMetric> {
        self.startup_report
            .phases
            .iter()
            .max_by_key(|p| p.duration.as_millis() as u64)
    }

    /// Gets the fastest phase
    pub fn fastest_phase(&self) -> Option<&crate::infrastructure::profiling::PhaseMetric> {
        self.startup_report
            .phases
            .iter()
            .min_by_key(|p| p.duration.as_millis() as u64)
    }

    /// Formats the report as a human-readable string
    pub fn format_summary(&self) -> String {
        let mut summary = String::new();

        summary.push_str("=== Startup Optimization Report ===\n");
        summary.push_str(&format!("Optimization Enabled: {}\n", self.enabled));
        summary.push_str(&format!(
            "Total Startup Time: {:.2}ms\n",
            self.total_startup_time().as_secs_f64() * 1000.0
        ));
        summary.push_str(&format!(
            "Phases Measured: {}\n",
            self.startup_report.phases.len()
        ));

        if let Some(slowest) = self.slowest_phase() {
            summary.push_str(&format!(
                "Slowest Phase: {} ({:.2}ms, {:.1}%)\n",
                slowest.name,
                slowest.duration.as_secs_f64() * 1000.0,
                slowest.percentage
            ));
        }

        summary.push_str(&format!("I/O System Calls: {}\n", self.io_system_calls()));
        summary.push_str(&format!(
            "I/O Batched Operations: {}\n",
            self.io_batched_operations()
        ));
        summary.push_str(&format!(
            "I/O Improvement: {:.1}%\n",
            self.io_improvement_percent()
        ));

        if !self.startup_report.bottlenecks.is_empty() {
            summary.push_str("\nBottlenecks Identified:\n");
            for bottleneck in &self.startup_report.bottlenecks {
                summary.push_str(&format!(
                    "  - {}: {:.2}ms\n",
                    bottleneck.phase_name,
                    bottleneck.duration.as_secs_f64() * 1000.0
                ));
            }
        }

        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_startup_optimization_context_creation() {
        let context = StartupOptimizationContext::new(true);
        assert!(context.enabled);
    }

    #[test]
    fn test_mark_phase_start_end() {
        let context = StartupOptimizationContext::new(true);
        context.mark_phase_start("test_phase");
        context.mark_phase_end("test_phase");

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
    }

    #[test]
    fn test_measure_phase() {
        let context = StartupOptimizationContext::new(true);
        let result = context.measure_phase("test_phase", || {
            std::thread::sleep(Duration::from_millis(10));
            42
        });

        assert_eq!(result, 42);
        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
    }

    #[test]
    fn test_disabled_optimization() {
        let context = StartupOptimizationContext::new(false);
        context.mark_phase_start("test_phase");
        context.mark_phase_end("test_phase");

        let report = context.generate_report();
        assert!(!report.enabled);
    }

    #[test]
    fn test_report_summary_formatting() {
        let context = StartupOptimizationContext::new(true);
        context.measure_phase("phase1", || {
            std::thread::sleep(Duration::from_millis(5));
        });
        context.measure_phase("phase2", || {
            std::thread::sleep(Duration::from_millis(10));
        });

        let report = context.generate_report();
        let summary = report.format_summary();

        assert!(summary.contains("Startup Optimization Report"));
        assert!(summary.contains("Total Startup Time"));
        assert!(summary.contains("Phases Measured: 2"));
    }

    #[test]
    fn test_io_improvement_calculation() {
        let context = StartupOptimizationContext::new(true);
        let mut io_optimizer = context.io_optimizer.lock();

        // Simulate baseline and optimized calls
        io_optimizer.stats_mut().baseline_calls = 100;
        io_optimizer.stats_mut().system_calls = 70;

        drop(io_optimizer);

        let report = context.generate_report();
        let improvement = report.io_improvement_percent();

        assert!((improvement - 30.0).abs() < 0.1); // Should be 30%
    }

    #[test]
    fn test_lazy_module_loading() {
        let context = StartupOptimizationContext::new(true);

        // Register a module
        let result = context
            .lazy_loader
            .register("test_module".to_string(), Box::new(|| Ok(())));
        assert!(result.is_ok());

        // Check if module is loaded (should be false initially)
        assert!(!context.is_module_loaded("test_module"));

        // Ensure module is loaded
        let result = context.ensure_module_loaded("test_module");
        assert!(result.is_ok());

        // Check if module is now loaded
        assert!(context.is_module_loaded("test_module"));
    }
}
