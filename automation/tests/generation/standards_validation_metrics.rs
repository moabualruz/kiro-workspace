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

