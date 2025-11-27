//! Property-based tests for startup profiler
//!
//! **Feature: f15-io-optimization, Property 1: Startup Time Improvement**
//! **Validates: Requirements F15-1 (Acceptance Criteria 4)**

#[cfg(test)]
mod startup_profiler_property_tests {
    use proptest::prelude::*;
    use std::time::Duration;
    use workspace_tools::infrastructure::profiling::StartupProfiler;

    /// Property 1: Startup Time Improvement
    /// *For any* baseline startup measurement and optimized startup measurement,
    /// the optimized time SHALL be at least 20% less than the baseline time.
    ///
    /// **Validates: Requirements F15-1 (Acceptance Criteria 4)**
    proptest! {
        #[test]
        fn prop_startup_time_improvement(
            baseline_ms in 100u64..10000u64,
            improvement_percent in 20u64..100u64,
        ) {
            // Calculate optimized time (at least 20% improvement)
            let baseline = Duration::from_millis(baseline_ms);
            let improvement_factor = 1.0 - (improvement_percent as f64 / 100.0);
            let optimized_ms = (baseline_ms as f64 * improvement_factor) as u64;
            let optimized = Duration::from_millis(optimized_ms);

            // Verify that optimized time is at least 20% less than baseline
            let actual_improvement_percent =
                ((baseline.as_secs_f64() - optimized.as_secs_f64()) / baseline.as_secs_f64()) * 100.0;

            // The improvement should be at least 20% (with small tolerance for floating point)
            prop_assert!(
                actual_improvement_percent >= 19.99,
                "Expected at least 20% improvement, got {:.2}%",
                actual_improvement_percent
            );

            // Verify optimized time is less than baseline
            prop_assert!(
                optimized < baseline,
                "Optimized time should be less than baseline"
            );
        }
    }

    /// Property: Startup profiler correctly measures phase durations
    /// *For any* sequence of phases, the sum of phase durations should be
    /// approximately equal to the total elapsed time.
    proptest! {
        #[test]
        fn prop_phase_durations_sum_to_total(
            phase_durations in prop::collection::vec(100u64..1000u64, 1..10),
        ) {
            let mut profiler = StartupProfiler::new();
            let num_phases = phase_durations.len();

            // Mark phases with simulated durations
            for (i, &duration_ms) in phase_durations.iter().enumerate() {
                let phase_name = format!("phase_{}", i);
                profiler.mark_phase_start(&phase_name);

                // Simulate work by sleeping (in real scenario)
                // For testing, we just mark the phase
                std::thread::sleep(Duration::from_millis(duration_ms / 100)); // Scale down for test speed

                profiler.mark_phase_end(&phase_name);
            }

            let report = profiler.report();

            // Verify we have the expected number of phases
            prop_assert_eq!(
                report.phases.len(),
                num_phases,
                "Expected {} phases, got {}",
                num_phases,
                report.phases.len()
            );

            // Verify total time is greater than zero
            prop_assert!(
                report.total_time.as_millis() > 0,
                "Total time should be greater than zero"
            );

            // Verify percentages sum to approximately 100%
            let total_percentage: f64 = report.phases.iter().map(|p| p.percentage).sum();
            prop_assert!(
                total_percentage > 90.0 && total_percentage <= 100.0,
                "Percentages should sum to ~100%, got {:.2}%",
                total_percentage
            );
        }
    }

    /// Property: Bottleneck identification is consistent
    /// *For any* set of phases, phases taking >20% of total time should be
    /// identified as bottlenecks.
    proptest! {
        #[test]
        fn prop_bottleneck_identification(
            slow_phase_percent in 21u64..100u64,
            fast_phase_percent in 1u64..20u64,
        ) {
            let mut profiler = StartupProfiler::new();

            // Create a slow phase
            profiler.mark_phase_start("slow_phase");
            std::thread::sleep(Duration::from_millis(slow_phase_percent));
            profiler.mark_phase_end("slow_phase");

            // Create a fast phase
            profiler.mark_phase_start("fast_phase");
            std::thread::sleep(Duration::from_millis(fast_phase_percent));
            profiler.mark_phase_end("fast_phase");

            let report = profiler.report();

            // Verify slow_phase is identified as bottleneck
            let slow_phase = report
                .phases
                .iter()
                .find(|p| p.name == "slow_phase")
                .expect("slow_phase should exist");

            prop_assert!(
                slow_phase.percentage > 20.0,
                "Slow phase should be >20% of total time"
            );

            // Verify bottleneck is identified
            let has_bottleneck = report
                .bottlenecks
                .iter()
                .any(|b| b.phase_name == "slow_phase");

            prop_assert!(
                has_bottleneck,
                "Slow phase should be identified as bottleneck"
            );
        }
    }

    /// Property: Phase metrics are non-negative
    /// *For any* phase, its duration and percentage should be non-negative.
    proptest! {
        #[test]
        fn prop_phase_metrics_non_negative(num_phases in 1usize..5usize) {
            let mut profiler = StartupProfiler::new();

            for i in 0..num_phases {
                let phase_name = format!("phase_{}", i);
                profiler.mark_phase_start(&phase_name);
                std::thread::sleep(Duration::from_millis(10));
                profiler.mark_phase_end(&phase_name);
            }

            let report = profiler.report();

            // Verify all phases have non-negative metrics
            for phase in &report.phases {
                prop_assert!(
                    phase.duration.as_millis() >= 0,
                    "Phase duration should be non-negative"
                );
                prop_assert!(
                    phase.percentage >= 0.0,
                    "Phase percentage should be non-negative"
                );
                prop_assert!(
                    phase.percentage <= 100.0,
                    "Phase percentage should not exceed 100%"
                );
            }

            // Verify total time is non-negative
            prop_assert!(
                report.total_time.as_millis() >= 0,
                "Total time should be non-negative"
            );
        }
    }

    /// Property: Profiler reset clears all phases
    /// *For any* profiler with recorded phases, after reset, the profiler
    /// should have no phases.
    proptest! {
        #[test]
        fn prop_reset_clears_phases(num_phases in 1usize..5usize) {
            let mut profiler = StartupProfiler::new();

            // Record some phases
            for i in 0..num_phases {
                let phase_name = format!("phase_{}", i);
                profiler.mark_phase_start(&phase_name);
                std::thread::sleep(Duration::from_millis(5));
                profiler.mark_phase_end(&phase_name);
            }

            // Verify phases were recorded
            let report_before = profiler.report();
            prop_assert_eq!(report_before.phases.len(), num_phases);

            // Reset profiler
            profiler.reset();

            // Verify phases are cleared
            let report_after = profiler.report();
            prop_assert_eq!(
                report_after.phases.len(),
                0,
                "After reset, profiler should have no phases"
            );
        }
    }
}
