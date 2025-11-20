use proptest::prelude::*;
use std::sync::Arc;
use workspace_tools::standards::exception_management::{
    ApprovedExceptionRecord, DefaultExceptionReporter, ExceptionDuration, ExceptionReporter,
    ExceptionRegistry, ExceptionScope, InMemoryExceptionRegistry,
};
use workspace_tools::standards::enforcement_types::CodeLocation;

// Strategy for generating valid exception records
fn arb_exception_record(workspace_id: String) -> impl Strategy<Value = ApprovedExceptionRecord> {
    (
        "[a-z0-9]{10,20}",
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
    /// Property 15: Frequently Excepted Standards
    /// For any exception usage report, frequently excepted standards should be identified and ranked by exception count.
    /// **Validates: Requirements F4-5-5.2**
    #[test]
    fn prop_frequently_excepted_standards_ranked(
        exceptions in prop::collection::vec(arb_exception_record("ws-1".to_string()), 1..20)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            let standards = reporter.get_frequently_excepted_standards("ws-1", 100).await.unwrap();

            // Property: Standards should be sorted by exception count (descending)
            for i in 0..standards.len().saturating_sub(1) {
                prop_assert!(standards[i].exception_count >= standards[i + 1].exception_count);
            }

            // Property: Sum of exception counts should equal total exceptions
            let total_count: usize = standards.iter().map(|s| s.exception_count).sum();
            prop_assert_eq!(total_count, exceptions.len());

            // Property: Each standard should have at least one exception
            for standard in &standards {
                prop_assert!(standard.exception_count > 0);
            }

            // Property: All standards should have valid IDs and names
            for standard in &standards {
                prop_assert!(!standard.standard_id.is_empty());
                prop_assert!(!standard.standard_name.is_empty());
            }

            Ok(())
        })?;
    }

    /// Property 15: Frequently Excepted Standards - Limit Respected
    /// For any limit parameter, the returned standards should not exceed the limit.
    /// **Validates: Requirements F4-5-5.2**
    #[test]
    fn prop_frequently_excepted_standards_respects_limit(
        exceptions in prop::collection::vec(arb_exception_record("ws-1".to_string()), 1..20),
        limit in 1usize..10
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            let standards = reporter.get_frequently_excepted_standards("ws-1", limit).await.unwrap();

            // Property: Result should not exceed limit
            prop_assert!(standards.len() <= limit);

            // Property: If we have fewer standards than limit, return all
            let all_standards = reporter.get_frequently_excepted_standards("ws-1", 1000).await.unwrap();
            if all_standards.len() <= limit {
                prop_assert_eq!(standards.len(), all_standards.len());
            } else {
                prop_assert_eq!(standards.len(), limit);
            }

            Ok(())
        })?;
    }

    /// Property 15: Frequently Excepted Standards - Empty Workspace
    /// For any empty workspace, the frequently excepted standards should be empty.
    /// **Validates: Requirements F4-5-5.2**
    #[test]
    fn prop_frequently_excepted_standards_empty_workspace(_unit in Just(())) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            let standards = reporter.get_frequently_excepted_standards("ws-1", 100).await.unwrap();

            // Property: Empty workspace should return empty list
            prop_assert!(standards.is_empty());

            Ok(())
        })?;
    }

    /// Property 15: Frequently Excepted Standards - Consistency
    /// For any set of exceptions, querying frequently excepted standards twice should produce identical results.
    /// **Validates: Requirements F4-5-5.2**
    #[test]
    fn prop_frequently_excepted_standards_consistent(
        exceptions in prop::collection::vec(arb_exception_record("ws-1".to_string()), 1..10)
    ) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let registry = Arc::new(InMemoryExceptionRegistry::new());
            let reporter = DefaultExceptionReporter::new(registry.clone());

            // Register all exceptions
            for exc in &exceptions {
                prop_assert!(registry.register_exception(exc).is_ok());
            }

            // Query twice
            let standards1 = reporter.get_frequently_excepted_standards("ws-1", 100).await.unwrap();
            let standards2 = reporter.get_frequently_excepted_standards("ws-1", 100).await.unwrap();

            // Property: Results should have same length
            prop_assert_eq!(standards1.len(), standards2.len());

            // Property: Total counts should be the same
            let total1: usize = standards1.iter().map(|s| s.exception_count).sum();
            let total2: usize = standards2.iter().map(|s| s.exception_count).sum();
            prop_assert_eq!(total1, total2);

            // Property: Both should be sorted by exception count (descending)
            for i in 0..standards1.len().saturating_sub(1) {
                prop_assert!(standards1[i].exception_count >= standards1[i + 1].exception_count);
                prop_assert!(standards2[i].exception_count >= standards2[i + 1].exception_count);
            }

            Ok(())
        })?;
    }
}
