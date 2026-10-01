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
    /// Property 16: Report Filtering
    /// For any exception usage report with filters (date range, standard, project), the system should return only data matching all filters.
    /// **Validates: Requirements F4-5-5.3**
    #[test]
    fn prop_report_filtering_by_standard(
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

            // Get a standard ID to filter by (if any exceptions exist)
            if !exceptions.is_empty() {
                let filter_standard = &exceptions[0].standard_id;

                let query = ReportQuery {
                    workspace_id: "ws-1".to_string(),
                    start_date: Utc::now() - chrono::Duration::days(1),
                    end_date: Utc::now() + chrono::Duration::days(1),
                    standard_id: Some(filter_standard.clone()),
                    project_id: None,
                    developer_id: None,
                };

                let report = reporter.generate_usage_report(query).await.unwrap();

                // Property: All returned standards should match the filter
                for standard in &report.by_standard {
                    prop_assert_eq!(&standard.standard_id, filter_standard);
                }

                // Property: Total count should match filtered count
                let expected_count = exceptions.iter()
                    .filter(|e| e.standard_id == *filter_standard)
                    .count();
                prop_assert_eq!(report.total_requests, expected_count);
            }

            Ok(())
        })?;
    }

    /// Property 16: Report Filtering - Date Range
    /// For any exception usage report with date range filter, only exceptions within the range should be included.
    /// **Validates: Requirements F4-5-5.3**
    #[test]
    fn prop_report_filtering_by_date_range(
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

            // Query with a narrow date range (should get all since they're all recent)
            let now = Utc::now();
            let query = ReportQuery {
                workspace_id: "ws-1".to_string(),
                start_date: now - chrono::Duration::hours(1),
                end_date: now + chrono::Duration::hours(1),
                standard_id: None,
                project_id: None,
                developer_id: None,
            };

            let report = reporter.generate_usage_report(query).await.unwrap();

            // Property: All exceptions should be within the date range
            prop_assert_eq!(report.total_requests, exceptions.len());

            // Query with a date range in the past (should get none)
            let query_past = ReportQuery {
                workspace_id: "ws-1".to_string(),
                start_date: now - chrono::Duration::days(10),
                end_date: now - chrono::Duration::days(5),
                standard_id: None,
                project_id: None,
                developer_id: None,
            };

            let report_past = reporter.generate_usage_report(query_past).await.unwrap();

            // Property: Past date range should return no results
            prop_assert_eq!(report_past.total_requests, 0);

            Ok(())
        })?;
    }

    /// Property 16: Report Filtering - Multiple Filters
    /// For any exception usage report with multiple filters, all filters should be applied.
    /// **Validates: Requirements F4-5-5.3**
    #[test]
    fn prop_report_filtering_multiple_filters(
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

            if !exceptions.is_empty() {
                let filter_standard = &exceptions[0].standard_id;
                let filter_developer = &exceptions[0].developer_id;

                let query = ReportQuery {
                    workspace_id: "ws-1".to_string(),
                    start_date: Utc::now() - chrono::Duration::days(1),
                    end_date: Utc::now() + chrono::Duration::days(1),
                    standard_id: Some(filter_standard.clone()),
                    project_id: None,
                    developer_id: Some(filter_developer.clone()),
                };

                let report = reporter.generate_usage_report(query).await.unwrap();

                // Property: All returned exceptions should match both filters
                for standard in &report.by_standard {
                    prop_assert_eq!(&standard.standard_id, filter_standard);
                }

                for developer in &report.by_developer {
                    prop_assert_eq!(&developer.developer_id, filter_developer);
                }

                // Property: Count should match both filters
                let expected_count = exceptions.iter()
                    .filter(|e| e.standard_id == *filter_standard && e.developer_id == *filter_developer)
                    .count();
                prop_assert_eq!(report.total_requests, expected_count);
            }

            Ok(())
        })?;
    }

    /// Property 16: Report Filtering - No Matches
    /// For any exception usage report with filters that match no exceptions, the report should be empty.
    /// **Validates: Requirements F4-5-5.3**
    #[test]
    fn prop_report_filtering_no_matches(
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

            // Query with a non-existent standard
            let query = ReportQuery {
                workspace_id: "ws-1".to_string(),
                start_date: Utc::now() - chrono::Duration::days(1),
                end_date: Utc::now() + chrono::Duration::days(1),
                standard_id: Some("non-existent-standard".to_string()),
                project_id: None,
                developer_id: None,
            };

            let report = reporter.generate_usage_report(query).await.unwrap();

            // Property: No matches should result in empty report
            prop_assert_eq!(report.total_requests, 0);
            prop_assert!(report.by_standard.is_empty());
            prop_assert!(report.by_developer.is_empty());
            prop_assert!(report.by_project.is_empty());

            Ok(())
        })?;
    }
}
