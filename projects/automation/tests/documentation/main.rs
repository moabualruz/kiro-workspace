use workspace_tools::documentation::*;

#[test]
fn test_verification_report_creation() {
    let report = VerificationReport::new();
    assert!(report.passed);
    assert!(report.completeness_issues.is_empty());
}

#[test]
fn test_example_result_creation() {
    let result = ExampleResult {
        title: "test".to_string(),
        success: true,
        error: None,
    };
    assert!(result.success);
    assert!(result.error.is_none());
}

#[test]
fn test_link_result_creation() {
    let result = LinkResult {
        link_text: "link".to_string(),
        link_target: "target".to_string(),
        valid: true,
        error: None,
    };
    assert!(result.valid);
}
