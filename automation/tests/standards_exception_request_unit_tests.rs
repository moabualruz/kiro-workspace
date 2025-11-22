use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    CreateExceptionRequest, DefaultExceptionRequestHandler, ExceptionDuration,
    ExceptionRequestHandler, ExceptionScope, RequestStatus,
};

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

/// Test valid request creation
#[test]
fn test_valid_request_creation() {
    let handler = DefaultExceptionRequestHandler;
    let request = create_valid_request();

    let result = handler.create_request(request);
    assert!(result.is_ok());

    let exception_request = result.unwrap();
    assert_eq!(exception_request.developer_id, "dev-1");
    assert_eq!(exception_request.workspace_id, "ws-1");
    assert_eq!(exception_request.standard_id, "std-1");
    assert_eq!(exception_request.standard_name, "Standard 1");
    assert_eq!(
        exception_request.rationale,
        "This is a valid rationale for the exception"
    );
    assert_eq!(exception_request.status, RequestStatus::Pending);
    assert!(!exception_request.id.is_empty());
}

/// Test invalid rationale rejection - empty
#[test]
fn test_invalid_rationale_rejection_empty() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.rationale = String::new();

    let result = handler.create_request(request);
    assert!(result.is_err());
}

/// Test invalid rationale rejection - too short
#[test]
fn test_invalid_rationale_rejection_too_short() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.rationale = "short".to_string();

    let result = handler.create_request(request);
    assert!(result.is_err());
}

/// Test invalid rationale rejection - too long
#[test]
fn test_invalid_rationale_rejection_too_long() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.rationale = "a".repeat(1001);

    let result = handler.create_request(request);
    assert!(result.is_err());
}

/// Test invalid scope rejection - empty file path
#[test]
fn test_invalid_scope_rejection_empty_file() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.scope = ExceptionScope::SingleFile(String::new());

    let result = handler.create_request(request);
    assert!(result.is_err());
}

/// Test invalid scope rejection - empty project ID
#[test]
fn test_invalid_scope_rejection_empty_project() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.scope = ExceptionScope::Project(String::new());

    let result = handler.create_request(request);
    assert!(result.is_err());
}

/// Test invalid duration rejection - past expiration
#[test]
fn test_invalid_duration_rejection_past_expiration() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    request.duration = ExceptionDuration::TimeLimited { expires_at: past };

    let result = handler.create_request(request);
    assert!(result.is_err());
}

/// Test valid request with time-limited duration
#[test]
fn test_valid_request_with_time_limited_duration() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    let future = chrono::Utc::now() + chrono::Duration::days(30);
    request.duration = ExceptionDuration::TimeLimited { expires_at: future };

    let result = handler.create_request(request);
    assert!(result.is_ok());

    let exception_request = result.unwrap();
    assert_eq!(
        exception_request.duration,
        ExceptionDuration::TimeLimited { expires_at: future }
    );
}

/// Test valid request with project scope
#[test]
fn test_valid_request_with_project_scope() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.scope = ExceptionScope::Project("project-1".to_string());

    let result = handler.create_request(request);
    assert!(result.is_ok());

    let exception_request = result.unwrap();
    assert_eq!(
        exception_request.scope,
        ExceptionScope::Project("project-1".to_string())
    );
}

/// Test valid request with workspace scope
#[test]
fn test_valid_request_with_workspace_scope() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.scope = ExceptionScope::Workspace;

    let result = handler.create_request(request);
    assert!(result.is_ok());

    let exception_request = result.unwrap();
    assert_eq!(exception_request.scope, ExceptionScope::Workspace);
}

/// Test request validation with empty developer ID
#[test]
fn test_request_validation_empty_developer_id() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.developer_id = String::new();

    let result = handler.validate_request(&request);
    assert!(result.is_err());
}

/// Test request validation with empty workspace ID
#[test]
fn test_request_validation_empty_workspace_id() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.workspace_id = String::new();

    let result = handler.validate_request(&request);
    assert!(result.is_err());
}

/// Test request validation with empty standard ID
#[test]
fn test_request_validation_empty_standard_id() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.standard_id = String::new();

    let result = handler.validate_request(&request);
    assert!(result.is_err());
}

/// Test request validation with empty file path
#[test]
fn test_request_validation_empty_file_path() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.violation_location.file = String::new();

    let result = handler.validate_request(&request);
    assert!(result.is_err());
}

/// Test request validation with zero line number
#[test]
fn test_request_validation_zero_line_number() {
    let handler = DefaultExceptionRequestHandler;
    let mut request = create_valid_request();
    request.violation_location.line = 0;

    let result = handler.validate_request(&request);
    assert!(result.is_err());
}

/// Test rationale validation - minimum valid length
#[test]
fn test_rationale_validation_minimum_valid_length() {
    let handler = DefaultExceptionRequestHandler;
    let result = handler.validate_rationale("1234567890");
    assert!(result.is_ok());
}

/// Test rationale validation - maximum valid length
#[test]
fn test_rationale_validation_maximum_valid_length() {
    let handler = DefaultExceptionRequestHandler;
    let max_valid = "a".repeat(1000);
    let result = handler.validate_rationale(&max_valid);
    assert!(result.is_ok());
}

/// Test scope validation - single file with valid path
#[test]
fn test_scope_validation_single_file_valid() {
    let handler = DefaultExceptionRequestHandler;
    let scope = ExceptionScope::SingleFile("src/main.rs".to_string());
    let result = handler.validate_scope(&scope);
    assert!(result.is_ok());
}

/// Test scope validation - project with valid ID
#[test]
fn test_scope_validation_project_valid() {
    let handler = DefaultExceptionRequestHandler;
    let scope = ExceptionScope::Project("project-1".to_string());
    let result = handler.validate_scope(&scope);
    assert!(result.is_ok());
}

/// Test scope validation - workspace
#[test]
fn test_scope_validation_workspace() {
    let handler = DefaultExceptionRequestHandler;
    let scope = ExceptionScope::Workspace;
    let result = handler.validate_scope(&scope);
    assert!(result.is_ok());
}

/// Test duration validation - permanent
#[test]
fn test_duration_validation_permanent() {
    let handler = DefaultExceptionRequestHandler;
    let duration = ExceptionDuration::Permanent;
    let result = handler.validate_duration(&duration);
    assert!(result.is_ok());
}

/// Test duration validation - future time-limited
#[test]
fn test_duration_validation_future_time_limited() {
    let handler = DefaultExceptionRequestHandler;
    let future = chrono::Utc::now() + chrono::Duration::days(1);
    let duration = ExceptionDuration::TimeLimited { expires_at: future };
    let result = handler.validate_duration(&duration);
    assert!(result.is_ok());
}

/// Test duration validation - past time-limited
#[test]
fn test_duration_validation_past_time_limited() {
    let handler = DefaultExceptionRequestHandler;
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    let duration = ExceptionDuration::TimeLimited { expires_at: past };
    let result = handler.validate_duration(&duration);
    assert!(result.is_err());
}

/// Test request creation generates unique IDs
#[test]
fn test_request_creation_generates_unique_ids() {
    let handler = DefaultExceptionRequestHandler;
    let request = create_valid_request();

    let result1 = handler.create_request(request.clone()).unwrap();
    let result2 = handler.create_request(request.clone()).unwrap();

    assert_ne!(result1.id, result2.id);
}

/// Test request creation sets pending status
#[test]
fn test_request_creation_sets_pending_status() {
    let handler = DefaultExceptionRequestHandler;
    let request = create_valid_request();

    let result = handler.create_request(request).unwrap();
    assert_eq!(result.status, RequestStatus::Pending);
}

/// Test request creation preserves all fields
#[test]
fn test_request_creation_preserves_all_fields() {
    let handler = DefaultExceptionRequestHandler;
    let request = create_valid_request();

    let result = handler.create_request(request.clone()).unwrap();

    assert_eq!(result.developer_id, request.developer_id);
    assert_eq!(result.workspace_id, request.workspace_id);
    assert_eq!(result.standard_id, request.standard_id);
    assert_eq!(result.standard_name, request.standard_name);
    assert_eq!(result.rationale, request.rationale);
    assert_eq!(result.scope, request.scope);
    assert_eq!(result.duration, request.duration);
}

/// Test error message for empty rationale
#[test]
fn test_error_message_empty_rationale() {
    let handler = DefaultExceptionRequestHandler;
    let result = handler.validate_rationale("");
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Rationale"));
}

/// Test error message for short rationale
#[test]
fn test_error_message_short_rationale() {
    let handler = DefaultExceptionRequestHandler;
    let result = handler.validate_rationale("short");
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Rationale") || error.to_string().contains("10"));
}

/// Test error message for long rationale
#[test]
fn test_error_message_long_rationale() {
    let handler = DefaultExceptionRequestHandler;
    let long_rationale = "a".repeat(1001);
    let result = handler.validate_rationale(&long_rationale);
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("Rationale") || error.to_string().contains("1000"));
}
