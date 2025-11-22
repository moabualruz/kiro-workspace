//! Integration tests for the Validation Phase Handler
//!
//! Tests the validation phase implementation including:
//! - Multi-level validation (syntax, schema, rules, compliance, security)
//! - Correction suggestion generation
//! - Validation result formatting
//! - Error and warning handling

use workspace_tools::workflow::{
    Location, PhaseHandler, Severity, ValidationCategory, WorkflowPhase,
};
use workspace_tools::workflow::validation_phase::ValidationMetrics;
use workspace_tools::workflow::validation_phase::ValidationPhaseHandler;
use workspace_tools::workflow::validation_phase::ValidationPhaseResult;
use workspace_tools::generation::standards_validation_metrics::ValidationMetrics as GenValidationMetrics;

#[test]
fn test_validation_phase_handler_creation() {
    let handler = ValidationPhaseHandler::new()
        .add_workspace_rule(
            "naming_convention".to_string(),
            "Use camelCase for functions".to_string(),
        )
        .add_compliance_requirement(
            "documentation".to_string(),
            "All functions must be documented".to_string(),
        )
        .add_security_constraint(
            "no_hardcoded_secrets".to_string(),
            "No hardcoded secrets allowed".to_string(),
        );

    assert_eq!(handler.phase(), WorkflowPhase::Validation);
}

#[test]
fn test_validation_phase_result_creation() {
    let code = "fn main() { println!(\"Hello\"); }".to_string();
    let result = ValidationPhaseResult::new(code.clone());

    assert_eq!(result.generated_code, code);
    assert!(result.validation_errors.is_empty());
    assert!(result.validation_warnings.is_empty());
    assert!(result.is_valid());
}

#[test]
fn test_validation_issue_with_error() {
    let code = "fn main() { password = \"secret123\"; }".to_string();
    let mut result = ValidationPhaseResult::new(code);

    let error = ValidationPhaseIssue::new(
        ValidationCategory::Security,
        Severity::Error,
        "Hardcoded secret detected".to_string(),
        Location::new("test.rs".to_string()),
        "no_hardcoded_secrets".to_string(),
    )
    .with_context("password = \"secret123\";".to_string())
    .with_suggested_fix("Use environment variables for secrets".to_string());

    result = result.add_error(error);

    assert!(!result.is_valid());
    assert_eq!(result.validation_errors.len(), 1);
    assert_eq!(result.validation_errors[0].severity, Severity::Error);
}

#[test]
fn test_validation_issue_with_warning() {
    let code = "fn main() { println!(\"Hello\"); }".to_string();
    let mut result = ValidationPhaseResult::new(code);

    let warning = ValidationPhaseIssue::new(
        ValidationCategory::Quality,
        Severity::Warning,
        "Missing documentation".to_string(),
        Location::new("test.rs".to_string()),
        "documentation".to_string(),
    )
    .with_suggested_fix("Add /// documentation comments".to_string());

    result = result.add_warning(warning);

    assert!(result.is_valid()); // Warnings don't make validation invalid
    assert_eq!(result.validation_warnings.len(), 1);
}

#[test]
fn test_validation_metrics() {
    let mut metrics = ValidationMetrics::new();
    metrics.total_lines = 100;
    metrics.total_files = 1;
    metrics.coverage_percentage = 100.0;

    metrics.add_error(ValidationCategory::Syntax);
    metrics.add_error(ValidationCategory::Syntax);
    metrics.add_warning(ValidationCategory::Quality);

    assert_eq!(metrics.total_lines, 100);
    assert_eq!(metrics.total_files, 1);
    assert_eq!(metrics.errors_by_category.get("Syntax"), Some(&2));
    assert_eq!(metrics.warnings_by_category.get("Quality"), Some(&1));
}

#[test]
fn test_validation_result_summary() {
    let code = "fn main() {}".to_string();
    let mut result = ValidationPhaseResult::new(code);

    let error = ValidationPhaseIssue::new(
        ValidationCategory::Syntax,
        Severity::Error,
        "Syntax error".to_string(),
        Location::new("test.rs".to_string()),
        "syntax_rule".to_string(),
    );
    result = result.add_error(error);

    let warning = ValidationPhaseIssue::new(
        ValidationCategory::Quality,
        Severity::Warning,
        "Quality warning".to_string(),
        Location::new("test.rs".to_string()),
        "quality_rule".to_string(),
    );
    result = result.add_warning(warning);

    let summary = result.summary();
    assert!(summary.contains("1 errors"));
    assert!(summary.contains("1 warnings"));
}

#[test]
fn test_validation_with_multiple_errors() {
    let code = "fn main() { password = \"secret\"; api_key = \"key123\"; }".to_string();
    let mut result = ValidationPhaseResult::new(code);

    let error1 = ValidationPhaseIssue::new(
        ValidationCategory::Security,
        Severity::Error,
        "Hardcoded password".to_string(),
        Location::with_position("test.rs".to_string(), 1, 20),
        "no_hardcoded_secrets".to_string(),
    );
    result = result.add_error(error1);

    let error2 = ValidationPhaseIssue::new(
        ValidationCategory::Security,
        Severity::Error,
        "Hardcoded API key".to_string(),
        Location::with_position("test.rs".to_string(), 1, 45),
        "no_hardcoded_secrets".to_string(),
    );
    result = result.add_error(error2);

    assert_eq!(result.validation_errors.len(), 2);
    assert!(!result.is_valid());
}

#[test]
fn test_validation_issue_location() {
    let location = Location::with_position("test.rs".to_string(), 42, 15);

    assert_eq!(location.file, "test.rs");
    assert_eq!(location.line, Some(42));
    assert_eq!(location.column, Some(15));
}

#[test]
fn test_validation_approval_requirement() {
    let code = "fn main() {}".to_string();
    let mut result = ValidationPhaseResult::new(code);

    let error = ValidationPhaseIssue::new(
        ValidationCategory::Security,
        Severity::Error,
        "Security violation".to_string(),
        Location::new("test.rs".to_string()),
        "security_rule".to_string(),
    );
    result = result.add_error(error);
    result = result.with_approval_required("Fix security violations before proceeding".to_string());

    assert!(result.requires_approval);
    assert_eq!(
        result.approval_reason,
        Some("Fix security violations before proceeding".to_string())
    );
}

#[test]
fn test_validation_phase_handler_with_rules() {
    let handler = ValidationPhaseHandler::new()
        .add_workspace_rule(
            "naming_convention".to_string(),
            "Use camelCase for functions".to_string(),
        )
        .add_workspace_rule(
            "error_handling".to_string(),
            "Use proper error handling".to_string(),
        )
        .add_compliance_requirement(
            "documentation".to_string(),
            "All functions must be documented".to_string(),
        )
        .add_security_constraint(
            "no_hardcoded_secrets".to_string(),
            "No hardcoded secrets allowed".to_string(),
        )
        .add_security_constraint(
            "input_validation".to_string(),
            "Validate all inputs".to_string(),
        );

    // Verify handler was created successfully
    assert_eq!(handler.phase(), WorkflowPhase::Validation);
}

#[test]
fn test_validation_issue_with_context() {
    let issue = ValidationPhaseIssue::new(
        ValidationCategory::Syntax,
        Severity::Error,
        "Missing semicolon".to_string(),
        Location::with_position("test.rs".to_string(), 5, 10),
        "syntax_rule".to_string(),
    )
    .with_context("let x = 42".to_string())
    .with_suggested_fix("let x = 42;".to_string());

    assert_eq!(issue.context, Some("let x = 42".to_string()));
    assert_eq!(issue.suggested_fix, Some("let x = 42;".to_string()));
}

#[test]
fn test_validation_result_serialization() {
    let code = "fn main() {}".to_string();
    let result = ValidationPhaseResult::new(code);

    // Test that result can be serialized to JSON
    let json = serde_json::to_string(&result).expect("Failed to serialize");
    assert!(json.contains("validation_id"));
    assert!(json.contains("validation_status"));

    // Test that result can be deserialized from JSON
    let deserialized: ValidationPhaseResult =
        serde_json::from_str(&json).expect("Failed to deserialize");
    assert_eq!(deserialized.validation_id, result.validation_id);
}

#[test]
fn test_validation_metrics_serialization() {
    let mut metrics = ValidationMetrics::new();
    metrics.total_lines = 100;
    metrics.total_files = 1;
    metrics.add_error(ValidationCategory::Syntax);

    let json = serde_json::to_string(&metrics).expect("Failed to serialize");
    assert!(json.contains("total_lines"));
    assert!(json.contains("total_files"));

    let deserialized: ValidationMetrics =
        serde_json::from_str(&json).expect("Failed to deserialize");
    assert_eq!(deserialized.total_lines, 100);
}

#[test]
fn test_validation_issue_serialization() {
    let issue = ValidationPhaseIssue::new(
        ValidationCategory::Security,
        Severity::Error,
        "Security issue".to_string(),
        Location::new("test.rs".to_string()),
        "security_rule".to_string(),
    );

    let json = serde_json::to_string(&issue).expect("Failed to serialize");
    assert!(json.contains("Security"));
    assert!(json.contains("Error"));

    let deserialized: ValidationPhaseIssue =
        serde_json::from_str(&json).expect("Failed to deserialize");
    assert_eq!(deserialized.category, ValidationCategory::Security);
    assert_eq!(deserialized.severity, Severity::Error);
}

#[test]
fn test_validation_phase_result_with_suggestions() {
    let code = "fn main() { unwrap() }".to_string();
    let mut result = ValidationPhaseResult::new(code);

    let error = ValidationPhaseIssue::new(
        ValidationCategory::Quality,
        Severity::Warning,
        "Avoid using unwrap()".to_string(),
        Location::new("test.rs".to_string()),
        "error_handling".to_string(),
    )
    .with_suggested_fix("Use ? operator or match statement".to_string());

    result = result.add_warning(error);

    // Verify that suggestions can be generated
    assert_eq!(result.validation_warnings.len(), 1);
    assert_eq!(
        result.validation_warnings[0].suggested_fix,
        Some("Use ? operator or match statement".to_string())
    );
}

#[test]
fn test_validation_categories() {
    // Test all validation categories
    let categories = vec![
        ValidationCategory::Syntax,
        ValidationCategory::Schema,
        ValidationCategory::Governance,
        ValidationCategory::Compliance,
        ValidationCategory::Security,
        ValidationCategory::Quality,
    ];

    for category in categories {
        let issue = ValidationPhaseIssue::new(
            category,
            Severity::Warning,
            "Test issue".to_string(),
            Location::new("test.rs".to_string()),
            "test_rule".to_string(),
        );

        assert_eq!(issue.category, category);
    }
}

#[test]
fn test_validation_severity_levels() {
    // Test all severity levels
    let severities = vec![Severity::Info, Severity::Warning, Severity::Error];

    for severity in severities {
        let issue = ValidationPhaseIssue::new(
            ValidationCategory::Quality,
            severity,
            "Test issue".to_string(),
            Location::new("test.rs".to_string()),
            "test_rule".to_string(),
        );

        assert_eq!(issue.severity, severity);
    }
}

#[test]
fn test_validation_empty_result() {
    let code = "fn main() {}".to_string();
    let result = ValidationPhaseResult::new(code);

    assert!(result.is_valid());
    assert_eq!(result.validation_errors.len(), 0);
    assert_eq!(result.validation_warnings.len(), 0);
    assert_eq!(result.correction_suggestions.len(), 0);
}

#[test]
fn test_validation_result_timestamp() {
    let code = "fn main() {}".to_string();
    let result = ValidationPhaseResult::new(code);

    // Verify that timestamp is set
    assert!(!result.validated_at.is_empty());
    // Verify that timestamp is in RFC3339 format
    assert!(result.validated_at.contains('T'));
}
