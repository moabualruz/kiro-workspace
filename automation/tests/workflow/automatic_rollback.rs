#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rollback_trigger_detector() {
        let mut detector = RollbackTriggerDetector::new();
        assert!(!detector.has_triggers());

        detector.detect_invalid_generation(&["Error 1".to_string()]);
        assert!(detector.has_triggers());
        assert_eq!(detector.get_triggers().len(), 1);
    }

    #[test]
    fn test_rollback_trigger_to_reason() {
        let trigger = RollbackTrigger::InvalidGeneration;
        let reason = trigger.to_reason();
        assert_eq!(reason, RollbackReason::InvalidGeneration);
    }

    #[test]
    fn test_automatic_rollback_executor() {
        let executor = AutomaticRollbackExecutor::new();
        assert_eq!(executor.get_rollback_count(), 0);
        assert_eq!(executor.get_successful_rollback_count(), 0);
    }

    #[test]
    fn test_rollback_statistics() {
        let stats = RollbackStatistics::new();
        assert_eq!(stats.total_rollbacks, 0);
        assert_eq!(stats.get_success_rate(), 0.0);
    }
}

