//! Integration tests for performance measurement and validation
//!
//! Tests the complete workflow of establishing baselines, measuring optimized performance,
//! and validating improvements against targets.

#[cfg(test)]
mod performance_measurement_integration {
    use std::time::Duration;
    use tempfile::TempDir;
    use workspace_tools::infrastructure::profiling::performance_measurement::BaselineMetrics as PerfBaselineMetrics;
    use workspace_tools::infrastructure::profiling::{PerformanceMeasurement, PerformanceValidator};

    /// Test: Complete performance measurement workflow
    ///
    /// **Feature: f15-io-optimization, Property 1: Startup Time Improvement**
    /// **Validates: Requirements F15-1 (Acceptance Criteria 4)**
    #[test]
    fn test_complete_performance_workflow() {
        // Step 1: Establish baseline metrics
        let baseline = PerfBaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );

        // Step 2: Measure optimized performance
        let mut measurement = PerformanceMeasurement::new(baseline);
        measurement.set_optimized_startup(Duration::from_millis(80));
        measurement.set_optimized_io_calls(700);
        measurement.set_optimized_config_parse(Duration::from_millis(75));
        measurement.set_cache_hit_rate(0.8);

        // Step 3: Validate improvements
        let validation = measurement.validate_targets();

        // Step 4: Verify all targets met
        assert!(validation.all_ok);
        assert!(validation.startup_ok);
        assert!(validation.io_ok);
        assert!(validation.config_ok);
    }

    /// Test: Baseline persistence
    ///
    /// Tests that baselines can be saved and loaded from files
    #[test]
    fn test_baseline_persistence() {
        let temp_dir = TempDir::new().unwrap();
        let baseline_path = temp_dir.path().join("baseline.json");

        // Create and save baseline
        let baseline = PerfBaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );
        baseline.save(&baseline_path).unwrap();

        // Load baseline
        let loaded = PerfBaselineMetrics::load(&baseline_path).unwrap();

        // Verify loaded baseline matches original
        assert_eq!(loaded.startup_time, baseline.startup_time);
        assert_eq!(loaded.io_system_calls, baseline.io_system_calls);
        assert_eq!(loaded.config_parse_time, baseline.config_parse_time);
    }

    /// Test: Performance report persistence
    ///
    /// Tests that performance reports can be saved to files
    #[test]
    fn test_performance_report_persistence() {
        let temp_dir = TempDir::new().unwrap();
        let json_path = temp_dir.path().join("report.json");
        let text_path = temp_dir.path().join("report.txt");

        // Create measurement and generate report
        let baseline = PerfBaselineMetrics::new(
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

        // Save reports
        report.save_json(&json_path).unwrap();
        report.save_text(&text_path).unwrap();

        // Verify files exist
        assert!(json_path.exists());
        assert!(text_path.exists());

        // Verify JSON content
        let json_content = std::fs::read_to_string(&json_path).unwrap();
        assert!(json_content.contains("baseline_startup"));
        assert!(json_content.contains("optimized_startup"));

        // Verify text content
        let text_content = std::fs::read_to_string(&text_path).unwrap();
        assert!(text_content.contains("Performance Optimization Report"));
    }

    /// Test: Performance validator
    ///
    /// Tests the performance validator utility
    #[test]
    fn test_performance_validator() {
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

    /// Test: Validator with baseline file
    ///
    /// Tests the validator using a baseline file
    #[test]
    fn test_validator_with_baseline_file() {
        let temp_dir = TempDir::new().unwrap();
        let baseline_path = temp_dir.path().join("baseline.json");

        // Create and save baseline
        let baseline = PerfBaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );
        baseline.save(&baseline_path).unwrap();

        // Validate using baseline file
        let report = PerformanceValidator::validate_from_baseline(
            &baseline_path,
            Duration::from_millis(80),
            700,
            Duration::from_millis(75),
            0.8,
        )
        .unwrap();

        assert!(report.all_targets_met);
    }

    /// Test: Multiple measurements with same baseline
    ///
    /// Tests that multiple measurements can be taken against the same baseline
    #[test]
    fn test_multiple_measurements() {
        let baseline = PerfBaselineMetrics::new(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
        );

        // First measurement
        let mut measurement1 = PerformanceMeasurement::new(baseline.clone());
        measurement1.set_optimized_startup(Duration::from_millis(80));
        measurement1.set_optimized_io_calls(700);
        measurement1.set_optimized_config_parse(Duration::from_millis(75));

        // Second measurement
        let mut measurement2 = PerformanceMeasurement::new(baseline.clone());
        measurement2.set_optimized_startup(Duration::from_millis(75));
        measurement2.set_optimized_io_calls(650);
        measurement2.set_optimized_config_parse(Duration::from_millis(70));

        let validation1 = measurement1.validate_targets();
        let validation2 = measurement2.validate_targets();

        // Both should meet targets
        assert!(validation1.all_ok);
        assert!(validation2.all_ok);

        // Second should have better improvements
        assert!(validation2.startup_improvement > validation1.startup_improvement);
        assert!(validation2.io_improvement > validation1.io_improvement);
        assert!(validation2.config_improvement > validation1.config_improvement);
    }

    /// Test: Comprehensive report generation
    ///
    /// Tests comprehensive report generation with all metrics
    #[test]
    fn test_comprehensive_report_generation() {
        let report_text = PerformanceValidator::generate_report(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(80),
            700,
            Duration::from_millis(75),
            0.8,
        );

        // Verify report contains all required sections
        assert!(report_text.contains("Performance Optimization Report"));
        assert!(report_text.contains("STARTUP TIME OPTIMIZATION"));
        assert!(report_text.contains("I/O SYSTEM CALLS OPTIMIZATION"));
        assert!(report_text.contains("CONFIGURATION PARSING OPTIMIZATION"));
        assert!(report_text.contains("OVERALL RESULT"));

        // Verify report contains metrics
        assert!(report_text.contains("100ms"));
        assert!(report_text.contains("80ms"));
        assert!(report_text.contains("1000"));
        assert!(report_text.contains("700"));
    }

    /// Test: Validation with edge cases
    ///
    /// Tests validation with various edge cases
    #[test]
    fn test_validation_edge_cases() {
        // Case 1: Zero baseline
        let report1 = PerformanceValidator::validate(
            Duration::from_millis(0),
            0,
            Duration::from_millis(0),
            Duration::from_millis(10),
            100,
            Duration::from_millis(10),
            0.8,
        );
        assert!(!report1.all_targets_met); // Zero baseline means 0% improvement

        // Case 2: No improvement
        let report2 = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            0.8,
        );
        assert!(!report2.all_targets_met); // No improvement

        // Case 3: Regression
        let report3 = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(120),
            1200,
            Duration::from_millis(120),
            0.8,
        );
        assert!(!report3.all_targets_met); // Regression
    }

    /// Test: Partial improvements
    ///
    /// Tests validation when only some targets are met
    #[test]
    fn test_partial_improvements() {
        // Only startup meets target
        let report1 = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(80), // 20% improvement
            1000, // 0% improvement
            Duration::from_millis(100), // 0% improvement
            0.8,
        );
        assert!(!report1.all_targets_met);

        // Only I/O meets target
        let report2 = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(100), // 0% improvement
            700, // 30% improvement
            Duration::from_millis(100), // 0% improvement
            0.8,
        );
        assert!(!report2.all_targets_met);

        // Only config meets target
        let report3 = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(100), // 0% improvement
            1000, // 0% improvement
            Duration::from_millis(75), // 25% improvement
            0.8,
        );
        assert!(!report3.all_targets_met);
    }

    /// Test: Exceeding targets
    ///
    /// Tests validation when improvements exceed targets
    #[test]
    fn test_exceeding_targets() {
        let report = PerformanceValidator::validate(
            Duration::from_millis(100),
            1000,
            Duration::from_millis(100),
            Duration::from_millis(50), // 50% improvement (target 20%)
            500, // 50% improvement (target 30%)
            Duration::from_millis(50), // 50% improvement (target 25%)
            0.9,
        );

        assert!(report.all_targets_met);
        assert!(report.startup_improvement >= 50.0);
        assert!(report.io_improvement >= 50.0);
        assert!(report.config_improvement >= 50.0);
    }
}
