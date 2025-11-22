#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_creation() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let metrics = ImprovementProposalsMetrics::new(collector);

        // Should not panic
        let _ = metrics.record_proposal_generated("boilerplate");
    }

    #[test]
    fn test_operation_timer() {
        let timer = OperationTimer::new("test_operation")
            .with_tag("resource_type", "template");

        std::thread::sleep(std::time::Duration::from_millis(5));
        let elapsed = timer.elapsed_ms();
        assert!(elapsed >= 5);
    }

    #[test]
    fn test_approval_metrics() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let metrics = ImprovementProposalsMetrics::new(collector);

        let _ = metrics.record_proposal_approved("boilerplate");
        let _ = metrics.record_proposal_rejected("template");
        let _ = metrics.record_pending_proposals(5);
    }

    #[test]
    fn test_application_metrics() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let metrics = ImprovementProposalsMetrics::new(collector);

        let _ = metrics.record_improvement_applied("boilerplate");
        let _ = metrics.record_improvement_failed("template", "syntax_error");
        let _ = metrics.record_validation_failure("syntax", "boilerplate");
    }
}

