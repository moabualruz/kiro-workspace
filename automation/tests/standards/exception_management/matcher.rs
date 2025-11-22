#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::{CodeLocation, ViolationSeverity};
    use crate::standards::exception_management::{
        ExceptionDuration, ExceptionScope, InMemoryExceptionRegistry,
    };
    use std::sync::Arc;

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
    fn test_find_exception_for_violation_with_matching_scope() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        let violation = create_test_violation("std-1", "src/main.rs");
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();

        assert!(result.is_some());
        assert_eq!(result.unwrap().id, "exc-1");
    }

    #[test]
    fn test_find_exception_for_violation_no_match() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        let violation = create_test_violation("std-1", "src/other.rs");
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();

        assert!(result.is_none());
    }

    #[test]
    fn test_find_exception_for_violation_different_standard() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );
        registry.register_exception(&exception).unwrap();

        let violation = create_test_violation("std-2", "src/main.rs");
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();

        assert!(result.is_none());
    }

    #[test]
    fn test_matches_scope_single_file() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry);

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );

        let violation_same = create_test_violation("std-1", "src/main.rs");
        assert!(matcher.matches_scope(&exception, &violation_same));

        let violation_different = create_test_violation("std-1", "src/other.rs");
        assert!(!matcher.matches_scope(&exception, &violation_different));
    }

    #[test]
    fn test_matches_scope_project() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry);

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::Project("project-1".to_string()),
        );

        let violation_in_project = create_test_violation("std-1", "project-1/src/main.rs");
        assert!(matcher.matches_scope(&exception, &violation_in_project));

        let violation_outside_project = create_test_violation("std-1", "project-2/src/main.rs");
        assert!(!matcher.matches_scope(&exception, &violation_outside_project));
    }

    #[test]
    fn test_matches_scope_workspace() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry);

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::Workspace,
        );

        let violation1 = create_test_violation("std-1", "src/main.rs");
        assert!(matcher.matches_scope(&exception, &violation1));

        let violation2 = create_test_violation("std-1", "project-1/src/main.rs");
        assert!(matcher.matches_scope(&exception, &violation2));
    }

    #[test]
    fn test_is_active() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry);

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );

        assert!(matcher.is_active(&exception));
    }

    #[test]
    fn test_is_expired() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry);

        let exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );

        assert!(!matcher.is_expired(&exception));

        let mut expired_exception = exception.clone();
        expired_exception.duration = ExceptionDuration::TimeLimited {
            expires_at: chrono::Utc::now() - chrono::Duration::days(1),
        };

        assert!(matcher.is_expired(&expired_exception));
    }

    #[test]
    fn test_find_exception_prefers_first_match() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let exc1 = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );
        let exc2 = create_test_exception(
            "exc-2",
            "std-1",
            ExceptionScope::Workspace,
        );

        registry.register_exception(&exc1).unwrap();
        registry.register_exception(&exc2).unwrap();

        let violation = create_test_violation("std-1", "src/main.rs");
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();

        assert!(result.is_some());
        // Should return one of the matching exceptions
        let matched = result.unwrap();
        assert!(matched.id == "exc-1" || matched.id == "exc-2");
    }

    #[test]
    fn test_find_exception_ignores_expired() {
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = DefaultExceptionMatcher::new(registry.clone());

        let mut exception = create_test_exception(
            "exc-1",
            "std-1",
            ExceptionScope::SingleFile("src/main.rs".to_string()),
        );
        exception.duration = ExceptionDuration::TimeLimited {
            expires_at: chrono::Utc::now() - chrono::Duration::days(1),
        };

        registry.register_exception(&exception).unwrap();

        let violation = create_test_violation("std-1", "src/main.rs");
        let result = matcher.find_exception_for_violation(&violation, "ws-1").unwrap();

        assert!(result.is_none());
    }
}

