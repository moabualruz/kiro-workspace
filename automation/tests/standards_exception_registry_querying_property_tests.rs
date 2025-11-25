use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::registry::DateRange;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionDuration, ExceptionQuery, ExceptionRegistry, ExceptionScope,
    ExceptionStatus, InMemoryExceptionRegistry,
};

fn create_test_exception(
    id: &str,
    developer_id: &str,
    workspace_id: &str,
    standard_id: &str,
    project_id: &str,
) -> ApprovedExceptionRecord {
    ApprovedExceptionRecord::new(
        id.to_string(),
        format!("req-{}", id),
        developer_id.to_string(),
        workspace_id.to_string(),
        standard_id.to_string(),
        "Standard 1".to_string(),
        CodeLocation::new(
            format!("{}/src/main.rs", project_id),
            10,
            5,
            "context".to_string(),
        ),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::Project(project_id.to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    )
}

/// Property 8: Exception Querying
/// For any exception query with filters (developer, standard, project, status), the system
/// should return only exceptions matching all filters.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_by_developer() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2", "proj-1");
    let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-1", "proj-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ExceptionQuery {
        developer_id: Some("dev-1".to_string()),
        standard_id: None,
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|e| e.developer_id == "dev-1"));
}

/// Property 9: Exception Querying by Standard
/// For any exception query filtered by standard_id, the system should return only exceptions
/// with that standard_id.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_by_standard() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2", "proj-1");
    let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-1", "proj-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ExceptionQuery {
        developer_id: None,
        standard_id: Some("std-1".to_string()),
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|e| e.standard_id == "std-1"));
}

/// Property 10: Exception Querying by Project
/// For any exception query filtered by project_id, the system should return only exceptions
/// with that project_id in their file path.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_by_project() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1", "proj-2");
    let exc3 = create_test_exception("exc-3", "dev-1", "ws-1", "std-1", "proj-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ExceptionQuery {
        developer_id: None,
        standard_id: None,
        project_id: Some("proj-1".to_string()),
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 2);
    assert!(results
        .iter()
        .all(|e| e.violation_location.file.contains("proj-1")));
}

/// Property 11: Exception Querying by Status
/// For any exception query filtered by status, the system should return only exceptions
/// with that status.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_by_status() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1", "proj-1");
    let exc3 = create_test_exception("exc-3", "dev-1", "ws-1", "std-1", "proj-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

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
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|e| e.status == ExceptionStatus::Active));
}

/// Property 12: Exception Querying with Multiple Filters
/// For any exception query with multiple filters, the system should return only exceptions
/// matching ALL filters (AND logic).
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_with_multiple_filters() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2", "proj-1");
    let exc3 = create_test_exception("exc-3", "dev-2", "ws-1", "std-1", "proj-1");
    let exc4 = create_test_exception("exc-4", "dev-1", "ws-1", "std-1", "proj-2");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());
    assert!(registry.register_exception(&exc4).is_ok());

    let query = ExceptionQuery {
        developer_id: Some("dev-1".to_string()),
        standard_id: Some("std-1".to_string()),
        project_id: Some("proj-1".to_string()),
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "exc-1");
}

/// Property 13: Exception Querying with Date Range
/// For any exception query filtered by date range, the system should return only exceptions
/// with approval_timestamp within that range.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_by_date_range() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-1", "proj-1");

    assert!(registry.register_exception(&exc1).is_ok());

    // Wait a bit to ensure different timestamps
    std::thread::sleep(std::time::Duration::from_millis(10));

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

/// Property 14: Exception Querying Empty Results
/// For any exception query that matches no exceptions, the system should return an empty
/// result set.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_empty_results() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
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

/// Property 15: Exception Querying No Filters
/// For any exception query with no filters, the system should return all exceptions.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_no_filters() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-2", "ws-1", "std-2", "proj-2");
    let exc3 = create_test_exception("exc-3", "dev-1", "ws-2", "std-1", "proj-1");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ExceptionQuery {
        developer_id: None,
        standard_id: None,
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();
    assert_eq!(results.len(), 3);
}

/// Property 16: Exception Querying Filter Accuracy
/// For any exception query, all returned exceptions should match all specified filters.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_filter_accuracy() {
    let registry = InMemoryExceptionRegistry::new();

    // Create exceptions with various combinations
    for dev in 1..=3 {
        for std in 1..=3 {
            for proj in 1..=2 {
                let id = format!("exc-{}-{}-{}", dev, std, proj);
                let exc = create_test_exception(
                    &id,
                    &format!("dev-{}", dev),
                    "ws-1",
                    &format!("std-{}", std),
                    &format!("proj-{}", proj),
                );
                assert!(registry.register_exception(&exc).is_ok());
            }
        }
    }

    // Query for specific developer and standard
    let query = ExceptionQuery {
        developer_id: Some("dev-2".to_string()),
        standard_id: Some("std-2".to_string()),
        project_id: None,
        status: None,
        date_range: None,
    };

    let results = registry.query_exceptions(query).unwrap();

    // Verify all results match the filters
    for exc in results {
        assert_eq!(exc.developer_id, "dev-2");
        assert_eq!(exc.standard_id, "std-2");
    }
}

/// Property 17: Exception Querying Consistency
/// For any exception query, running the same query multiple times should return the same
/// results in the same order.
/// **Feature: standards-exception-management, Property 8: Exception Querying**
/// **Validates: Requirements F4-5-3.3**
#[test]
fn test_exception_querying_consistency() {
    let registry = InMemoryExceptionRegistry::new();

    let exc1 = create_test_exception("exc-1", "dev-1", "ws-1", "std-1", "proj-1");
    let exc2 = create_test_exception("exc-2", "dev-1", "ws-1", "std-2", "proj-1");
    let exc3 = create_test_exception("exc-3", "dev-1", "ws-1", "std-1", "proj-2");

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ExceptionQuery {
        developer_id: Some("dev-1".to_string()),
        standard_id: None,
        project_id: None,
        status: None,
        date_range: None,
    };

    let results1 = registry.query_exceptions(query.clone()).unwrap();
    let results2 = registry.query_exceptions(query.clone()).unwrap();
    let results3 = registry.query_exceptions(query).unwrap();

    assert_eq!(results1.len(), results2.len());
    assert_eq!(results2.len(), results3.len());

    for (r1, r2) in results1.iter().zip(results2.iter()) {
        assert_eq!(r1.id, r2.id);
    }

    for (r2, r3) in results2.iter().zip(results3.iter()) {
        assert_eq!(r2.id, r3.id);
    }
}
