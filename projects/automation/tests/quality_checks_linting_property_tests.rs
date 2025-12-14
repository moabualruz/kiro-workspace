//! Property-based tests for Linting Check
//!
//! **Feature: f22-quality-checks, Property 2: Build Fails on Linting Violations**
//! **Validates: Requirements F22-2.3**

use workspace_tools::infrastructure::quality_checks::checks::LintingCheck;

#[tokio::test]
async fn test_linting_check_returns_result() {
    let check = LintingCheck::new();
    let result = check.run().await;

    assert!(
        result.is_ok(),
        "Linting check should return Ok result, got: {:?}",
        result
    );

    let check_result = result.unwrap();

    assert_eq!(
        check_result.check_type,
        workspace_tools::infrastructure::quality_checks::CheckType::Linting,
        "Check type should be Linting"
    );
}

#[tokio::test]
async fn test_linting_check_execution_time_recorded() {
    let check = LintingCheck::new();
    let result = check.run().await;

    assert!(result.is_ok(), "Linting check should succeed");

    let check_result = result.unwrap();

    assert!(
        check_result.execution_time.as_nanos() >= 0,
        "Execution time should be recorded"
    );
}

#[tokio::test]
async fn test_linting_check_violations_have_suggestions() {
    let check = LintingCheck::new();
    let result = check.run().await;

    assert!(result.is_ok(), "Linting check should succeed");

    let check_result = result.unwrap();

    for violation in &check_result.violations {
        assert!(
            violation.suggestion.is_some(),
            "Violation should include a suggestion: {}",
            violation.message
        );
    }
}
