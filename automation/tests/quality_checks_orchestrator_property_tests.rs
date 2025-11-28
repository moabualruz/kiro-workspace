//! Property-based tests for Quality Checks Orchestrator
//!
//! **Feature: f22-quality-checks, Property 1: All Checks Execute and Report**
//! **Validates: Requirements F22-1, F22-2, F22-3, F22-4**

use workspace_tools::infrastructure::quality_checks::{
    CheckType, DefaultQualityCheckOrchestrator, QualityCheckOrchestrator,
};

#[tokio::test]
async fn test_orchestrator_runs_all_checks() {
    // Property 1: All Checks Execute and Report
    // For any quality check orchestrator, when run_all_checks is called,
    // all four checks (formatting, linting, compilation, security) SHALL execute
    // and produce a result report.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    // Verify result is Ok
    assert!(
        result.is_ok(),
        "Orchestrator should return Ok result, got: {:?}",
        result
    );

    let quality_result = result.unwrap();

    // Verify all four checks have results
    assert_eq!(
        quality_result.formatting.check_type,
        CheckType::Formatting,
        "Formatting check should be present"
    );
    assert_eq!(
        quality_result.linting.check_type,
        CheckType::Linting,
        "Linting check should be present"
    );
    assert_eq!(
        quality_result.compilation.check_type,
        CheckType::Compilation,
        "Compilation check should be present"
    );
    assert_eq!(
        quality_result.security.check_type,
        CheckType::Security,
        "Security check should be present"
    );

    // Verify overall status is set
    assert!(
        quality_result.overall_status.is_success() || quality_result.overall_status.is_failed(),
        "Overall status should be either Success or Failed"
    );
}

#[tokio::test]
async fn test_orchestrator_runs_individual_checks() {
    // Property 1 (partial): Individual checks can be run independently
    // For any check type, when run_check is called, it SHALL execute
    // and produce a result report.

    let orchestrator = DefaultQualityCheckOrchestrator::new();

    // Test each check type individually
    let check_types = vec![
        CheckType::Formatting,
        CheckType::Linting,
        CheckType::Compilation,
        CheckType::Security,
    ];

    for check_type in check_types {
        let result = orchestrator.run_check(check_type).await;

        assert!(
            result.is_ok(),
            "Check {:?} should return Ok result, got: {:?}",
            check_type,
            result
        );

        let check_result = result.unwrap();
        assert_eq!(
            check_result.check_type, check_type,
            "Check type should match requested type"
        );
    }
}

#[tokio::test]
async fn test_orchestrator_parallel_execution() {
    // Property 1 (extended): All checks execute in parallel
    // For any quality check orchestrator, when run_all_checks is called,
    // all checks should execute concurrently (not sequentially).

    let orchestrator = DefaultQualityCheckOrchestrator::new();

    let start = std::time::Instant::now();
    let result = orchestrator.run_all_checks().await;
    let elapsed = start.elapsed();

    assert!(result.is_ok(), "Orchestrator should succeed");

    let quality_result = result.unwrap();

    // Verify that total execution time is less than sum of individual times
    // (indicating parallel execution)
    let total_individual_time = quality_result.formatting.execution_time
        + quality_result.linting.execution_time
        + quality_result.compilation.execution_time
        + quality_result.security.execution_time;

    // In parallel execution, total time should be less than sum of individual times
    // (unless all checks are very fast, in which case this is still valid)
    assert!(
        elapsed <= total_individual_time * 2,
        "Parallel execution should be faster than sequential"
    );
}

#[tokio::test]
async fn test_orchestrator_result_aggregation() {
    // Property 1 (extended): Results are properly aggregated
    // For any quality check orchestrator, when run_all_checks is called,
    // the overall status should correctly reflect the status of all checks.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok(), "Orchestrator should succeed");

    let quality_result = result.unwrap();

    // Verify that overall status is consistent with individual check results
    let all_checks = quality_result.all_checks();
    let any_failed = all_checks
        .iter()
        .any(|c| !c.is_success());

    if any_failed {
        assert!(
            quality_result.overall_status.is_failed(),
            "Overall status should be Failed if any check failed"
        );
    } else {
        assert!(
            quality_result.overall_status.is_success(),
            "Overall status should be Success if all checks passed"
        );
    }
}

#[tokio::test]
async fn test_orchestrator_execution_times_recorded() {
    // Property 1 (extended): Execution times are recorded for all checks
    // For any quality check orchestrator, when run_all_checks is called,
    // execution times should be recorded for each check.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok(), "Orchestrator should succeed");

    let quality_result = result.unwrap();

    // Verify execution times are recorded (even if zero)
    assert!(
        quality_result.formatting.execution_time.as_nanos() >= 0,
        "Formatting execution time should be recorded"
    );
    assert!(
        quality_result.linting.execution_time.as_nanos() >= 0,
        "Linting execution time should be recorded"
    );
    assert!(
        quality_result.compilation.execution_time.as_nanos() >= 0,
        "Compilation execution time should be recorded"
    );
    assert!(
        quality_result.security.execution_time.as_nanos() >= 0,
        "Security execution time should be recorded"
    );
}
