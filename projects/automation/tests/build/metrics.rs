#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_metrics_creation() {
        let duration = Duration::from_secs(87);
        let metrics = BuildMetrics::new("1.75.0".to_string(), duration);

        assert_eq!(metrics.rust_version, "1.75.0");
        assert_eq!(metrics.build_duration_seconds, 87.0);
        assert_eq!(metrics.warnings.total, 0);
        assert_eq!(metrics.errors.total, 0);
    }

    #[test]
    fn test_warning_metrics() {
        let mut warnings = WarningMetrics::default();
        warnings.add_warning("unused_variable".to_string());
        warnings.add_warning("dead_code".to_string());
        warnings.add_warning("unused_variable".to_string());

        assert_eq!(warnings.total, 3);
        assert_eq!(warnings.by_category.get("unused_variable"), Some(&2));
        assert_eq!(warnings.by_category.get("dead_code"), Some(&1));
    }

    #[test]
    fn test_error_metrics() {
        let mut errors = ErrorMetrics::default();
        errors.add_compilation_error();
        errors.add_compilation_error();
        errors.add_lint_error();

        assert_eq!(errors.total, 3);
        assert_eq!(errors.compilation, 2);
        assert_eq!(errors.lint, 1);
    }

    #[test]
    fn test_dependency_metrics() {
        let duplicates = vec![DuplicateDependency::new(
            "serde".to_string(),
            vec!["1.0.0".to_string(), "1.1.0".to_string()],
        )];

        let metrics = DependencyMetrics::new(42, 15, 27, duplicates);

        assert_eq!(metrics.total, 42);
        assert_eq!(metrics.direct, 15);
        assert_eq!(metrics.transitive, 27);
        assert_eq!(metrics.duplicates.len(), 1);
        assert_eq!(metrics.duplicates[0].name, "serde");
    }

    #[test]
    fn test_metrics_collector_basic() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_build(Duration::from_secs(87), 0, 0);

        let metrics = collector.finalize();

        assert_eq!(metrics.rust_version, "1.75.0");
        assert_eq!(metrics.build_duration_seconds, 87.0);
        assert_eq!(metrics.warnings.total, 0);
        assert_eq!(metrics.errors.total, 0);
    }

    #[test]
    fn test_metrics_collector_with_warnings() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_warning("unused_variable".to_string());
        collector.record_warning("dead_code".to_string());
        collector.record_build(Duration::from_secs(87), 2, 0);

        let metrics = collector.finalize();

        assert_eq!(metrics.warnings.total, 2);
        assert_eq!(
            metrics.warnings.by_category.get("unused_variable"),
            Some(&1)
        );
    }

    #[test]
    fn test_metrics_collector_with_errors() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_compilation_error();
        collector.record_lint_error();
        collector.record_build(Duration::from_secs(87), 0, 2);

        let metrics = collector.finalize();

        assert_eq!(metrics.errors.total, 2);
        assert_eq!(metrics.errors.compilation, 1);
        assert_eq!(metrics.errors.lint, 1);
    }

    #[test]
    fn test_metrics_collector_with_dependencies() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        let dep_info = DependencyInfo::new(42, 15, 27, vec![]);
        collector.record_dependency_info(dep_info);
        collector.record_build(Duration::from_secs(87), 0, 0);

        let metrics = collector.finalize();

        assert_eq!(metrics.dependencies.total, 42);
        assert_eq!(metrics.dependencies.direct, 15);
        assert_eq!(metrics.dependencies.transitive, 27);
    }
}

