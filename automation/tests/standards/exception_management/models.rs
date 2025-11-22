#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exception_scope_validation() {
        assert!(ExceptionScope::SingleFile("src/main.rs".to_string())
            .validate()
            .is_ok());
        assert!(ExceptionScope::SingleFile("".to_string()).validate().is_err());
        assert!(ExceptionScope::Project("project-1".to_string())
            .validate()
            .is_ok());
        assert!(ExceptionScope::Workspace.validate().is_ok());
    }

    #[test]
    fn test_exception_scope_matches() {
        let single_file = ExceptionScope::SingleFile("src/main.rs".to_string());
        assert!(single_file.matches("src/main.rs"));
        assert!(!single_file.matches("src/other.rs"));

        let project = ExceptionScope::Project("project-1".to_string());
        assert!(project.matches("project-1/src/main.rs"));
        assert!(!project.matches("project-2/src/main.rs"));

        let workspace = ExceptionScope::Workspace;
        assert!(workspace.matches("src/main.rs"));
        assert!(workspace.matches("project-1/src/main.rs"));
    }

    #[test]
    fn test_exception_duration_validation() {
        assert!(ExceptionDuration::Permanent.validate().is_ok());

        let future = Utc::now() + chrono::Duration::days(1);
        assert!(ExceptionDuration::TimeLimited { expires_at: future }
            .validate()
            .is_ok());

        let past = Utc::now() - chrono::Duration::days(1);
        assert!(ExceptionDuration::TimeLimited { expires_at: past }
            .validate()
            .is_err());
    }

    #[test]
    fn test_exception_duration_is_expired() {
        assert!(!ExceptionDuration::Permanent.is_expired());

        let future = Utc::now() + chrono::Duration::days(1);
        assert!(!ExceptionDuration::TimeLimited { expires_at: future }.is_expired());

        let past = Utc::now() - chrono::Duration::days(1);
        assert!(ExceptionDuration::TimeLimited { expires_at: past }.is_expired());
    }

    #[test]
    fn test_exception_request_creation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let request = ExceptionRequest::new(
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location,
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        );

        assert_eq!(request.id, "req-1");
        assert_eq!(request.status, RequestStatus::Pending);
    }

    #[test]
    fn test_exception_request_validation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let valid_request = ExceptionRequest::new(
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location.clone(),
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        );

        assert!(valid_request.validate().is_ok());

        let short_rationale = ExceptionRequest::new(
            "req-2".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location.clone(),
            "short".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        );

        assert!(short_rationale.validate().is_err());
    }

    #[test]
    fn test_approved_exception_record_creation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let record = ApprovedExceptionRecord::new(
            "exc-1".to_string(),
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location,
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        );

        assert_eq!(record.id, "exc-1");
        assert_eq!(record.status, ExceptionStatus::Active);
        assert!(record.is_active());
    }

    #[test]
    fn test_approved_exception_record_matches_violation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let record = ApprovedExceptionRecord::new(
            "exc-1".to_string(),
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location.clone(),
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        );

        assert!(record.matches_violation(&location));

        let different_location = CodeLocation::new("src/other.rs".to_string(), 10, 5, "context".to_string());
        assert!(!record.matches_violation(&different_location));
    }
}

