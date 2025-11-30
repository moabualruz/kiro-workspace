use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionDuration, ExceptionRegistry, ExceptionScope, ExceptionStatus,
    InMemoryExceptionRegistry,
};

/// Property 6: Exception Recording
/// For any approved exception, the system should record it with approval timestamp, approver,
/// duration, and scope.
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_completeness() {
    let registry = InMemoryExceptionRegistry::new();

    let exception = ApprovedExceptionRecord::new(
        "exc-1".to_string(),
        "req-1".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        Some("Approved for legitimate use case".to_string()),
    );

    assert!(registry.register_exception(&exception).is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap();
    assert!(retrieved.is_some());

    let retrieved_exc = retrieved.unwrap();
    assert_eq!(retrieved_exc.id, "exc-1");
    assert_eq!(retrieved_exc.request_id, "req-1");
    assert_eq!(retrieved_exc.developer_id, "dev-1");
    assert_eq!(retrieved_exc.workspace_id, "ws-1");
    assert_eq!(retrieved_exc.standard_id, "std-1");
    assert_eq!(retrieved_exc.approver_id, "admin-1");
    assert_eq!(retrieved_exc.status, ExceptionStatus::Active);
    assert!(retrieved_exc.approval_notes.is_some());
}

/// Property 7: Exception Recording Persistence
/// For any registered exception, retrieving it should return the exact same data that was
/// registered, including all metadata.
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_persistence() {
    let registry = InMemoryExceptionRegistry::new();

    let exception = ApprovedExceptionRecord::new(
        "exc-1".to_string(),
        "req-1".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::Project("project-1".to_string()),
        ExceptionDuration::TimeLimited {
            expires_at: chrono::Utc::now() + chrono::Duration::days(30),
        },
        "admin-1".to_string(),
        None,
    );

    assert!(registry.register_exception(&exception).is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();

    // Verify all fields match
    assert_eq!(retrieved.id, exception.id);
    assert_eq!(retrieved.request_id, exception.request_id);
    assert_eq!(retrieved.developer_id, exception.developer_id);
    assert_eq!(retrieved.workspace_id, exception.workspace_id);
    assert_eq!(retrieved.standard_id, exception.standard_id);
    assert_eq!(retrieved.standard_name, exception.standard_name);
    assert_eq!(retrieved.rationale, exception.rationale);
    assert_eq!(retrieved.scope, exception.scope);
    assert_eq!(retrieved.approver_id, exception.approver_id);
    assert_eq!(retrieved.status, exception.status);
}

/// Property 8: Exception Recording Uniqueness
/// For any exception ID, only one exception should be recorded with that ID. Attempting to
/// register a duplicate should fail.
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_uniqueness() {
    let registry = InMemoryExceptionRegistry::new();

    let exception = ApprovedExceptionRecord::new(
        "exc-1".to_string(),
        "req-1".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    );

    // First registration should succeed
    assert!(registry.register_exception(&exception).is_ok());

    // Second registration with same ID should fail
    assert!(registry.register_exception(&exception).is_err());
}

/// Property 9: Exception Recording with Different Scopes
/// For any exception with different scopes (SingleFile, Project, Workspace), the system
/// should record and retrieve them correctly.
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_with_different_scopes() {
    let registry = InMemoryExceptionRegistry::new();

    // Single file scope
    let exc_file = ApprovedExceptionRecord::new(
        "exc-file".to_string(),
        "req-file".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    );

    // Project scope
    let exc_project = ApprovedExceptionRecord::new(
        "exc-project".to_string(),
        "req-project".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new(
            "project-1/src/main.rs".to_string(),
            10,
            5,
            "context".to_string(),
        ),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::Project("project-1".to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    );

    // Workspace scope
    let exc_workspace = ApprovedExceptionRecord::new(
        "exc-workspace".to_string(),
        "req-workspace".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("any/path/file.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::Workspace,
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    );

    assert!(registry.register_exception(&exc_file).is_ok());
    assert!(registry.register_exception(&exc_project).is_ok());
    assert!(registry.register_exception(&exc_workspace).is_ok());

    // Verify all are recorded correctly
    assert!(registry.get_by_id("exc-file").unwrap().is_some());
    assert!(registry.get_by_id("exc-project").unwrap().is_some());
    assert!(registry.get_by_id("exc-workspace").unwrap().is_some());
}

/// Property 10: Exception Recording with Different Durations
/// For any exception with different durations (Permanent, TimeLimited), the system should
/// record and retrieve them correctly.
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_with_different_durations() {
    let registry = InMemoryExceptionRegistry::new();

    // Permanent duration
    let exc_permanent = ApprovedExceptionRecord::new(
        "exc-permanent".to_string(),
        "req-permanent".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    );

    // Time-limited duration
    let future = chrono::Utc::now() + chrono::Duration::days(30);
    let exc_limited = ApprovedExceptionRecord::new(
        "exc-limited".to_string(),
        "req-limited".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        ExceptionDuration::TimeLimited { expires_at: future },
        "admin-1".to_string(),
        None,
    );

    assert!(registry.register_exception(&exc_permanent).is_ok());
    assert!(registry.register_exception(&exc_limited).is_ok());

    // Verify both are recorded correctly
    let perm = registry.get_by_id("exc-permanent").unwrap().unwrap();
    assert_eq!(perm.duration, ExceptionDuration::Permanent);

    let limited = registry.get_by_id("exc-limited").unwrap().unwrap();
    match limited.duration {
        ExceptionDuration::TimeLimited { expires_at } => {
            assert!(expires_at > chrono::Utc::now());
        },
        _ => panic!("Expected TimeLimited duration"),
    }
}

/// Property 11: Exception Recording Timestamp Accuracy
/// For any registered exception, the approval_timestamp should be set to the current time
/// (within a reasonable margin).
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_timestamp_accuracy() {
    let registry = InMemoryExceptionRegistry::new();

    let before = chrono::Utc::now();

    let exception = ApprovedExceptionRecord::new(
        "exc-1".to_string(),
        "req-1".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    );

    assert!(registry.register_exception(&exception).is_ok());

    let after = chrono::Utc::now();

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();

    // Timestamp should be between before and after
    assert!(retrieved.approval_timestamp >= before);
    assert!(retrieved.approval_timestamp <= after);
}

/// Property 12: Exception Recording Status
/// For any newly registered exception, the status should be Active.
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_initial_status() {
    let registry = InMemoryExceptionRegistry::new();

    let exception = ApprovedExceptionRecord::new(
        "exc-1".to_string(),
        "req-1".to_string(),
        "dev-1".to_string(),
        "ws-1".to_string(),
        "std-1".to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    );

    assert!(registry.register_exception(&exception).is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Active);
}

/// Property 13: Exception Recording Metadata Preservation
/// For any registered exception, all metadata (developer_id, standard_id, approver_id, etc.)
/// should be preserved exactly as provided.
/// **Feature: standards-exception-management, Property 6: Exception Recording**
/// **Validates: Requirements F4-5-3.1**
#[test]
fn test_exception_recording_metadata_preservation() {
    let registry = InMemoryExceptionRegistry::new();

    let exception = ApprovedExceptionRecord::new(
        "exc-1".to_string(),
        "req-1".to_string(),
        "dev-123".to_string(),
        "ws-456".to_string(),
        "std-789".to_string(),
        "Custom Standard Name".to_string(),
        CodeLocation::new(
            "src/custom/path.rs".to_string(),
            42,
            15,
            "custom context".to_string(),
        ),
        "This is a custom rationale with special characters: !@#$%".to_string(),
        ExceptionScope::Project("custom-project".to_string()),
        ExceptionDuration::Permanent,
        "admin-xyz".to_string(),
        Some("Custom approval notes".to_string()),
    );

    assert!(registry.register_exception(&exception).is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();

    // Verify all metadata is preserved
    assert_eq!(retrieved.developer_id, "dev-123");
    assert_eq!(retrieved.workspace_id, "ws-456");
    assert_eq!(retrieved.standard_id, "std-789");
    assert_eq!(retrieved.standard_name, "Custom Standard Name");
    assert_eq!(retrieved.violation_location.file, "src/custom/path.rs");
    assert_eq!(retrieved.violation_location.line, 42);
    assert_eq!(retrieved.violation_location.column, 15);
    assert_eq!(
        retrieved.rationale,
        "This is a custom rationale with special characters: !@#$%"
    );
    assert_eq!(retrieved.approver_id, "admin-xyz");
    assert_eq!(
        retrieved.approval_notes,
        Some("Custom approval notes".to_string())
    );
}
