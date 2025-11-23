use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionDuration, ExceptionQuery, ExceptionRegistry,
    ExceptionScope, ExceptionStatus, InMemoryExceptionRegistry,
};
use workspace_tools::standards::exception_management::registry::DateRange;

fn create_test_exception(
    id: &str,
    developer_id: &str,
    workspace_id: &str,
    standard_id: &str,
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
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    )
}

#[test]
fn test_exception_registration() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap();
    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap().id, "exc-1");
}

#[test]
fn test_exception_registration_duplicate() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry.register_exception(&exception).is_err());
}

#[test]
fn test_get_active_exceptions() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-2", "std-1");
    let exc3 = create_test_exception("exc-3", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let active_ws1 = registry.get_active_exceptions("ws-1").unwrap();
    assert_eq!(active_ws1.len(), 2);

    let active_ws2 = registry.get_active_exceptions("ws-2").unwrap();
    assert_eq!(active_ws2.len(), 1);
}

#[test]
fn test_find_matching_exceptions() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());

    let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
    let matching = registry
        .find_matching_exceptions("ws-1", "std-1", &location)
        .unwrap();

    assert_eq!(matching.len(), 1);
    assert_eq!(matching[0].id, "exc-1");
}

#[test]
fn test_find_matching_exceptions_no_match() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    assert!(registry.register_exception(&exc1).is_ok());

    let location = CodeLocation::new("src/other.rs".to_string(), 10, 5, "context".to_string());
    let matching = registry
        .find_matching_exceptions("ws-1", "std-1", &location)
        .unwrap();

    assert_eq!(matching.len(), 0);
}

#[test]
fn test_query_exceptions_by_developer() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-2", "ws-1", "std-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());

    let query = ExceptionQuery {
        developer_id: Some("dev-1".to_string()),
        standard_id: None,
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].developer_id, "dev-1");
}

#[test]
fn test_query_exceptions_by_standard() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());

    let query = ExceptionQuery {
        developer_id: None,
        standard_id: Some("std-1".to_string()),
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].standard_id, "std-1");
}

#[test]
fn test_query_exceptions_by_status() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());

    // Expire one exception
    assert!(registry.expire_exception("exc-2").is_ok());

    let query = ExceptionQuery {
        developer_id: None,
        standard_id: None,
        project_id: None,
        status: Some(ExceptionStatus::Active),
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].status, ExceptionStatus::Active);
}

#[test]
fn test_expire_exception() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry.expire_exception("exc-1").is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Expired);
}

#[test]
fn test_expire_exception_not_found() {
    let registry = InMemoryExceptionRegistry::new();
    assert!(registry.expire_exception("nonexistent").is_err());
}

#[test]
fn test_expire_already_expired_exception() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry.expire_exception("exc-1").is_ok());

    // Try to expire again
    assert!(registry.expire_exception("exc-1").is_err());
}

#[test]
fn test_revoke_exception() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry
        .revoke_exception("exc-1", "No longer needed".to_string())
        .is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    match retrieved.status {
        ExceptionStatus::Revoked(reason) => assert_eq!(reason, "No longer needed"),
        _ => panic!("Expected Revoked status"),
    }
}

#[test]
fn test_revoke_exception_not_found() {
    let registry = InMemoryExceptionRegistry::new();
    assert!(registry
        .revoke_exception("nonexistent", "reason".to_string())
        .is_err());
}

#[test]
fn test_revoke_already_revoked_exception() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry
        .revoke_exception("exc-1", "reason1".to_string())
        .is_ok());

    // Try to revoke again
    assert!(registry
        .revoke_exception("exc-1", "reason2".to_string())
        .is_err());
}

#[test]
fn test_check_expiration() {
    let registry = InMemoryExceptionRegistry::new();

    // Create an exception that expires in the past
    let past = chrono::Utc::now() - chrono::Duration::days(1);
    let mut exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    exception.duration = ExceptionDuration::TimeLimited { expires_at: past };

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry.check_expiration().is_ok());

    let retrieved = registry.get_by_id("exc-1").unwrap().unwrap();
    assert_eq!(retrieved.status, ExceptionStatus::Expired);
}

#[test]
fn test_get_by_developer() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1");
    let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let dev1_exceptions = registry.get_by_developer("dev-1").unwrap();
    assert_eq!(dev1_exceptions.len(), 2);

    let dev2_exceptions = registry.get_by_developer("dev-2").unwrap();
    assert_eq!(dev2_exceptions.len(), 1);
}

#[test]
fn test_get_by_standard() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2");
    let exc3 = create_test_exception("exc-3", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let std1_exceptions = registry.get_by_standard("std-1").unwrap();
    assert_eq!(std1_exceptions.len(), 2);

    let std2_exceptions = registry.get_by_standard("std-2").unwrap();
    assert_eq!(std2_exceptions.len(), 1);
}

#[test]
fn test_get_history() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry.expire_exception("exc-1").is_ok());

    let history = registry.get_history("exc-1").unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].status, ExceptionStatus::Active);
    assert_eq!(history[1].status, ExceptionStatus::Expired);
}

#[test]
fn test_get_history_nonexistent() {
    let registry = InMemoryExceptionRegistry::new();
    let history = registry.get_history("nonexistent").unwrap();
    assert_eq!(history.len(), 0);
}

#[test]
fn test_date_range_validation() {
    let start = chrono::Utc::now();
    let end = start + chrono::Duration::days(1);

    assert!(DateRange::new(start, end).is_ok());
    assert!(DateRange::new(end, start).is_err());
}

#[test]
fn test_date_range_contains() {
    let start = chrono::Utc::now();
    let end = start + chrono::Duration::days(1);
    let range = DateRange::new(start, end).unwrap();

    let middle = start + chrono::Duration::hours(12);
    assert!(range.contains(middle));

    let before = start - chrono::Duration::hours(1);
    assert!(!range.contains(before));

    let after = end + chrono::Duration::hours(1);
    assert!(!range.contains(after));
}

#[test]
fn test_query_exceptions_with_date_range() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    assert!(registry.register_exception(&exc1).is_ok());

    std::thread::sleep(std::time::Duration::from_millis(10));

    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1");
    assert!(registry.register_exception(&exc2).is_ok());

    let now = chrono::Utc::now();
    let start = now - chrono::Duration::seconds(10);
    let end = now + chrono::Duration::seconds(10);

    let query = ExceptionQuery {
        developer_id: None,
        standard_id: None,
        project_id: None,
        status: None,
        date_range: Some(DateRange::new(start, end).unwrap()),
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 2);
}

#[test]
fn test_query_exceptions_empty_result() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    assert!(registry.register_exception(&exc1).is_ok());

    let query = ExceptionQuery {
        developer_id: Some("dev-2".to_string()),
        standard_id: None,
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 0);
}

#[test]
fn test_query_exceptions_multiple_filters() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2");
    let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ExceptionQuery {
        developer_id: Some("dev-1".to_string()),
        standard_id: Some("std-1".to_string()),
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "exc-1");
}

#[test]
fn test_exception_history_with_revoke() {
    let registry = InMemoryExceptionRegistry::new();
    let exception = create_test_exception("exc-1", "dev-1", "ws-1", "std-1");

    assert!(registry.register_exception(&exception).is_ok());
    assert!(registry
        .revoke_exception("exc-1", "reason".to_string())
        .is_ok());

    let history = registry.get_history("exc-1").unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].status, ExceptionStatus::Active);
    match &history[1].status {
        ExceptionStatus::Revoked(reason) => assert_eq!(reason, "reason"),
        _ => panic!("Expected Revoked status"),
    }
}
