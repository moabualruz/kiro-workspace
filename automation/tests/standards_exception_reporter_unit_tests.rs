use chrono::Utc;
use std::sync::Arc;
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, DefaultExceptionReporter, ExceptionDuration, ExceptionRegistry,
    ExceptionReporter, ExceptionScope, InMemoryExceptionRegistry, ReportQuery,
};

fn create_test_exception(
    id: &str,
    developer_id: &str,
    workspace_id: &str,
    standard_id: &str,
    standard_name: &str,
    file_path: &str,
) -> ApprovedExceptionRecord {
    ApprovedExceptionRecord::new(
        id.to_string(),
        format!("req-{}", id),
        developer_id.to_string(),
        workspace_id.to_string(),
        standard_id.to_string(),
        standard_name.to_string(),
        CodeLocation::new(file_path.to_string(), 10, 5, "context".to_string()),
        "This is a valid rationale for the exception".to_string(),
        ExceptionScope::SingleFile(file_path.to_string()),
        ExceptionDuration::Permanent,
        "admin-1".to_string(),
        None,
    )
}

#[tokio::test]
async fn test_generate_usage_report_basic() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    let exc2 = create_test_exception(
        "exc-2",
        "dev-2",
        "ws-1",
        "std-2",
        "Standard 2",
        "project-1/src/lib.rs",
    );
    let exc3 = create_test_exception(
        "exc-3",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-2/src/main.rs",
    );

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ReportQuery {
        workspace_id: "ws-1".to_string(),
        start_date: Utc::now() - chrono::Duration::days(1),
        end_date: Utc::now() + chrono::Duration::days(1),
        standard_id: None,
        project_id: None,
        developer_id: None,
    };

    let report = reporter.generate_usage_report(query).await.unwrap();
    assert_eq!(report.total_requests, 3);
    assert_eq!(report.approved_count, 3);
    assert_eq!(report.approval_rate, 1.0);
    assert_eq!(report.by_standard.len(), 2);
    assert_eq!(report.by_developer.len(), 2);
}

#[tokio::test]
async fn test_generate_usage_report_with_standard_filter() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    let exc2 = create_test_exception(
        "exc-2",
        "dev-2",
        "ws-1",
        "std-2",
        "Standard 2",
        "project-1/src/lib.rs",
    );

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());

    let query = ReportQuery {
        workspace_id: "ws-1".to_string(),
        start_date: Utc::now() - chrono::Duration::days(1),
        end_date: Utc::now() + chrono::Duration::days(1),
        standard_id: Some("std-1".to_string()),
        project_id: None,
        developer_id: None,
    };

    let report = reporter.generate_usage_report(query).await.unwrap();
    assert_eq!(report.total_requests, 1);
    assert_eq!(report.by_standard.len(), 1);
    assert_eq!(report.by_standard[0].standard_id, "std-1");
}

#[tokio::test]
async fn test_generate_usage_report_with_developer_filter() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    let exc2 = create_test_exception(
        "exc-2",
        "dev-2",
        "ws-1",
        "std-2",
        "Standard 2",
        "project-1/src/lib.rs",
    );
    let exc3 = create_test_exception(
        "exc-3",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-2/src/main.rs",
    );

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let query = ReportQuery {
        workspace_id: "ws-1".to_string(),
        start_date: Utc::now() - chrono::Duration::days(1),
        end_date: Utc::now() + chrono::Duration::days(1),
        standard_id: None,
        project_id: None,
        developer_id: Some("dev-1".to_string()),
    };

    let report = reporter.generate_usage_report(query).await.unwrap();
    assert_eq!(report.total_requests, 2);
    assert_eq!(report.by_developer.len(), 1);
    assert_eq!(report.by_developer[0].developer_id, "dev-1");
}

#[tokio::test]
async fn test_frequently_excepted_standards() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    let exc2 = create_test_exception(
        "exc-2",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/lib.rs",
    );
    let exc3 = create_test_exception(
        "exc-3",
        "dev-2",
        "ws-1",
        "std-2",
        "Standard 2",
        "project-1/src/other.rs",
    );

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let standards = reporter
        .get_frequently_excepted_standards("ws-1", 10)
        .await
        .unwrap();
    assert_eq!(standards.len(), 2);
    assert_eq!(standards[0].standard_id, "std-1");
    assert_eq!(standards[0].exception_count, 2);
    assert_eq!(standards[1].standard_id, "std-2");
    assert_eq!(standards[1].exception_count, 1);
}

#[tokio::test]
async fn test_frequently_excepted_standards_with_limit() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    let exc2 = create_test_exception(
        "exc-2",
        "dev-1",
        "ws-1",
        "std-2",
        "Standard 2",
        "project-1/src/lib.rs",
    );
    let exc3 = create_test_exception(
        "exc-3",
        "dev-2",
        "ws-1",
        "std-3",
        "Standard 3",
        "project-1/src/other.rs",
    );

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let standards = reporter
        .get_frequently_excepted_standards("ws-1", 2)
        .await
        .unwrap();
    assert_eq!(standards.len(), 2);
}

#[tokio::test]
async fn test_approval_metrics() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    let exc2 = create_test_exception(
        "exc-2",
        "dev-2",
        "ws-1",
        "std-2",
        "Standard 2",
        "project-1/src/lib.rs",
    );

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());

    let metrics = reporter
        .get_approval_metrics(
            "ws-1",
            Utc::now() - chrono::Duration::days(1),
            Utc::now() + chrono::Duration::days(1),
        )
        .await
        .unwrap();

    assert_eq!(metrics.total_requests, 2);
    assert_eq!(metrics.approved, 2);
    assert_eq!(metrics.rejected, 0);
    assert_eq!(metrics.approval_rate, 1.0);
}

#[tokio::test]
async fn test_developer_exception_stats() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    let exc2 = create_test_exception(
        "exc-2",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/lib.rs",
    );
    let exc3 = create_test_exception(
        "exc-3",
        "dev-2",
        "ws-1",
        "std-2",
        "Standard 2",
        "project-1/src/other.rs",
    );

    assert!(registry.register_exception(&exc1).is_ok());
    assert!(registry.register_exception(&exc2).is_ok());
    assert!(registry.register_exception(&exc3).is_ok());

    let stats = reporter
        .get_developer_exception_stats("ws-1")
        .await
        .unwrap();
    assert_eq!(stats.len(), 2);

    let dev1_stats = stats.iter().find(|s| s.developer_id == "dev-1").unwrap();
    assert_eq!(dev1_stats.exception_count, 2);
    assert_eq!(dev1_stats.most_common_standard, Some("std-1".to_string()));

    let dev2_stats = stats.iter().find(|s| s.developer_id == "dev-2").unwrap();
    assert_eq!(dev2_stats.exception_count, 1);
    assert_eq!(dev2_stats.most_common_standard, Some("std-2".to_string()));
}

#[tokio::test]
async fn test_report_filtering_empty_result() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let exc1 = create_test_exception(
        "exc-1",
        "dev-1",
        "ws-1",
        "std-1",
        "Standard 1",
        "project-1/src/main.rs",
    );
    assert!(registry.register_exception(&exc1).is_ok());

    let query = ReportQuery {
        workspace_id: "ws-1".to_string(),
        start_date: Utc::now() - chrono::Duration::days(1),
        end_date: Utc::now() + chrono::Duration::days(1),
        standard_id: Some("non-existent".to_string()),
        project_id: None,
        developer_id: None,
    };

    let report = reporter.generate_usage_report(query).await.unwrap();
    assert_eq!(report.total_requests, 0);
    assert!(report.by_standard.is_empty());
}

#[tokio::test]
async fn test_empty_workspace() {
    let registry = Arc::new(InMemoryExceptionRegistry::new());
    let reporter = DefaultExceptionReporter::new(registry.clone());

    let query = ReportQuery {
        workspace_id: "ws-1".to_string(),
        start_date: Utc::now() - chrono::Duration::days(1),
        end_date: Utc::now() + chrono::Duration::days(1),
        standard_id: None,
        project_id: None,
        developer_id: None,
    };

    let report = reporter.generate_usage_report(query).await.unwrap();
    assert_eq!(report.total_requests, 0);
    assert!(report.by_standard.is_empty());
    assert!(report.by_developer.is_empty());
    assert!(report.by_project.is_empty());
}

#[test]
fn test_extract_project_id() {
    assert_eq!(
        DefaultExceptionReporter::extract_project_id("project-1/src/main.rs"),
        "project-1"
    );
    assert_eq!(
        DefaultExceptionReporter::extract_project_id("project-2/src/lib.rs"),
        "project-2"
    );
    assert_eq!(
        DefaultExceptionReporter::extract_project_id("src/main.rs"),
        "src"
    );
}
