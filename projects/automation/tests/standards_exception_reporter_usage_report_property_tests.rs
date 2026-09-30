use chrono::Utc;
use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, DefaultExceptionReporter, ExceptionDuration, ExceptionRegistry,
    ExceptionReporter, ExceptionScope, InMemoryExceptionRegistry, ReportQuery,
};

// Strategy for generating valid exception records
fn arb_exception_record(workspace_id: String) -> impl Strategy<Value = ApprovedExceptionRecord> {
    (
        0u64..1000000u64,
        "[a-z0-9]{1,10}",
        "[a-z0-9]{1,10}",
        "[a-z0-9]{1,10}",
        "src/[a-z0-9_]+\\.rs",
    )
        .prop_map(move |(unique_id, dev_id, std_id, std_name, file)| {
            ApprovedExceptionRecord::new(
                format!("exc-{}", unique_id),
                format!("req-{}", unique_id),
                dev_id.to_string(),
                workspace_id.clone(),
                std_id.to_string(),
                std_name.to_string(),
                CodeLocation::new(file.to_string(), 10, 5, "context".to_string()),
                "This is a valid rationale for the exception".to_string(),
                ExceptionScope::SingleFile(format!("src/{}.rs", unique_id)),
                ExceptionDuration::Permanent,
                "admin-1".to_string(),
                None,
            )
        })
}

proptest! {
    /// Property 14: Usage Report Generation
    /// For any exception usage report, it should include exception counts grouped by standard, developer, and project.
    /// **Validates: Requirements F4-5-5.1**
    #[test]
    fn prop_usage_report_includes_all_groupings(
        exceptions in prop::collection::vec(arb_exception_record("ws-1".to_string()), 1..20)
            .prop_filter("exception ids must be unique", |v| {
                let mut ids = std::collections::HashSet::new();
                v.iter().all(|e| ids.insert(e.id.clone()))
            })
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            let query = ReportQuery {
                workspace_id: "ws-1".to_string(),
                start_date: Utc::now() - chrono::Duration::days(1),
                end_date: Utc::now() + chrono::Duration::days(1),
                standard_id: None,
                project_id: None,
                developer_id: None,
            };

            let report = reporter.generate_usage_report(query).await.unwrap();

            // Property: Report should include all exceptions
            prop_assert_eq!(report.total_requests, exceptions.len());

            // Property: Report should have groupings by standard
            prop_assert!(!report.by_standard.is_empty());

            // Property: Report should have groupings by developer
            prop_assert!(!report.by_developer.is_empty());

            // Property: Report should have groupings by project
            prop_assert!(!report.by_project.is_empty());

            // Property: Sum of standard counts should equal total
            let standard_count_sum: usize = report.by_standard.iter().map(|s| s.exception_count).sum();
            prop_assert_eq!(standard_count_sum, exceptions.len());

            // Property: Sum of developer counts should equal total
            let developer_count_sum: usize = report.by_developer.iter().map(|d| d.exception_count).sum();
            prop_assert_eq!(developer_count_sum, exceptions.len());

            // Property: Sum of project counts should equal total
            let project_count_sum: usize = report.by_project.iter().map(|p| p.exception_count).sum();
            prop_assert_eq!(project_count_sum, exceptions.len());

            // Property: All exceptions are approved (since we're querying active exceptions)
            prop_assert_eq!(report.approved_count, exceptions.len());
            prop_assert_eq!(report.rejected_count, 0);
            prop_assert_eq!(report.approval_rate, 1.0);

            Ok(())
        })?;
    }

    /// Property 14: Usage Report Generation - Consistency
    /// For any exception usage report, generating the same report twice should produce identical results.
    /// **Validates: Requirements F4-5-5.1**
    #[test]
    fn prop_usage_report_is_consistent(
        exceptions in prop::collection::vec(arb_exception_record("ws-1".to_string()), 1..10)
            .prop_filter("exception ids must be unique", |v| {
                let mut ids = std::collections::HashSet::new();
                v.iter().all(|e| ids.insert(e.id.clone()))
            })
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            let query = ReportQuery {
                workspace_id: "ws-1".to_string(),
                start_date: Utc::now() - chrono::Duration::days(1),
                end_date: Utc::now() + chrono::Duration::days(1),
                standard_id: None,
                project_id: None,
                developer_id: None,
            };

            // Generate report twice
            let report1 = reporter.generate_usage_report(query.clone()).await.unwrap();
            let report2 = reporter.generate_usage_report(query).await.unwrap();

            // Property: Reports should be identical
            prop_assert_eq!(report1.total_requests, report2.total_requests);
            prop_assert_eq!(report1.approved_count, report2.approved_count);
            prop_assert_eq!(report1.rejected_count, report2.rejected_count);
            prop_assert_eq!(report1.approval_rate, report2.approval_rate);
            prop_assert_eq!(report1.by_standard.len(), report2.by_standard.len());
            prop_assert_eq!(report1.by_developer.len(), report2.by_developer.len());
            prop_assert_eq!(report1.by_project.len(), report2.by_project.len());

            Ok(())
        })?;
    }

    /// Property 14: Usage Report Generation - Empty Report
    /// For any empty workspace, the usage report should have zero counts.
    /// **Validates: Requirements F4-5-5.1**
    #[test]
    fn prop_usage_report_empty_workspace(_unit in Just(())) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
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

            // Property: Empty workspace should have zero counts
            prop_assert_eq!(report.total_requests, 0);
            prop_assert_eq!(report.approved_count, 0);
            prop_assert_eq!(report.rejected_count, 0);
            prop_assert_eq!(report.approval_rate, 0.0);
            prop_assert!(report.by_standard.is_empty());
            prop_assert!(report.by_developer.is_empty());
            prop_assert!(report.by_project.is_empty());

            Ok(())
        })?;
    }
}
