use workspace_tools::standards::report_generator::{
    ReportGenerator, ReportFormat, ReportSummary, JsonReport, JsonViolation,
};
use workspace_tools::standards::enforcement_types::{
    StandardViolation, ViolationSeverity, CodeLocation,
};
use std::collections::HashMap;

// ============================================================================
// Test Fixtures
// ============================================================================

fn create_test_violation(
    rule_id: &str,
    rule_name: &str,
    severity: ViolationSeverity,
    file: &str,
    line: usize,
    column: usize,
    message: &str,
) -> StandardViolation {
    StandardViolation::new(
        rule_id.to_string(),
        rule_name.to_string(),
        format!("rule-{}", rule_id),
        severity,
        CodeLocation::new(file.to_string(), line, column, "context".to_string()),
        message.to_string(),
        "code snippet".to_string(),
    )
}

fn create_test_violations() -> Vec<StandardViolation> {
    vec![
        create_test_violation(
            "ts-naming",
            "Naming Convention",
            ViolationSeverity::Warning,
            "src/user.ts",
            10,
            5,
            "Variable should use camelCase",
        ),
        create_test_violation(
            "ts-max-line",
            "Max Line Length",
            ViolationSeverity::Warning,
            "src/user.ts",
            15,
            1,
            "Line exceeds 100 characters",
        ),
        create_test_violation(
            "ts-security",
            "Security Issue",
            ViolationSeverity::Critical,
            "src/api.ts",
            20,
            10,
            "Avoid using eval",
        ),
        create_test_violation(
            "ts-complexity",
            "Complexity",
            ViolationSeverity::Error,
            "src/utils.ts",
            30,
            1,
            "Function too complex",
        ),
    ]
}

// ============================================================================
// Report Generator Tests
// ============================================================================

#[test]
fn test_report_generator_creation() {
    let generator = ReportGenerator::new();
    assert!(generator.is_ok());
}

#[test]
fn test_report_generator_plain_text_format() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    assert!(!report.is_empty());
}

#[test]
fn test_report_generator_json_format() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::Json);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    assert!(!report.is_empty());
    
    // Should be valid JSON
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&report);
    assert!(parsed.is_ok());
}

#[test]
fn test_report_generator_html_format() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::Html);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    assert!(!report.is_empty());
    assert!(report.contains("<html") || report.contains("<HTML"));
}

#[test]
fn test_report_generator_empty_violations() {
    let generator = ReportGenerator::new().unwrap();
    let violations = vec![];

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    assert!(!report.is_empty());
}

// ============================================================================
// Report Summary Tests
// ============================================================================

#[test]
fn test_report_summary_creation() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    assert_eq!(summary.total_violations, 4);
    assert_eq!(summary.critical_count, 1);
    assert_eq!(summary.error_count, 1);
    assert_eq!(summary.warning_count, 2);
    assert_eq!(summary.info_count, 0);
}

#[test]
fn test_report_summary_files_affected() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    assert_eq!(summary.files_affected, 3);
}

#[test]
fn test_report_summary_rules_violated() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    assert_eq!(summary.rules_violated, 4);
}

#[test]
fn test_report_summary_generated_at() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    assert!(!summary.generated_at.is_empty());
}

#[test]
fn test_report_summary_empty_violations() {
    let violations = vec![];
    let summary = ReportSummary::from_violations(&violations);

    assert_eq!(summary.total_violations, 0);
    assert_eq!(summary.critical_count, 0);
    assert_eq!(summary.error_count, 0);
    assert_eq!(summary.warning_count, 0);
    assert_eq!(summary.info_count, 0);
    assert_eq!(summary.files_affected, 0);
    assert_eq!(summary.rules_violated, 0);
}

// ============================================================================
// JSON Report Tests
// ============================================================================

#[test]
fn test_json_report_creation() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);
    
    let json_violations: Vec<JsonViolation> = violations
        .iter()
        .map(JsonViolation::from_violation)
        .collect();

    let mut violations_by_file = HashMap::new();
    for violation in &json_violations {
        violations_by_file
            .entry(violation.file.clone())
            .or_insert_with(Vec::new)
            .push(violation.clone());
    }

    let mut violations_by_severity = HashMap::new();
    for violation in &json_violations {
        violations_by_severity
            .entry(violation.severity.clone())
            .or_insert_with(Vec::new)
            .push(violation.clone());
    }

    let report = JsonReport {
        summary,
        violations: json_violations,
        violations_by_file,
        violations_by_severity,
    };

    assert_eq!(report.summary.total_violations, 4);
    assert_eq!(report.violations.len(), 4);
}

#[test]
fn test_json_violation_from_standard_violation() {
    let violation = create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "src/user.ts",
        10,
        5,
        "Variable should use camelCase",
    );

    let json_violation = JsonViolation::from_violation(&violation);

    assert_eq!(json_violation.rule_id, "ts-naming");
    assert_eq!(json_violation.rule_name, "Naming Convention");
    assert_eq!(json_violation.severity, "warning");
    assert_eq!(json_violation.file, "src/user.ts");
    assert_eq!(json_violation.line, 10);
    assert_eq!(json_violation.column, 5);
}

// ============================================================================
// Report Categorization Tests
// ============================================================================

#[test]
fn test_report_categorization_by_file() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::Json);
    assert!(result.is_ok());
    
    let report_str = result.unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&report_str).unwrap();
    
    // Should have violations_by_file
    assert!(parsed.get("violations_by_file").is_some());
}

#[test]
fn test_report_categorization_by_severity() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::Json);
    assert!(result.is_ok());
    
    let report_str = result.unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&report_str).unwrap();
    
    // Should have violations_by_severity
    assert!(parsed.get("violations_by_severity").is_some());
}

#[test]
fn test_report_sorting_by_severity() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    
    // Critical should appear before warning
    let critical_pos = report.find("Critical");
    let warning_pos = report.find("Warning");
    
    if let (Some(c), Some(w)) = (critical_pos, warning_pos) {
        assert!(c < w);
    }
}

#[test]
fn test_report_sorting_by_file() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    
    // Should contain file names
    assert!(report.contains("src/user.ts") || report.contains("user.ts"));
    assert!(report.contains("src/api.ts") || report.contains("api.ts"));
}

// ============================================================================
// Report Statistics Tests
// ============================================================================

#[test]
fn test_report_statistics_total_violations() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    assert_eq!(summary.total_violations, violations.len());
}

#[test]
fn test_report_statistics_by_severity() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    let total_by_severity = summary.critical_count
        + summary.error_count
        + summary.warning_count
        + summary.info_count;

    assert_eq!(total_by_severity, summary.total_violations);
}

#[test]
fn test_report_statistics_files_affected() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    assert!(summary.files_affected > 0);
    assert!(summary.files_affected <= violations.len());
}

#[test]
fn test_report_statistics_rules_violated() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    assert!(summary.rules_violated > 0);
    assert!(summary.rules_violated <= violations.len());
}

// ============================================================================
// Report Format Tests
// ============================================================================

#[test]
fn test_plain_text_report_includes_violations() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    
    // Should include violation information
    assert!(report.contains("Naming Convention") || report.contains("ts-naming"));
}

#[test]
fn test_plain_text_report_includes_summary() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    
    // Should include summary information
    assert!(report.contains("Total") || report.contains("total") || report.contains("violations"));
}

#[test]
fn test_json_report_valid_structure() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::Json);
    assert!(result.is_ok());
    
    let report_str = result.unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&report_str).unwrap();
    
    // Should have required fields
    assert!(parsed.get("summary").is_some());
    assert!(parsed.get("violations").is_some());
}

#[test]
fn test_html_report_valid_structure() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let result = generator.generate(&violations, ReportFormat::Html);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    
    // Should have HTML structure
    assert!(report.contains("<") && report.contains(">"));
}

// ============================================================================
// Edge Case Tests
// ============================================================================

#[test]
fn test_report_with_single_violation() {
    let generator = ReportGenerator::new().unwrap();
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "src/user.ts",
        10,
        5,
        "Variable should use camelCase",
    )];

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
}

#[test]
fn test_report_with_many_violations() {
    let generator = ReportGenerator::new().unwrap();
    let mut violations = vec![];
    
    for i in 0..100 {
        violations.push(create_test_violation(
            &format!("rule-{}", i),
            &format!("Rule {}", i),
            ViolationSeverity::Warning,
            &format!("src/file{}.ts", i % 10),
            i,
            1,
            &format!("Violation {}", i),
        ));
    }

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
}

#[test]
fn test_report_with_special_characters_in_message() {
    let generator = ReportGenerator::new().unwrap();
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "src/user.ts",
        10,
        5,
        "Variable should use camelCase: <special> & \"quoted\"",
    )];

    let result = generator.generate(&violations, ReportFormat::Json);
    assert!(result.is_ok());
}

#[test]
fn test_report_with_unicode_in_message() {
    let generator = ReportGenerator::new().unwrap();
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "src/user.ts",
        10,
        5,
        "变量应该使用 camelCase",
    )];

    let result = generator.generate(&violations, ReportFormat::Json);
    assert!(result.is_ok());
}

#[test]
fn test_report_with_very_long_message() {
    let generator = ReportGenerator::new().unwrap();
    let long_message = "a".repeat(1000);
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "src/user.ts",
        10,
        5,
        &long_message,
    )];

    let result = generator.generate(&violations, ReportFormat::PlainText);
    assert!(result.is_ok());
}

// ============================================================================
// Report Consistency Tests
// ============================================================================

#[test]
fn test_report_consistency_across_formats() {
    let generator = ReportGenerator::new().unwrap();
    let violations = create_test_violations();

    let text_result = generator.generate(&violations, ReportFormat::PlainText);
    let json_result = generator.generate(&violations, ReportFormat::Json);
    let html_result = generator.generate(&violations, ReportFormat::Html);

    assert!(text_result.is_ok());
    assert!(json_result.is_ok());
    assert!(html_result.is_ok());

    // All should contain violation count
    let text = text_result.unwrap();
    let json = json_result.unwrap();
    
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    let json_count = parsed.get("summary")
        .and_then(|s| s.get("total_violations"))
        .and_then(|c| c.as_u64())
        .unwrap_or(0);

    assert_eq!(json_count as usize, violations.len());
}

#[test]
fn test_report_summary_consistency() {
    let violations = create_test_violations();
    let summary = ReportSummary::from_violations(&violations);

    // Verify consistency
    assert_eq!(
        summary.critical_count + summary.error_count + summary.warning_count + summary.info_count,
        summary.total_violations
    );
}
