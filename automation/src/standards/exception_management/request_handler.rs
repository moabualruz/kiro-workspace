use crate::standards::exception_management::{
    ExceptionManagementError, ExceptionManagementResult, ExceptionRequest, ExceptionScope,
    ExceptionDuration,
};
use crate::standards::enforcement_types::CodeLocation;
use uuid::Uuid;

/// Input for creating an exception request
#[derive(Debug, Clone)]
pub struct CreateExceptionRequest {
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_location: CodeLocation,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
}

/// Handler for exception requests
pub trait ExceptionRequestHandler: Send + Sync {
    /// Create a new exception request
    fn create_request(&self, request: CreateExceptionRequest) -> ExceptionManagementResult<ExceptionRequest>;

    /// Validate an exception request
    fn validate_request(&self, request: &CreateExceptionRequest) -> ExceptionManagementResult<()>;

    /// Validate the rationale
    fn validate_rationale(&self, rationale: &str) -> ExceptionManagementResult<()>;

    /// Validate the scope
    fn validate_scope(&self, scope: &ExceptionScope) -> ExceptionManagementResult<()>;

    /// Validate the duration
    fn validate_duration(&self, duration: &ExceptionDuration) -> ExceptionManagementResult<()>;
}

/// Default implementation of ExceptionRequestHandler
pub struct DefaultExceptionRequestHandler;

impl ExceptionRequestHandler for DefaultExceptionRequestHandler {
    fn create_request(&self, request: CreateExceptionRequest) -> ExceptionManagementResult<ExceptionRequest> {
        // Validate the request first
        self.validate_request(&request)?;

        // Generate a unique ID for the request
        let id = Uuid::new_v4().to_string();

        // Create the exception request
        let exception_request = ExceptionRequest::new(
            id,
            request.developer_id,
            request.workspace_id,
            request.standard_id,
            request.standard_name,
            request.violation_location,
            request.rationale,
            request.scope,
            request.duration,
        );

        // Validate the created request
        exception_request.validate()
            .map_err(|e| ExceptionManagementError::ValidationError(e))?;

        Ok(exception_request)
    }

    fn validate_request(&self, request: &CreateExceptionRequest) -> ExceptionManagementResult<()> {
        // Validate developer ID
        if request.developer_id.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Developer ID cannot be empty".to_string(),
            ));
        }

        // Validate workspace ID
        if request.workspace_id.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Workspace ID cannot be empty".to_string(),
            ));
        }

        // Validate standard ID
        if request.standard_id.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Standard ID cannot be empty".to_string(),
            ));
        }

        // Validate rationale
        self.validate_rationale(&request.rationale)?;

        // Validate scope
        self.validate_scope(&request.scope)?;

        // Validate duration
        self.validate_duration(&request.duration)?;

        // Validate code location
        if request.violation_location.file.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "File path cannot be empty".to_string(),
            ));
        }

        if request.violation_location.line == 0 {
            return Err(ExceptionManagementError::ValidationError(
                "Line number must be greater than 0".to_string(),
            ));
        }

        Ok(())
    }

    fn validate_rationale(&self, rationale: &str) -> ExceptionManagementResult<()> {
        if rationale.is_empty() {
            return Err(ExceptionManagementError::ValidationError(
                "Rationale cannot be empty".to_string(),
            ));
        }

        if rationale.len() < 10 {
            return Err(ExceptionManagementError::ValidationError(
                "Rationale must be at least 10 characters".to_string(),
            ));
        }

        if rationale.len() > 1000 {
            return Err(ExceptionManagementError::ValidationError(
                "Rationale must not exceed 1000 characters".to_string(),
            ));
        }

        Ok(())
    }

    fn validate_scope(&self, scope: &ExceptionScope) -> ExceptionManagementResult<()> {
        scope.validate()
            .map_err(|e| ExceptionManagementError::InvalidScope(e))
    }

    fn validate_duration(&self, duration: &ExceptionDuration) -> ExceptionManagementResult<()> {
        duration.validate()
            .map_err(|e| ExceptionManagementError::InvalidDuration(e))
    }
}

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
