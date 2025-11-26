use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionDuration, ExceptionRegistry, ExceptionScope, ExceptionStatus,
    InMemoryExceptionRegistry,
};

fn create_test_exception(
    id: &str,
    developer_id: &str,
    workspace_id: &str,
    standard_id: &str,
    duration: ExceptionDuration,
) -> ApprovedExceptionRecord {
    ApprovedExceptionRecord::new(
        id.to_string(),
        format!("req-{}", id),
        developer_id.to_string(),
        workspace_id.to_string(),
        standard_id.to_string(),
        "Standard 1".to_string(),
        CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile("src/main.rs".to_string()),
        duration,
        "admin-1".to_string(),
        None,
    )
}

/// Property 9: Exception Expiration
/// For any time-limited exception, once the expiration time passes, the system should
/// automatically transition it to expired status.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_automatic() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires in the past
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: past },
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Check expiration
    assert!(registry.check_expiration().is_ok());

    // Verify exception is now expired
    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Expired);
}

/// Property 10: Exception Expiration Boundary
/// For any time-limited exception, if the expiration time is exactly now, the system should
/// consider it expired.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_boundary() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires at exactly now
    let now = chrono::Utc::now();
    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: now },
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Check expiration
    assert!(registry.check_expiration().is_ok());

    // Verify exception is expired (at or past expiration time)
    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Expired);
}

/// Property 11: Exception Expiration Future
/// For any time-limited exception with a future expiration time, the system should NOT
/// expire it when check_expiration is called.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_future() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires in the future
    let future = chrono::Utc::now() + chrono::Duration::days(1);
    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: future },
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Check expiration
    assert!(registry.check_expiration().is_ok());

    // Verify exception is still active
    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Active);
}

/// Property 12: Permanent Exception Never Expires
/// For any permanent exception, the system should never expire it, even when check_expiration
/// is called multiple times.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_permanent_exception_never_expires() {
    let registry = InMemoryExceptionRegistry::new();

    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::Permanent,
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Check expiration multiple times
    for _ in 0..5 {
        assert!(registry.check_expiration().is_ok());

        let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
        assert_eq!(retrieved.status, ExceptionStatus::Active);
    }
}

/// Property 13: Exception Expiration Idempotency
/// For any expired exception, calling check_expiration multiple times should not change
/// its status further.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_idempotency() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires in the past
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: past },
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Check expiration multiple times
    for _ in 0..5 {
        assert!(registry.check_expiration().is_ok());

        let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
        assert_eq!(retrieved.status, ExceptionStatus::Expired);
    }
}

/// Property 14: Exception Expiration Timestamp Update
/// For any exception that expires, its updated_at timestamp should be updated to the time
/// of expiration.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_timestamp_update() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires in the past
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: past },
    );

    let _original_updated_at = exception.updated_at;
    assert!(registry.register_exception(&exception).is_ok());

    // Wait a bit to ensure timestamp difference
    std::thread::sleep(std::time::Duration::from_millis(10));

    let before_check = chrono::Utc::now();
    assert!(registry.check_expiration().is_ok());
    let after_check = chrono::Utc::now();

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Expired);

    // updated_at should be updated to after the check
    assert!(retrieved.updated_at >= before_check);
    assert!(retrieved.updated_at <= after_check);
}

/// Property 15: Exception Expiration Multiple Exceptions
/// For any set of exceptions with mixed expiration times, check_expiration should only
/// expire those that have passed their expiration time.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_multiple_exceptions() {
    let registry = InMemoryExceptionRegistry::new();

    // Create exceptions with different expiration times
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    let future = chrono::Utc::now() + chrono::Duration::days(1);

    let exc_past = create_test_exception(
        "exc-past",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: past },
    );

    let exc_future = create_test_exception(
        "exc-future",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: future },
    );

    let exc_permanent = create_test_exception(
        "exc-permanent",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::Permanent,
    );

    assert!(registry.register_exception(&exc_past).is_ok());
    assert!(registry.register_exception(&exc_future).is_ok());
    assert!(registry.register_exception(&exc_permanent).is_ok());

    // Check expiration
    assert!(registry.check_expiration().is_ok());

    // Verify correct statuses
    let past_exc = registry.get_by_id("exc-past").unwrap().unwrap();
    assert_eq!(past_exc.status, ExceptionStatus::Expired);

    let future_exc = registry.get_by_id("exc-future").unwrap().unwrap();
    assert_eq!(future_exc.status, ExceptionStatus::Active);

    let perm_exc = registry.get_by_id("exc-permanent").unwrap().unwrap();
    assert_eq!(perm_exc.status, ExceptionStatus::Active);
}

/// Property 16: Exception Expiration Does Not Affect Revoked
/// For any revoked exception, check_expiration should not change its status.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_does_not_affect_revoked() {
    let registry = InMemoryExceptionRegistry::new();

    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::Permanent,
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Revoke the exception
    assert!(registry
        .revoke_exception("exc-1", "No longer needed".to_string())
        .is_ok());

    // Check expiration
    assert!(registry.check_expiration().is_ok());

    // Verify exception is still revoked
    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    match retrieved.status {
        ExceptionStatus::Revoked(reason) => assert_eq!(reason, "No longer needed"),
        _ => panic!("Expected Revoked status"),
    }
}

/// Property 17: Exception Expiration Precision
/// For any time-limited exception, the system should correctly handle expiration times
/// with millisecond precision.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_precision() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires 100ms in the past
    let past = chrono::Utc::now() - chrono::Duration::milliseconds(100);
    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: past },
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Check expiration
    assert!(registry.check_expiration().is_ok());

    // Verify exception is expired
    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Expired);
}

/// Property 18: Exception Expiration History
/// For any exception that expires, its history should include both the Active and Expired
/// states.
/// **Feature: standards-exception-management, Property 9: Exception Expiration**
/// **Validates: Requirements F4-5-3.4**
#[test]
fn test_exception_expiration_history() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires in the past
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    let exception = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        ExceptionDuration::TimeLimited { expires_at: past },
    );

    assert!(registry.register_exception(&exception).is_ok());

    // Check expiration
    assert!(registry.check_expiration().is_ok());

    // Get history
    let history = registry.get_history("exc-1").unwrap();

    // Should have at least 2 entries: initial Active and Expired
    assert!(history.len() >= 2);

    // First entry should be Active
    assert_eq!(history[0].status, ExceptionStatus::Active);

    // Last entry should be Expired
    assert_eq!(history[history.len() - 1].status, ExceptionStatus::Expired);
}
