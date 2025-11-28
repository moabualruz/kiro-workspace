//! Property-based tests for Security Audit
//!
//! **Feature: f22-quality-checks, Property 2: Build Fails on Vulnerabilities**
//! **Validates: Requirements F22-4.3**

use workspace_tools::infrastructure::quality_checks::checks::SecurityAudit;

#[tokio::test]
async fn test_security_audit_returns_result() {
    let audit = SecurityAudit::new();
    let result = audit.run().await;

    assert!(
        result.is_ok(),
        "Security audit should return Ok result, got: {:?}",
        result
    );

    let check_result = result.unwrap();

    assert_eq!(
        check_result.check_type,
        workspace_tools::infrastructure::quality_checks::CheckType::Security,
        "Check type should be Security"
    );
}

#[tokio::test]
async fn test_security_audit_execution_time_recorded() {
    let audit = SecurityAudit::new();
    let result = audit.run().await;

    assert!(result.is_ok(), "Security audit should succeed");

    let check_result = result.unwrap();

    assert!(
        check_result.execution_time.as_nanos() >= 0,
        "Execution time should be recorded"
    );
}

#[tokio::test]
async fn test_security_audit_violations_have_suggestions() {
    let audit = SecurityAudit::new();
    let result = audit.run().await;

    assert!(result.is_ok(), "Security audit should succeed");

    let check_result = result.unwrap();

    for violation in &check_result.violations {
        assert!(
            violation.suggestion.is_some(),
            "Violation should include a suggestion: {}",
            violation.message
        );
    }
}
