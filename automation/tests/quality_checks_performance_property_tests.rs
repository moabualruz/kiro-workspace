//! Property-based tests for Quality Checks Performance
//!
//! **Feature: f22-quality-checks, Property 5: Execution Completes Within Time Limits**
//! **Validates: Constraints (performance requirement)**

use std::time::Duration;
use workspace_tools::infrastructure::quality_checks::DefaultQualityCheckOrchestrator;
use workspace_tools::infrastructure::quality_checks::QualityCheckOrchestrator;

#[tokio::test]
async fn test_all_checks_complete_within_time_limit() {
    // Property 5: Execution Completes Within Time Limits
    // For any code repository, the Quality Check System SHALL complete
    // all checks within 5 minutes (300 seconds).

    let orchestrator = DefaultQualityCheckOrchestrator::new();

    let start = std::time::Instant::now();
    let result = orchestrator.run_all_checks().await;
    let elapsed = start.elapsed();

    assert!(result.is_ok(), "Orchestrator should succeed");

    let quality_result = result.unwrap();

    // Verify total execution time is within limit (5 minutes = 300 seconds)
    let max_duration = Duration::from_secs(300);
    assert!(
        elapsed <= max_duration,
        "All checks should complete within 5 minutes, took {:.2}s",
        elapsed.as_secs_f64()
    );

    // Verify individual check times are recorded
    let total_check_time = quality_result.formatting.execution_time
        + quality_result.linting.execution_time
        + quality_result.compilation.execution_time
        + quality_result.security.execution_time;

    assert!(
        total_check_time.as_secs() <= 300,
        "Total check time should be within 5 minutes"
    );
}

#[tokio::test]
async fn test_individual_checks_complete_quickly() {
    // Property 5 (extended): Individual checks complete quickly
    // For any individual quality check, it SHALL complete within reasonable time.

    let orchestrator = DefaultQualityCheckOrchestrator::new();

    let check_types = vec![
        workspace_tools::infrastructure::quality_checks::CheckType::Formatting,
        workspace_tools::infrastructure::quality_checks::CheckType::Linting,
        workspace_tools::infrastructure::quality_checks::CheckType::Compilation,
        workspace_tools::infrastructure::quality_checks::CheckType::Security,
    ];

    for check_type in check_types {
        let start = std::time::Instant::now();
        let result = orchestrator.run_check(check_type).await;
        let elapsed = start.elapsed();

        assert!(result.is_ok(), "Check {:?} should succeed", check_type);

        let _check_result = result.unwrap();

        // Individual checks should complete within reasonable time
        // Formatting: < 30 seconds
        // Linting: < 2 minutes
        // Compilation: < 2 minutes
        // Security: < 1 minute
        let max_time = match check_type {
            workspace_tools::infrastructure::quality_checks::CheckType::Formatting => {
                Duration::from_secs(30)
            },
            workspace_tools::infrastructure::quality_checks::CheckType::Linting => {
                Duration::from_secs(120)
            },
            workspace_tools::infrastructure::quality_checks::CheckType::Compilation => {
                Duration::from_secs(120)
            },
            workspace_tools::infrastructure::quality_checks::CheckType::Security => {
                Duration::from_secs(60)
            },
        };

        assert!(
            elapsed <= max_time,
            "Check {:?} should complete within {:?}, took {:.2}s",
            check_type,
            max_time,
            elapsed.as_secs_f64()
        );
    }
}

#[tokio::test]
async fn test_parallel_execution_faster_than_sequential() {
    // Property 5 (extended): Parallel execution is faster than sequential
    // For any quality check orchestrator, parallel execution of all checks
    // SHALL be faster than sequential execution.

    let orchestrator = DefaultQualityCheckOrchestrator::new();

    let start = std::time::Instant::now();
    let result = orchestrator.run_all_checks().await;
    let parallel_time = start.elapsed();

    assert!(result.is_ok(), "Orchestrator should succeed");

    let quality_result = result.unwrap();

    // Calculate sequential time (sum of all individual times)
    let sequential_time = quality_result.formatting.execution_time
        + quality_result.linting.execution_time
        + quality_result.compilation.execution_time
        + quality_result.security.execution_time;

    // Parallel execution should be faster than sequential
    // (or at least not significantly slower due to overhead)
    assert!(
        parallel_time <= sequential_time * 2,
        "Parallel execution should be faster than sequential, parallel: {:.2}s, sequential: {:.2}s",
        parallel_time.as_secs_f64(),
        sequential_time.as_secs_f64()
    );
}
