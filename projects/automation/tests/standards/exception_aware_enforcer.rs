#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};
    use crate::standards::exception_management::{
        ApprovedExceptionRecord, DefaultExceptionMatcher, ExceptionDuration, ExceptionRegistry,
        ExceptionScope, InMemoryExceptionRegistry,
    };

    fn create_test_violation(
        standard_id: &str,
        file_path: &str,
    ) -> StandardViolation {
        StandardViolation::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "rule-1".to_string(),
            ViolationSeverity::Error,
            CodeLocation::new(file_path.to_string(), 10, 5, "context".to_string()),
            "Test violation".to_string(),
            "code snippet".to_string(),
        )
    }

    fn create_test_exception(
        id: &str,
        standard_id: &str,
        scope: ExceptionScope,
    ) -> ApprovedExceptionRecord {
        ApprovedExceptionRecord::new(
            id.to_string(),
            format!("req-{}", id),
            "dev-1".to_string(),
            "ws-1".to_string(),
            standard_id.to_string(),
            "Standard 1".to_string(),
            CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
            "This is a valid rationale for the exception".to_string(),
            scope,
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        )
    }

    #[test]
    fn test_enforce_with_exceptions_no_violations() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        let result = ValidationResult::new();
        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        assert!(enforcement_result.allowed);
    }

    #[test]
    fn test_enforce_with_exceptions_violation_no_exception() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("std-1", "src/main.rs"));

        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        // Should be blocked because there's no exception
        assert!(!enforcement_result.allowed);
    }

    #[test]
    fn test_enforce_with_exceptions_violation_with_exception() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        // Register an exception for the violation
        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("std-1", "src/main.rs"));

        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        // Should be allowed because the exception applies
        assert!(enforcement_result.allowed);
    }

    #[test]
    fn test_filter_violations_with_exceptions_no_exceptions() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        let violations = vec![
            create_test_violation("std-1", "src/main.rs"),
            create_test_violation("std-2", "src/other.rs"),
        ];

        let filtered = enforcer.filter_violations_with_exceptions(&violations, "ws-1").unwrap();

        // All violations should remain
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn test_filter_violations_with_exceptions_partial_match() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        // Register exception for first violation only
        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        let violations = vec![
            create_test_violation("std-1", "src/main.rs"),
            create_test_violation("std-2", "src/other.rs"),
        ];

        let filtered = enforcer.filter_violations_with_exceptions(&violations, "ws-1").unwrap();

        // Only the second violation should remain
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].standard_id, "std-2");
    }

    #[test]
    fn test_filter_violations_with_exceptions_all_match() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        // Register workspace-level exception
        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::Workspace,
        );
        registry.register_exception(&exception).unwrap();

        let violations = vec![
            create_test_violation("std-1", "src/main.rs"),
            create_test_violation("std-1", "src/other.rs"),
        ];

        let filtered = enforcer.filter_violations_with_exceptions(&violations, "ws-1").unwrap();

        // All violations should be filtered out
        assert_eq!(filtered.len(), 0);
    }

    #[test]
    fn test_enforce_with_exceptions_mixed_violations() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        // Register exception for std-1
        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::Workspace,
        );
        registry.register_exception(&exception).unwrap();

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("std-1", "src/main.rs"));
        result.add_violation(create_test_violation("std-2", "src/other.rs"));

        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        // Should be blocked because std-2 violation has no exception
        assert!(!enforcement_result.allowed);
    }

    #[test]
    fn test_enforce_with_exceptions_all_have_exceptions() {
        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
        let enforcer = DefaultExceptionAwareEnforcer::new(config, matcher);

        // Register exceptions for both standards
        let exc1 = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::Workspace,
        );
        let exc2 = create_test_exception(
            "exc-2",
            "std-2",
            ExceptionScope::Workspace,
        );
        registry.register_exception(&exc1).unwrap();
        registry.register_exception(&exc2).unwrap();

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("std-1", "src/main.rs"));
        result.add_violation(create_test_violation("std-2", "src/other.rs"));

        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        // Should be allowed because all violations have exceptions
        assert!(enforcement_result.allowed);
    }
}

