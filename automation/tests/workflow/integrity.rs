#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_integrity_checker() {
        let checker = WorkspaceIntegrityChecker::new();
        assert_eq!(checker.get_violations().len(), 0);
        assert_eq!(checker.get_audit_trail().len(), 0);
    }

    #[test]
    fn test_atomic_operation() {
        let mut checker = WorkspaceIntegrityChecker::new();
        let op_id = checker.start_operation("test-operation".to_string());

        assert!(!op_id.is_empty());
        assert_eq!(checker.get_active_operations().len(), 1);
    }

    #[test]
    fn test_integrity_violation() {
        let mut checker = WorkspaceIntegrityChecker::new();
        let violation_id = checker.detect_violation(
            ViolationType::MetadataInconsistency,
            "Test violation".to_string(),
            SeverityLevel::High,
        );

        assert!(!violation_id.is_empty());
        assert_eq!(checker.get_violations().len(), 1);
    }

    #[test]
    fn test_integrity_check() {
        let mut checker = WorkspaceIntegrityChecker::new();
        checker.detect_violation(
            ViolationType::MetadataInconsistency,
            "Test violation".to_string(),
            SeverityLevel::High,
        );

        let check = checker.check_integrity();
        assert!(!check.overall_valid);
        assert!(!check.issues.is_empty());
    }

    #[test]
    fn test_integrity_statistics() {
        let stats = IntegrityStatistics::new();
        assert_eq!(stats.total_violations, 0);
        assert_eq!(stats.total_operations, 0);
    }
}

