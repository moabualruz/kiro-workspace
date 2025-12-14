#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::DefaultImprovementApplicator;

    #[test]
    fn test_metrics_aware_applicator_creation() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let inner = Arc::new(DefaultImprovementApplicator::new());
        let _applicator = MetricsAwareImprovementApplicator::new(inner, collector);
        // Should not panic
    }

    #[test]
    fn test_resource_type_detection() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let inner = Arc::new(DefaultImprovementApplicator::new());
        let applicator = MetricsAwareImprovementApplicator::new(inner, collector);

        // Test with boilerplate path
        let result = applicator.validate_changes("boilerplate", "valid code");
        assert!(result.is_ok());

        // Test with template path
        let result = applicator.validate_changes("template", "valid code");
        assert!(result.is_ok());

        // Test with standard path
        let result = applicator.validate_changes("standard", "valid code");
        assert!(result.is_ok());
    }
}

