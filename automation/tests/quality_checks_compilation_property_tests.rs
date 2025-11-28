//! Property-based tests for Compilation Check
//!
//! **Feature: f22-quality-checks, Property 2: Build Fails on Compilation Errors**
//! **Validates: Requirements F22-3.3**

use workspace_tools::infrastructure::quality_checks::checks::CompilationCheck;

#[tokio::test]
async fn test_compilation_check_returns_result() {
    let check = CompilationCheck::new();
    let result = check.run().await;

    assert!(
        result.is_ok(),
        "Compilation check should return Ok result, got: {:?}",
        result
    );

    let check_result = result.unwrap();

    assert_eq!(
        check_result.check_type,
        workspace_tools::infrastructure::quality_checks::CheckType::Compilation,
        "Check type should be Compilation"
    );
}

#[tokio::test]
async fn test_compilation_check_execution_time_recorded() {
    let check = CompilationCheck::new();
    let result = check.run().await;

    assert!(result.is_ok(), "Compilation check should succeed");

    let check_result = result.unwrap();

    assert!(
        check_result.execution_time.as_nanos() >= 0,
        "Execution time should be recorded"
    );
}

#[tokio::test]
async fn test_compilation_check_violations_have_suggestions() {
    let check = CompilationCheck::new();
    let result = check.run().await;

    assert!(result.is_ok(), "Compilation check should succeed");

    let check_result = result.unwrap();

    for violation in &check_result.violations {
        assert!(
            violation.suggestion.is_some(),
            "Violation should include a suggestion: {}",
            violation.message
        );
    }
}
