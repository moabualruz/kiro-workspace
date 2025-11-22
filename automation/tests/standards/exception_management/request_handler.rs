#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use crate::standards::exception_management::models::RequestStatus;

    fn create_valid_request() -> CreateExceptionRequest {
        CreateExceptionRequest {
            developer_id: "dev-1".to_string(),
            workspace_id: "ws-1".to_string(),
            standard_id: "std-1".to_string(),
            standard_name: "Standard 1".to_string(),
            violation_location: CodeLocation::new(
                "src/main.rs".to_string(),
                10,
                5,
                "context".to_string(),
            ),
            rationale: "This is a valid rationale for the exception".to_string(),
            scope: ExceptionScope::SingleFile("src/main.rs".to_string()),
            duration: ExceptionDuration::Permanent,
        }
    }

    #[test]
    fn test_create_valid_request() {
        let handler = DefaultExceptionRequestHandler;
        let request = create_valid_request();

        let result = handler.create_request(request);
        assert!(result.is_ok());

        let exception_request = result.unwrap();
        assert_eq!(exception_request.developer_id, "dev-1");
        assert_eq!(exception_request.workspace_id, "ws-1");
        assert_eq!(exception_request.standard_id, "std-1");
        assert_eq!(exception_request.status, RequestStatus::Pending);
    }

    #[test]
    fn test_create_request_with_empty_developer_id() {
        let handler = DefaultExceptionRequestHandler;
        let mut request = create_valid_request();
        request.developer_id = String::new();

        let result = handler.create_request(request);
        assert!(result.is_err());
    }

    #[test]
    fn test_create_request_with_empty_workspace_id() {
        let handler = DefaultExceptionRequestHandler;
        let mut request = create_valid_request();
        request.workspace_id = String::new();

        let result = handler.create_request(request);
        assert!(result.is_err());
    }

    #[test]
    fn test_create_request_with_empty_standard_id() {
        let handler = DefaultExceptionRequestHandler;
        let mut request = create_valid_request();
        request.standard_id = String::new();

        let result = handler.create_request(request);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rationale_empty() {
        let handler = DefaultExceptionRequestHandler;
        let result = handler.validate_rationale("");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rationale_too_short() {
        let handler = DefaultExceptionRequestHandler;
        let result = handler.validate_rationale("short");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rationale_too_long() {
        let handler = DefaultExceptionRequestHandler;
        let long_rationale = "a".repeat(1001);
        let result = handler.validate_rationale(&long_rationale);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rationale_valid() {
        let handler = DefaultExceptionRequestHandler;
        let result = handler.validate_rationale("This is a valid rationale");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_scope_single_file_valid() {
        let handler = DefaultExceptionRequestHandler;
        let scope = ExceptionScope::SingleFile("src/main.rs".to_string());
        let result = handler.validate_scope(&scope);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_scope_single_file_empty() {
        let handler = DefaultExceptionRequestHandler;
        let scope = ExceptionScope::SingleFile(String::new());
        let result = handler.validate_scope(&scope);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_scope_project_valid() {
        let handler = DefaultExceptionRequestHandler;
        let scope = ExceptionScope::Project("project-1".to_string());
        let result = handler.validate_scope(&scope);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_scope_workspace() {
        let handler = DefaultExceptionRequestHandler;
        let scope = ExceptionScope::Workspace;
        let result = handler.validate_scope(&scope);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_duration_permanent() {
        let handler = DefaultExceptionRequestHandler;
        let duration = ExceptionDuration::Permanent;
        let result = handler.validate_duration(&duration);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_duration_time_limited_future() {
        let handler = DefaultExceptionRequestHandler;
        let future = Utc::now() + chrono::Duration::days(1);
        let duration = ExceptionDuration::TimeLimited { expires_at: future };
        let result = handler.validate_duration(&duration);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_duration_time_limited_past() {
        let handler = DefaultExceptionRequestHandler;
        let past = Utc::now() - chrono::Duration::days(1);
        let duration = ExceptionDuration::TimeLimited { expires_at: past };
        let result = handler.validate_duration(&duration);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_request_all_fields_valid() {
        let handler = DefaultExceptionRequestHandler;
        let request = create_valid_request();
        let result = handler.validate_request(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_request_empty_file_path() {
        let handler = DefaultExceptionRequestHandler;
        let mut request = create_valid_request();
        request.violation_location.file = String::new();
        let result = handler.validate_request(&request);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_request_zero_line_number() {
        let handler = DefaultExceptionRequestHandler;
        let mut request = create_valid_request();
        request.violation_location.line = 0;
        let result = handler.validate_request(&request);
        assert!(result.is_err());
    }
}

