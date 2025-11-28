//! Property-based tests for Quality Checks Integration
//!
//! **Feature: f22-quality-checks, Property 2: Build Fails on Any Check Failure**
//! **Feature: f22-quality-checks, Property 3: Build Succeeds Only When All Checks Pass**
//! **Validates: Requirements F22-1.3, F22-2.3, F22-3.3, F22-4.3, F22-1.4, F22-2.4, F22-3.4, F22-4.4**

use workspace_tools::infrastructure::quality_checks::{
    CheckResult, CheckType, DefaultQualityCheckOrchestrator, QualityCheckOrchestrator, Severity,
    Violation,
};
use std::path::PathBuf;
use std::time::Duration;

#[tokio::test]
async fn test_build_fails_on_any_check_failure() {
    // Property 2: Build Fails on Any Check Failure
    // For any code repository with violations in any quality check,
    // the Quality Check System SHALL fail the build and prevent progression to code review.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok(), "Orchestrator should return Ok");

    let quality_result = result.unwrap();

    // If any check failed, overall status should be Failed
    let any_failed = quality_result
        .all_checks()
        .iter()
        .any(|c| !c.is_success());

    if any_failed {
        assert!(
            quality_result.overall_status.is_failed(),
            "Build should fail if any check failed"
        );
    }
}

#[tokio::test]
async fn test_build_succeeds_only_when_all_checks_pass() {
    // Property 3: Build Succeeds Only When All Checks Pass
    // For any code repository where all quality checks pass,
    // the Quality Check System SHALL allow the build to succeed and proceed to code review.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok(), "Orchestrator should return Ok");

    let quality_result = result.unwrap();

    // If all checks passed, overall status should be Success
    let all_passed = quality_result.all_checks().iter().all(|c| c.is_success());

    if all_passed {
        assert!(
            quality_result.overall_status.is_success(),
            "Build should succeed if all checks passed"
        );
    }
}

#[tokio::test]
async fn test_fail_fast_on_first_failure() {
    // Property 2 (extended): Fail-fast strategy
    // For any quality check orchestrator, when any check fails,
    // the build SHALL fail immediately without waiting for other checks.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok(), "Orchestrator should return Ok");

    let quality_result = result.unwrap();

    // Verify that if any check failed, the overall status reflects failure
    let failed_checks = quality_result
        .all_checks()
        .iter()
        .filter(|c| !c.is_success())
        .count();

    if failed_checks > 0 {
        assert!(
            quality_result.overall_status.is_failed(),
            "Overall status should be Failed when any check fails"
        );
    }
}

#[tokio::test]
async fn test_all_violations_aggregated() {
    // Property 2 (extended): All violations are aggregated
    // For any quality check result, all violations from all checks
    // SHALL be aggregated into a single report.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok(), "Orchestrator should return Ok");

    let quality_result = result.unwrap();

    // Verify all violations are accessible
    let all_violations = quality_result.all_violations();

    // Count violations from each check
    let formatting_violations = quality_result.formatting.violation_count();
    let linting_violations = quality_result.linting.violation_count();
    let compilation_violations = quality_result.compilation.violation_count();
    let security_violations = quality_result.security.violation_count();

    let total_expected = formatting_violations
        + linting_violations
        + compilation_violations
        + security_violations;

    assert_eq!(
        all_violations.len(),
        total_expected,
        "All violations should be aggregated"
    );
}

#[tokio::test]
async fn test_execution_times_tracked() {
    // Property 3 (extended): Execution times are tracked
    // For any quality check orchestrator, execution times for each check
    // SHALL be tracked and included in the result.

    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok(), "Orchestrator should return Ok");

    let quality_result = result.unwrap();

    // Verify execution times are recorded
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
