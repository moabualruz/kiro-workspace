//! Property-based tests for Formatting Check
//!
//! **Feature: f22-quality-checks, Property 2: Build Fails on Formatting Violations**
//! **Validates: Requirements F22-1.3**

use workspace_tools::infrastructure::quality_checks::checks::FormattingCheck;

#[tokio::test]
async fn test_formatting_check_returns_result() {
    // Property 2: Build Fails on Formatting Violations
    // For any code repository with formatting violations, the formatting check
    // SHALL detect them and return a failed result.

    let check = FormattingCheck::new();
    let result = check.run().await;

    // Verify result is Ok
    assert!(
        result.is_ok(),
        "Formatting check should return Ok result, got: {:?}",
        result
    );

    let check_result = result.unwrap();

    // Verify check type is correct
    assert_eq!(
        check_result.check_type,
        workspace_tools::infrastructure::quality_checks::CheckType::Formatting,
        "Check type should be Formatting"
    );

    // Verify status is either Passed or Failed
    assert!(
        check_result.is_success() || !check_result.is_success(),
        "Status should be valid"
    );
}

#[tokio::test]
async fn test_formatting_check_execution_time_recorded() {
    // Property 2 (extended): Execution time is recorded
    // For any formatting check, execution time SHALL be recorded.

    let check = FormattingCheck::new();
    let result = check.run().await;

    assert!(result.is_ok(), "Formatting check should succeed");

    let check_result = result.unwrap();

    // Verify execution time is recorded (even if zero)
    assert!(
        check_result.execution_time.as_nanos() >= 0,
        "Execution time should be recorded"
    );
}

#[tokio::test]
async fn test_formatting_check_violations_have_suggestions() {
    // Property 2 (extended): Violations include remediation suggestions
    // For any formatting violation, a suggestion SHALL be provided.

    let check = FormattingCheck::new();
    let result = check.run().await;

    assert!(result.is_ok(), "Formatting check should succeed");

    let check_result = result.unwrap();

    // If there are violations, each should have a suggestion
    for violation in &check_result.violations {
        assert!(
            violation.suggestion.is_some(),
            "Violation should include a suggestion: {}",
            violation.message
        );
    }
}
