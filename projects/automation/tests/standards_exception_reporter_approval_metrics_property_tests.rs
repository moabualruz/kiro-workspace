use chrono::Utc;
use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, DefaultExceptionReporter, ExceptionDuration, ExceptionRegistry,
    ExceptionReporter, ExceptionScope, InMemoryExceptionRegistry,
};

// The registry rejects duplicate IDs, so generate the identity set first and
// build one valid record per ID. Other record fields are still valid fixtures.
fn arb_exception_records(
    workspace_id: String,
    size: std::ops::Range<usize>,
) -> impl Strategy<Value = Vec<ApprovedExceptionRecord>> {
    prop::collection::btree_set(0u64..1000000u64, size).prop_map(move |unique_ids| {
        unique_ids
            .into_iter()
            .map(|unique_id| {
                ApprovedExceptionRecord::new(
                    format!("exc-{}", unique_id),
                    format!("req-{}", unique_id),
                    "developer-1".to_string(),
                    workspace_id.clone(),
                    "standard-1".to_string(),
                    "standard".to_string(),
                    CodeLocation::new(
                        format!("src/{}.rs", unique_id),
                        10,
                        5,
                        "context".to_string(),
                    ),
                    "This is a valid rationale for the exception".to_string(),
                    ExceptionScope::SingleFile(format!("src/{}.rs", unique_id)),
                    ExceptionDuration::Permanent,
                    "admin-1".to_string(),
                    None,
                )
            })
            .collect()
    })
}

proptest! {
    /// Property 17: Approval Metrics
    /// For any exception usage report, it should include approval rate (approved / (approved + rejected)) and average approval duration.
    /// **Validates: Requirements F4-5-5.4**
    #[test]
    fn prop_approval_metrics_calculation(
        exceptions in arb_exception_records("ws-1".to_string(), 1..20)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            let metrics = reporter
                .get_approval_metrics(
                    "ws-1",
                    Utc::now() - chrono::Duration::days(1),
                    Utc::now() + chrono::Duration::days(1),
                )
                .await
                .unwrap();

            // Property: Total requests should equal approved + rejected + pending
            prop_assert_eq!(
                metrics.total_requests,
                metrics.approved + metrics.rejected + metrics.pending
            );

            // Property: Approval rate should be between 0 and 1
            prop_assert!(metrics.approval_rate >= 0.0);
            prop_assert!(metrics.approval_rate <= 1.0);

            // Property: If total is 0, approval rate should be 0
            if metrics.total_requests == 0 {
                prop_assert_eq!(metrics.approval_rate, 0.0);
            }

            // Property: If all are approved, approval rate should be 1.0
            if metrics.rejected == 0 && metrics.pending == 0 && metrics.total_requests > 0 {
                prop_assert_eq!(metrics.approval_rate, 1.0);
            }

            // Property: Average approval time should be non-negative
            prop_assert!(metrics.average_approval_time_hours >= 0.0);

            // Property: Total requests should match exceptions count
            prop_assert_eq!(metrics.total_requests, exceptions.len());

            Ok(())
        })?;
    }

    /// Property 17: Approval Metrics - Approval Rate Calculation
    /// For any set of exceptions, the approval rate should be correctly calculated.
    /// **Validates: Requirements F4-5-5.4**
    #[test]
    fn prop_approval_metrics_rate_calculation(
        exceptions in arb_exception_records("ws-1".to_string(), 1..10)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            let metrics = reporter
                .get_approval_metrics(
                    "ws-1",
                    Utc::now() - chrono::Duration::days(1),
                    Utc::now() + chrono::Duration::days(1),
                )
                .await
                .unwrap();

            // Property: Approval rate calculation
            if metrics.approved + metrics.rejected > 0 {
                let expected_rate = (metrics.approved as f64) / ((metrics.approved + metrics.rejected) as f64);
                prop_assert!((metrics.approval_rate - expected_rate).abs() < 0.0001);
            }

            Ok(())
        })?;
    }

    /// Property 17: Approval Metrics - Empty Workspace
    /// For any empty workspace, approval metrics should show zero counts.
    /// **Validates: Requirements F4-5-5.4**
    #[test]
    fn prop_approval_metrics_empty_workspace(_unit in Just(())) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            let metrics = reporter
                .get_approval_metrics(
                    "ws-1",
                    Utc::now() - chrono::Duration::days(1),
                    Utc::now() + chrono::Duration::days(1),
                )
                .await
                .unwrap();

            // Property: Empty workspace should have zero metrics
            prop_assert_eq!(metrics.total_requests, 0);
            prop_assert_eq!(metrics.approved, 0);
            prop_assert_eq!(metrics.rejected, 0);
            prop_assert_eq!(metrics.pending, 0);
            prop_assert_eq!(metrics.approval_rate, 0.0);
            prop_assert_eq!(metrics.average_approval_time_hours, 0.0);

            Ok(())
        })?;
    }

    /// Property 17: Approval Metrics - Date Range Filtering
    /// For any approval metrics query with date range, only exceptions within the range should be included.
    /// **Validates: Requirements F4-5-5.4**
    #[test]
    fn prop_approval_metrics_date_range_filtering(
        exceptions in arb_exception_records("ws-1".to_string(), 1..10)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            // Query with current date range
            let now = Utc::now();
            let metrics_current = reporter
                .get_approval_metrics(
                    "ws-1",
                    now - chrono::Duration::hours(1),
                    now + chrono::Duration::hours(1),
                )
                .await
                .unwrap();

            // Property: Current range should include all recent exceptions
            prop_assert_eq!(metrics_current.total_requests, exceptions.len());

            // Query with past date range
            let metrics_past = reporter
                .get_approval_metrics(
                    "ws-1",
                    now - chrono::Duration::days(10),
                    now - chrono::Duration::days(5),
                )
                .await
                .unwrap();

            // Property: Past range should have no results
            prop_assert_eq!(metrics_past.total_requests, 0);

            Ok(())
        })?;
    }

    /// Property 17: Approval Metrics - Consistency
    /// For any set of exceptions, querying approval metrics twice should produce identical results.
    /// **Validates: Requirements F4-5-5.4**
    #[test]
    fn prop_approval_metrics_consistent(
        exceptions in arb_exception_records("ws-1".to_string(), 1..10)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            let start = Utc::now() - chrono::Duration::days(1);
            let end = Utc::now() + chrono::Duration::days(1);

            // Query twice
            let metrics1 = reporter.get_approval_metrics("ws-1", start, end).await.unwrap();
            let metrics2 = reporter.get_approval_metrics("ws-1", start, end).await.unwrap();

            // Property: Results should be identical
            prop_assert_eq!(metrics1.total_requests, metrics2.total_requests);
            prop_assert_eq!(metrics1.approved, metrics2.approved);
            prop_assert_eq!(metrics1.rejected, metrics2.rejected);
            prop_assert_eq!(metrics1.pending, metrics2.pending);
            prop_assert_eq!(metrics1.approval_rate, metrics2.approval_rate);

            Ok(())
        })?;
    }
}
