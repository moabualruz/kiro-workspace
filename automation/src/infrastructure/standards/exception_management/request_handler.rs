use crate::infrastructure::standards::enforcement_types::CodeLocation;
use crate::infrastructure::standards::exception_management::{
    ExceptionDuration, ExceptionManagementError, ExceptionManagementResult, ExceptionRequest,
    ExceptionScope,
};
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
    fn create_request(
        &self,
        request: CreateExceptionRequest,
    ) -> ExceptionManagementResult<ExceptionRequest>;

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
    fn create_request(
        &self,
        request: CreateExceptionRequest,
    ) -> ExceptionManagementResult<ExceptionRequest> {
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
        exception_request
            .validate()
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
        scope
            .validate()
            .map_err(|e| ExceptionManagementError::InvalidScope(e))
    }

    fn validate_duration(&self, duration: &ExceptionDuration) -> ExceptionManagementResult<()> {
        duration
            .validate()
            .map_err(|e| ExceptionManagementError::InvalidDuration(e))
    }
}
