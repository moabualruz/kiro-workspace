//! Integration tests for Quality Checks
//!
//! Tests the full quality checks pipeline with real violations and edge cases.

use workspace_tools::infrastructure::quality_checks::{
    CheckType, DefaultQualityCheckOrchestrator, QualityCheckOrchestrator,
};

#[tokio::test]
async fn test_orchestrator_runs_all_checks() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await;

    assert!(result.is_ok());
    let quality_result = result.unwrap();

    // Verify all checks were executed
    assert_eq!(quality_result.formatting.check_type, CheckType::Formatting);
    assert_eq!(quality_result.linting.check_type, CheckType::Linting);
    assert_eq!(
        quality_result.compilation.check_type,
        CheckType::Compilation
    );
    assert_eq!(quality_result.security.check_type, CheckType::Security);
}

#[tokio::test]
async fn test_orchestrator_runs_individual_checks() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();

    // Test formatting check
    let formatting_result = orchestrator.run_check(CheckType::Formatting).await;
    assert!(formatting_result.is_ok());
    assert_eq!(formatting_result.unwrap().check_type, CheckType::Formatting);

    // Test linting check
    let linting_result = orchestrator.run_check(CheckType::Linting).await;
    assert!(linting_result.is_ok());
    assert_eq!(linting_result.unwrap().check_type, CheckType::Linting);

    // Test compilation check
    let compilation_result = orchestrator.run_check(CheckType::Compilation).await;
    assert!(compilation_result.is_ok());
    assert_eq!(
        compilation_result.unwrap().check_type,
        CheckType::Compilation
    );

    // Test security audit
    let security_result = orchestrator.run_check(CheckType::Security).await;
    assert!(security_result.is_ok());
    assert_eq!(security_result.unwrap().check_type, CheckType::Security);
}

#[tokio::test]
async fn test_all_checks_have_execution_time() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await.unwrap();

    // Verify all checks have execution time recorded
    assert!(result.formatting.execution_time.as_millis() > 0);
    assert!(result.linting.execution_time.as_millis() > 0);
    assert!(result.compilation.execution_time.as_millis() > 0);
    assert!(result.security.execution_time.as_millis() > 0);
}

#[tokio::test]
async fn test_quality_check_result_aggregation() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await.unwrap();

    // Verify overall status is calculated correctly
    let all_passed = result.formatting.is_success()
        && result.linting.is_success()
        && result.compilation.is_success()
        && result.security.is_success();

    if all_passed {
        assert!(result.overall_status.is_success());
    } else {
        assert!(result.overall_status.is_failed());
    }
}

#[tokio::test]
async fn test_all_violations_collected() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await.unwrap();

    // Verify all violations are collected
    let all_violations = result.all_violations();
    let total_violations = result.formatting.violation_count()
        + result.linting.violation_count()
        + result.compilation.violation_count()
        + result.security.violation_count();

    assert_eq!(all_violations.len(), total_violations);
}

#[tokio::test]
async fn test_check_result_status_consistency() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_all_checks().await.unwrap();

    // Verify status is consistent with violations
    if result.formatting.violation_count() == 0 {
        assert!(result.formatting.is_success());
    } else {
        assert!(!result.formatting.is_success());
    }

    if result.linting.violation_count() == 0 {
        assert!(result.linting.is_success());
    } else {
        assert!(!result.linting.is_success());
    }

    if result.compilation.violation_count() == 0 {
        assert!(result.compilation.is_success());
    } else {
        assert!(!result.compilation.is_success());
    }

    if result.security.violation_count() == 0 {
        assert!(result.security.is_success());
    } else {
        assert!(!result.security.is_success());
    }
}

#[tokio::test]
async fn test_formatting_check_execution() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_check(CheckType::Formatting).await.unwrap();

    // Verify formatting check executed
    assert_eq!(result.check_type, CheckType::Formatting);
    assert!(result.execution_time.as_millis() > 0);
}

#[tokio::test]
async fn test_linting_check_execution() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_check(CheckType::Linting).await.unwrap();

    // Verify linting check executed
    assert_eq!(result.check_type, CheckType::Linting);
    assert!(result.execution_time.as_millis() > 0);
}

#[tokio::test]
async fn test_compilation_check_execution() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator
        .run_check(CheckType::Compilation)
        .await
        .unwrap();

    // Verify compilation check executed
    assert_eq!(result.check_type, CheckType::Compilation);
    assert!(result.execution_time.as_millis() > 0);
}

#[tokio::test]
async fn test_security_audit_execution() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();
    let result = orchestrator.run_check(CheckType::Security).await.unwrap();

    // Verify security audit executed
    assert_eq!(result.check_type, CheckType::Security);
    assert!(result.execution_time.as_millis() > 0);
}

#[tokio::test]
async fn test_multiple_sequential_runs() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();

    // Run checks multiple times
    for _ in 0..3 {
        let result = orchestrator.run_all_checks().await;
        assert!(result.is_ok());
    }
}

#[tokio::test]
async fn test_concurrent_check_execution() {
    let orchestrator = DefaultQualityCheckOrchestrator::new();

    // Run multiple checks concurrently using join!
    let (formatting, linting, compilation, security) = tokio::join!(
        orchestrator.run_check(CheckType::Formatting),
        orchestrator.run_check(CheckType::Linting),
        orchestrator.run_check(CheckType::Compilation),
        orchestrator.run_check(CheckType::Security),
    );

    // Verify all checks completed successfully
    assert!(formatting.is_ok());
    assert!(linting.is_ok());
    assert!(compilation.is_ok());
    assert!(security.is_ok());
}

#[test]
fn test_check_type_display() {
    assert_eq!(CheckType::Formatting.to_string(), "Formatting");
    assert_eq!(CheckType::Linting.to_string(), "Linting");
    assert_eq!(CheckType::Compilation.to_string(), "Compilation");
    assert_eq!(CheckType::Security.to_string(), "Security");
}

#[test]
fn test_check_type_equality() {
    assert_eq!(CheckType::Formatting, CheckType::Formatting);
    assert_ne!(CheckType::Formatting, CheckType::Linting);
    assert_ne!(CheckType::Linting, CheckType::Compilation);
    assert_ne!(CheckType::Compilation, CheckType::Security);
}
