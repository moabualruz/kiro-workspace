//! Startup profiler for measuring CLI initialization performance
//!
//! This module provides startup profiling capabilities to measure and analyze
//! CLI initialization performance, identify bottlenecks, and track improvements.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Represents a single phase in the startup sequence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseMetric {
    /// Name of the phase
    pub name: String,
    /// Duration of the phase
    pub duration: Duration,
    /// Percentage of total startup time
    pub percentage: f64,
}

impl PhaseMetric {
    /// Creates a new phase metric
    pub fn new(name: String, duration: Duration, percentage: f64) -> Self {
        Self {
            name,
            duration,
            percentage,
        }
    }
}

/// Startup profiling report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupReport {
    /// Total startup time
    pub total_time: Duration,
    /// Individual phase metrics
    pub phases: Vec<PhaseMetric>,
    /// Identified bottlenecks
    pub bottlenecks: Vec<Bottleneck>,
}

impl StartupReport {
    /// Creates a new startup report
    pub fn new(total_time: Duration, phases: &[PhaseMetric]) -> Self {
        let bottlenecks = Self::identify_bottlenecks(phases);
        Self {
            total_time,
            phases: phases.to_vec(),
            bottlenecks,
        }
    }

    /// Identifies bottlenecks (phases taking >20% of total time)
    fn identify_bottlenecks(phases: &[PhaseMetric]) -> Vec<Bottleneck> {
        phases
            .iter()
            .filter(|phase| phase.percentage > 20.0)
            .map(|phase| Bottleneck {
                phase_name: phase.name.clone(),
                duration: phase.duration,
                percentage: phase.percentage,
                recommendation: format!(
                    "Consider optimizing '{}' phase ({}% of startup time)",
                    phase.name, phase.percentage as u32
                ),
            })
            .collect()
    }
}

/// Represents a performance bottleneck
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bottleneck {
    /// Name of the phase with bottleneck
    pub phase_name: String,
    /// Duration of the bottleneck phase
    pub duration: Duration,
    /// Percentage of total time
    pub percentage: f64,
    /// Recommendation for optimization
    pub recommendation: String,
}

/// Startup profiler for measuring CLI initialization
#[derive(Debug)]
pub struct StartupProfiler {
    /// Map of phase names to their start times
    phase_starts: HashMap<String, Instant>,
    /// Collected phase metrics
    phases: Vec<PhaseMetric>,
    /// Overall startup start time
    start_time: Instant,
}

impl StartupProfiler {
    /// Creates a new startup profiler
    pub fn new() -> Self {
        Self {
            phase_starts: HashMap::new(),
            phases: Vec::new(),
            start_time: Instant::now(),
        }
    }

    /// Marks the start of a phase
    pub fn mark_phase_start(&mut self, name: &str) {
        self.phase_starts.insert(name.to_string(), Instant::now());
    }

    /// Marks the end of a phase and records its duration
    pub fn mark_phase_end(&mut self, name: &str) {
        if let Some(start) = self.phase_starts.remove(name) {
            let duration = start.elapsed();
            self.phases.push(PhaseMetric {
                name: name.to_string(),
                duration,
                percentage: 0.0, // Will be calculated in report
            });
        }
    }

    /// Marks a phase (start and end in one call)
    pub fn mark_phase<F, T>(&mut self, name: &str, f: F) -> T
    where
        F: FnOnce() -> T,
    {
        self.mark_phase_start(name);
        let result = f();
        self.mark_phase_end(name);
        result
    }

    /// Generates a startup report
    pub fn report(&self) -> StartupReport {
        let total_time = self.start_time.elapsed();

        // Calculate percentages
        let total_ms = total_time.as_secs_f64() * 1000.0;
        let phases: Vec<PhaseMetric> = self
            .phases
            .iter()
            .map(|phase| {
                let percentage = if total_ms > 0.0 {
                    (phase.duration.as_secs_f64() * 1000.0 / total_ms) * 100.0
                } else {
                    0.0
                };
                PhaseMetric {
                    name: phase.name.clone(),
                    duration: phase.duration,
                    percentage,
                }
            })
            .collect();

        StartupReport::new(total_time, &phases)
    }

    /// Gets the total elapsed time since profiler creation
    pub fn elapsed(&self) -> Duration {
        self.start_time.elapsed()
    }

    /// Resets the profiler
    pub fn reset(&mut self) {
        self.phase_starts.clear();
        self.phases.clear();
        self.start_time = Instant::now();
    }
}

impl Default for StartupProfiler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_startup_profiler_creation() {
        let profiler = StartupProfiler::new();
        assert_eq!(profiler.phases.len(), 0);
    }

    #[test]
    fn test_mark_phase() {
        let mut profiler = StartupProfiler::new();
        profiler.mark_phase_start("phase1");
        thread::sleep(Duration::from_millis(10));
        profiler.mark_phase_end("phase1");

        assert_eq!(profiler.phases.len(), 1);
        assert_eq!(profiler.phases[0].name, "phase1");
        assert!(profiler.phases[0].duration.as_millis() >= 10);
    }

    #[test]
    fn test_mark_phase_closure() {
        let mut profiler = StartupProfiler::new();
        let result = profiler.mark_phase("phase1", || {
            thread::sleep(Duration::from_millis(10));
            42
        });

        assert_eq!(result, 42);
        assert_eq!(profiler.phases.len(), 1);
        assert_eq!(profiler.phases[0].name, "phase1");
    }

    #[test]
    fn test_report_generation() {
        let mut profiler = StartupProfiler::new();
        profiler.mark_phase_start("phase1");
        thread::sleep(Duration::from_millis(10));
        profiler.mark_phase_end("phase1");

        let report = profiler.report();
        assert_eq!(report.phases.len(), 1);
        assert!(report.total_time.as_millis() >= 10);
    }

    #[test]
    fn test_percentage_calculation() {
        let mut profiler = StartupProfiler::new();
        profiler.mark_phase_start("phase1");
        thread::sleep(Duration::from_millis(20));
        profiler.mark_phase_end("phase1");

        profiler.mark_phase_start("phase2");
        thread::sleep(Duration::from_millis(10));
        profiler.mark_phase_end("phase2");

        let report = profiler.report();
        assert_eq!(report.phases.len(), 2);

        // Percentages should sum to approximately 100%
        let total_percentage: f64 = report.phases.iter().map(|p| p.percentage).sum();
        assert!(total_percentage > 90.0 && total_percentage <= 100.0);
    }

    #[test]
    fn test_bottleneck_identification() {
        let mut profiler = StartupProfiler::new();

        // Create a phase that takes significant time
        profiler.mark_phase_start("slow_phase");
        thread::sleep(Duration::from_millis(50));
        profiler.mark_phase_end("slow_phase");

        profiler.mark_phase_start("fast_phase");
        thread::sleep(Duration::from_millis(5));
        profiler.mark_phase_end("fast_phase");

        let report = profiler.report();

        // Should identify slow_phase as bottleneck
        assert!(!report.bottlenecks.is_empty());
        assert_eq!(report.bottlenecks[0].phase_name, "slow_phase");
    }

    #[test]
    fn test_reset() {
        let mut profiler = StartupProfiler::new();
        profiler.mark_phase_start("phase1");
        profiler.mark_phase_end("phase1");

        assert_eq!(profiler.phases.len(), 1);

        profiler.reset();
        assert_eq!(profiler.phases.len(), 0);
    }
}
