use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    CreateExceptionRequest, DefaultExceptionRequestHandler, ExceptionDuration,
    ExceptionRequestHandler, ExceptionScope, RequestStatus,
};

/// Property 1: Exception Request Validation Completeness
/// For any exception request, if it is created successfully, it must contain all required fields
/// (developer_id, standard_id, rationale, scope, duration).
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_exception_request_validation_completeness() {
    let handler = DefaultExceptionRequestHandler;

    // Test 1: Valid request with all required fields
    let valid_request = CreateExceptionRequest {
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
    };

    let result = handler.create_request(valid_request);
    assert!(result.is_ok());

    let exception_request = result.unwrap();
    assert!(!exception_request.id.is_empty());
    assert_eq!(exception_request.developer_id, "dev-1");
    assert_eq!(exception_request.workspace_id, "ws-1");
    assert_eq!(exception_request.standard_id, "std-1");
    assert_eq!(
        exception_request.rationale,
        "This is a valid rationale for the exception"
    );
    assert_eq!(exception_request.status, RequestStatus::Pending);
}

/// Property 2: Request Validation Consistency
/// For any exception request, validation should be deterministic—the same request should always
/// produce the same validation result.
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_exception_request_validation_consistency() {
    let handler = DefaultExceptionRequestHandler;

    let request = CreateExceptionRequest {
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
    };

    // Validate the same request multiple times
    let result1 = handler.validate_request(&request);
    let result2 = handler.validate_request(&request);
    let result3 = handler.validate_request(&request);

    // All results should be the same
    assert_eq!(result1.is_ok(), result2.is_ok());
    assert_eq!(result2.is_ok(), result3.is_ok());
    assert!(result1.is_ok());
}

/// Property 3: Rationale Validation Boundaries
/// For any rationale string, validation should reject strings shorter than 10 characters
/// and longer than 1000 characters, while accepting strings within the valid range.
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_rationale_validation_boundaries() {
    let handler = DefaultExceptionRequestHandler;

    // Test too short rationale (less than 10 characters)
    assert!(handler.validate_rationale("short").is_err());
    assert!(handler.validate_rationale("123456789").is_err());

    // Test exactly 10 characters (should be valid)
    assert!(handler.validate_rationale("1234567890").is_ok());

    // Test valid rationale
    assert!(handler
        .validate_rationale("This is a valid rationale")
        .is_ok());

    // Test exactly 1000 characters (should be valid)
    let max_valid = "a".repeat(1000);
    assert!(handler.validate_rationale(&max_valid).is_ok());

    // Test too long rationale (more than 1000 characters)
    let too_long = "a".repeat(1001);
    assert!(handler.validate_rationale(&too_long).is_err());
}

/// Property 4: Scope Validation
/// For any exception scope, validation should accept valid scopes (SingleFile with non-empty path,
/// Project with non-empty ID, or Workspace) and reject invalid scopes.
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_scope_validation() {
    let handler = DefaultExceptionRequestHandler;

    // Valid scopes
    assert!(handler
        .validate_scope(&ExceptionScope::SingleFile("src/main.rs".to_string()))
        .is_ok());
    assert!(handler
        .validate_scope(&ExceptionScope::Project("project-1".to_string()))
        .is_ok());
    assert!(handler.validate_scope(&ExceptionScope::Workspace).is_ok());

    // Invalid scopes
    assert!(handler
        .validate_scope(&ExceptionScope::SingleFile(String::new()))
        .is_err());
    assert!(handler
        .validate_scope(&ExceptionScope::Project(String::new()))
        .is_err());
}

/// Property 5: Duration Validation
/// For any exception duration, validation should accept Permanent and future-dated TimeLimited
/// durations, while rejecting past-dated or current-time TimeLimited durations.
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_duration_validation() {
    let handler = DefaultExceptionRequestHandler;

    // Valid durations
    assert!(handler
        .validate_duration(&ExceptionDuration::Permanent)
        .is_ok());

    let future = chrono::Utc::now() + chrono::Duration::days(1);
    assert!(handler
        .validate_duration(&ExceptionDuration::TimeLimited { expires_at: future })
        .is_ok());

    // Invalid durations
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    assert!(handler
        .validate_duration(&ExceptionDuration::TimeLimited { expires_at: past })
        .is_err());
}

/// Property 6: Request Rejection on Missing Fields
/// For any exception request with missing or empty required fields, the system should reject
/// the request with a validation error.
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_request_rejection_on_missing_fields() {
    let handler = DefaultExceptionRequestHandler;

    // Missing developer_id
    let mut request = CreateExceptionRequest {
        developer_id: String::new(),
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
    };
    assert!(handler.validate_request(&request).is_err());

    // Missing workspace_id
    request.developer_id = "dev-1".to_string();
    request.workspace_id = String::new();
    assert!(handler.validate_request(&request).is_err());

    // Missing standard_id
    request.workspace_id = "ws-1".to_string();
    request.standard_id = String::new();
    assert!(handler.validate_request(&request).is_err());

    // Missing rationale
    request.standard_id = "std-1".to_string();
    request.rationale = String::new();
    assert!(handler.validate_request(&request).is_err());

    // Invalid file path
    request.rationale = "This is a valid rationale for the exception".to_string();
    request.violation_location.file = String::new();
    assert!(handler.validate_request(&request).is_err());

    // Invalid line number
    request.violation_location.file = "src/main.rs".to_string();
    request.violation_location.line = 0;
    assert!(handler.validate_request(&request).is_err());
}

/// Property 7: Request Creation Idempotency
/// For any valid exception request, creating the request multiple times should produce
/// different request IDs but identical content.
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_request_creation_idempotency() {
    let handler = DefaultExceptionRequestHandler;

    let request = CreateExceptionRequest {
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
    };

    let result1 = handler.create_request(request.clone()).unwrap();
    let result2 = handler.create_request(request.clone()).unwrap();

    // IDs should be different
    assert_ne!(result1.id, result2.id);

    // Content should be identical
    assert_eq!(result1.developer_id, result2.developer_id);
    assert_eq!(result1.workspace_id, result2.workspace_id);
    assert_eq!(result1.standard_id, result2.standard_id);
    assert_eq!(result1.rationale, result2.rationale);
    assert_eq!(result1.status, result2.status);
}

/// Property 8: Validation Error Messages
/// For any invalid exception request, the system should provide a clear error message
/// indicating what validation failed.
/// **Feature: standards-exception-management, Property 1: Exception Request Validation**
/// **Validates: Requirements F4-5-1.4**
#[test]
fn test_validation_error_messages() {
    let handler = DefaultExceptionRequestHandler;

    // Test empty rationale error message
    let result = handler.validate_rationale("");
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Rationale") || error_msg.contains("empty"));

    // Test short rationale error message
    let result = handler.validate_rationale("short");
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Rationale") || error_msg.contains("10"));

    // Test long rationale error message
    let long_rationale = "a".repeat(1001);
    let result = handler.validate_rationale(&long_rationale);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Rationale") || error_msg.contains("1000"));
}
