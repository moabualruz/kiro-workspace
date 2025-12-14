#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::CodeLocation;

    fn create_test_violation(severity: ViolationSeverity) -> StandardViolation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            1,
            1,
            "test code".to_string(),
        );
        StandardViolation::new(
            "test-standard".to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            severity,
            location,
            "Test violation".to_string(),
            "test snippet".to_string(),
        )
    }

    #[test]
    fn test_blocker_creation() {
        let blocker = GenerationBlocker::default();
        assert!(blocker.config.block_on_critical);
        assert!(blocker.config.block_on_error);
        assert!(!blocker.config.block_on_warning);
    }

    #[test]
    fn test_should_block_on_critical() {
        let blocker = GenerationBlocker::default();
        let violations = vec![create_test_violation(ViolationSeverity::Critical)];

        assert!(blocker.should_block(&violations));
    }

    #[test]
    fn test_should_not_block_on_warning() {
        let blocker = GenerationBlocker::default();
        let violations = vec![create_test_violation(ViolationSeverity::Warning)];

        assert!(!blocker.should_block(&violations));
    }

    #[test]
    fn test_should_block_on_warning_if_configured() {
        let config = GenerationBlockerConfig {
            block_on_warning: true,
            ..Default::default()
        };
        let blocker = GenerationBlocker::new(config);
        let violations = vec![create_test_violation(ViolationSeverity::Warning)];

        assert!(blocker.should_block(&violations));
    }

    #[test]
    fn test_get_blocking_reason() {
        let blocker = GenerationBlocker::default();
        let violations = vec![
            create_test_violation(ViolationSeverity::Critical),
            create_test_violation(ViolationSeverity::Error),
        ];

        let reason = blocker.get_blocking_reason(&violations);
        assert!(reason.is_some());
        assert!(reason.unwrap().contains("critical"));
    }

    #[test]
    fn test_violation_summary() {
        let blocker = GenerationBlocker::default();
        let violations = vec![
            create_test_violation(ViolationSeverity::Critical),
            create_test_violation(ViolationSeverity::Error),
            create_test_violation(ViolationSeverity::Warning),
            create_test_violation(ViolationSeverity::Info),
        ];

        let summary = blocker.get_violation_summary(&violations);
        assert_eq!(summary.total, 4);
        assert_eq!(summary.critical, 1);
        assert_eq!(summary.errors, 1);
        assert_eq!(summary.warnings, 1);
        assert_eq!(summary.info, 1);
        assert!(summary.should_block);
    }

    #[test]
    fn test_can_override() {
        let blocker = GenerationBlocker::default();
        assert!(blocker.can_override());
    }

    #[test]
    fn test_max_violations_limit() {
        let config = GenerationBlockerConfig {
            max_violations: Some(2),
            ..Default::default()
        };
        let blocker = GenerationBlocker::new(config);
        let violations = vec![
            create_test_violation(ViolationSeverity::Warning),
            create_test_violation(ViolationSeverity::Warning),
            create_test_violation(ViolationSeverity::Warning),
        ];

        assert!(blocker.should_block(&violations));
    }
}

