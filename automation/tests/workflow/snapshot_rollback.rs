#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_rollback_operation() {
        let operation = RollbackOperation::new(
            "snap-001".to_string(),
            "snap-002".to_string(),
            RollbackScope::Project,
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        );

        assert_eq!(operation.scope, RollbackScope::Project);
        assert_eq!(operation.status, RollbackStatus::Pending);
    }

    #[test]
    fn test_rollback_operation_with_files() {
        let operation = RollbackOperation::new(
            "snap-001".to_string(),
            "snap-002".to_string(),
            RollbackScope::Selective,
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        )
        .with_files(vec!["file1.txt".to_string(), "file2.txt".to_string()]);

        assert_eq!(operation.files.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn test_rollback_executor() {
        let executor = SnapshotRollbackExecutor::new();
        assert_eq!(executor.get_rollback_count(), 0);
        assert_eq!(executor.get_pending_operation_count(), 0);
    }

    #[test]
    fn test_impact_assessment_low_risk() {
        let impact = SnapshotRollbackExecutor::assess_impact(5, false, false);
        assert_eq!(impact.risk_level, RiskLevel::Low);
    }

    #[test]
    fn test_impact_assessment_medium_risk() {
        let impact = SnapshotRollbackExecutor::assess_impact(50, true, false);
        assert_eq!(impact.risk_level, RiskLevel::Medium);
    }

    #[test]
    fn test_impact_assessment_high_risk() {
        let impact = SnapshotRollbackExecutor::assess_impact(150, true, true);
        assert_eq!(impact.risk_level, RiskLevel::High);
    }
}

