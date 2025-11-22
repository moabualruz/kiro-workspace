//! Unit tests for violation detection and reporting
//!
//! Tests for the violation detection system including:
//! - Violation detection accuracy
//! - Report generation
//! - Guidance generation
//! - Violation categorization and grouping

use workspace_tools::governance::compliance::{
    CodeExample, ComplianceCategory, ComplianceCriterion, ComplianceRequirement,
    ComplianceSeverity, ComplianceContext, EnforcementLevel, EnforcementPoint,
    EnforcementPolicy, RemediationGuide, RequirementScope, ScopeType,
};
use workspace_tools::governance::violation_detector::{
    ViolationDetector, ViolationDetectionResult,
};
use chrono::Utc;
use std::collections::HashMap;

fn create_test_standard(id: &str, name: &str, severity: ComplianceSeverity) -> ComplianceRequirement {
    ComplianceRequirement {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test standard: {}", name),
        category: ComplianceCategory::Security,
        severity,
        scope: RequirementScope {
            applies_to: ScopeType::AllProjects,
            project_types: vec![],
            entity_types: vec![],
        },
        criteria: vec![ComplianceCriterion {
            criterion: format!("{}-rule", id),
            measurable: true,
            validation_rule: "required_pattern".to_string(),
            auto_fixable: false,
        }],
        enforcement: EnforcementPolicy {
            enforcement_level: EnforcementLevel::Block,
            enforcement_point: EnforcementPoint::Generation,
            auto_correction: false,
        },
        remediation: RemediationGuide {
            steps: vec!["Step 1".to_string(), "Step 2".to_string()],
            examples: vec![CodeExample {
                language: "rust".to_string(),
                code: "let x = 5;".to_string(),
            }],
            effort_estimate: "1 hour".to_string(),
            auto_fixable: false,
        },
        version: "1.0.0".to_string(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
        enabled: true,
        metadata: HashMap::new(),
    }
}

fn create_test_context(project: &str, entity: &str, file: &str) -> ComplianceContext {
    ComplianceContext {
        project: Some(project.to_string()),
        project_type: None,
        entity: Some(entity.to_string()),
        entity_type: None,
        operation: None,
        file_path: Some(file.to_string()),
        code: None,
        language: None,
    }
}

#[test]
fn test_violation_detector_creation() {
    let detector = ViolationDetector::new();
    // Detector should be created successfully
    let context = create_test_context("test-project", "test_entity", "test.rs");
    let result = detector
        .detect_violations("required_pattern", "test.rs", &context)
        .unwrap();
    // Should pass with no violations
    assert!(result.passed);
}

#[test]
fn test_register_single_standard() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);

    let result = detector.register_standard(standard);
    assert!(result.is_ok());
}

#[test]
fn test_register_multiple_standards() {
    let detector = ViolationDetector::new();

    let std1 = create_test_standard("std-001", "Standard 1", ComplianceSeverity::Critical);
    let std2 = create_test_standard("std-002", "Standard 2", ComplianceSeverity::High);
    let std3 = create_test_standard("std-003", "Standard 3", ComplianceSeverity::Medium);

    detector.register_standard(std1).unwrap();
    detector.register_standard(std2).unwrap();
    detector.register_standard(std3).unwrap();

    // All standards registered successfully
    let context = create_test_context("test-project", "test_entity", "test.rs");
    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();
    // Should have 3 violations
    assert_eq!(result.violations.len(), 3);
}

#[test]
fn test_detect_violations_with_missing_pattern() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    // Code without required pattern should have violation
    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    assert!(!result.passed);
    assert_eq!(result.violations.len(), 1);
    assert_eq!(result.violations[0].requirement_id, "std-001");
}

#[test]
fn test_detect_violations_with_pattern_present() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    // Code with required pattern should pass
    let result = detector
        .detect_violations("required_pattern let x = 5;", "test.rs", &context)
        .unwrap();

    assert!(result.passed);
    assert_eq!(result.violations.len(), 0);
}

#[test]
fn test_detect_violations_multiple_standards() {
    let detector = ViolationDetector::new();

    let std1 = create_test_standard("std-001", "Standard 1", ComplianceSeverity::Critical);
    let std2 = create_test_standard("std-002", "Standard 2", ComplianceSeverity::High);

    detector.register_standard(std1).unwrap();
    detector.register_standard(std2).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    // Code without required pattern should have violations for both standards
    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    assert!(!result.passed);
    assert_eq!(result.violations.len(), 2);
}

#[test]
fn test_violation_detection_result_structure() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    // Check result structure
    assert!(!result.passed);
    assert!(!result.violations.is_empty());
    assert!(result.duration_ms >= 0);

    // Check violation structure
    let violation = &result.violations[0];
    assert_eq!(violation.requirement_id, "std-001");
    assert_eq!(violation.location.file, "test.rs");
    assert_eq!(violation.location.entity, Some("test_entity".to_string()));
}

#[test]
fn test_group_violations_by_requirement() {
    let detector = ViolationDetector::new();

    let std1 = create_test_standard("std-001", "Standard 1", ComplianceSeverity::Critical);
    let std2 = create_test_standard("std-002", "Standard 2", ComplianceSeverity::High);

    detector.register_standard(std1).unwrap();
    detector.register_standard(std2).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let grouped = detector.group_violations(&result.violations);

    assert_eq!(grouped.by_requirement.len(), 2);
    assert!(grouped.by_requirement.contains_key("std-001"));
    assert!(grouped.by_requirement.contains_key("std-002"));
}

#[test]
fn test_group_violations_by_severity() {
    let detector = ViolationDetector::new();

    let std1 = create_test_standard("std-001", "Standard 1", ComplianceSeverity::Critical);
    let std2 = create_test_standard("std-002", "Standard 2", ComplianceSeverity::High);
    let std3 = create_test_standard("std-003", "Standard 3", ComplianceSeverity::Medium);

    detector.register_standard(std1).unwrap();
    detector.register_standard(std2).unwrap();
    detector.register_standard(std3).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let grouped = detector.group_violations(&result.violations);

    assert_eq!(grouped.by_severity.len(), 3);
}

#[test]
fn test_group_violations_by_location() {
    let detector = ViolationDetector::new();

    let std1 = create_test_standard("std-001", "Standard 1", ComplianceSeverity::Critical);
    detector.register_standard(std1).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let grouped = detector.group_violations(&result.violations);

    assert_eq!(grouped.by_location.len(), 1);
    assert!(grouped.by_location.contains_key("test.rs"));
}

#[test]
fn test_group_violations_by_type() {
    let detector = ViolationDetector::new();

    let std1 = create_test_standard("std-001", "Standard 1", ComplianceSeverity::Critical);
    detector.register_standard(std1).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let grouped = detector.group_violations(&result.violations);

    assert_eq!(grouped.by_type.len(), 1);
    assert!(grouped.by_type.contains_key("std-001-rule"));
}

#[test]
fn test_generate_report_empty_violations() {
    let detector = ViolationDetector::new();

    let report = detector.generate_report(&[]);

    assert_eq!(report, "No violations detected.");
}

#[test]
fn test_generate_report_single_violation() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::Critical);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let report = detector.generate_report(&result.violations);

    assert!(report.contains("Standards Violation Report"));
    assert!(report.contains("1 total violations"));
    assert!(report.contains("Critical: 1"));
    assert!(report.contains("test.rs"));
}

#[test]
fn test_generate_report_multiple_violations() {
    let detector = ViolationDetector::new();

    let std1 = create_test_standard("std-001", "Standard 1", ComplianceSeverity::Critical);
    let std2 = create_test_standard("std-002", "Standard 2", ComplianceSeverity::High);
    let std3 = create_test_standard("std-003", "Standard 3", ComplianceSeverity::Medium);

    detector.register_standard(std1).unwrap();
    detector.register_standard(std2).unwrap();
    detector.register_standard(std3).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let report = detector.generate_report(&result.violations);

    assert!(report.contains("3 total violations"));
    assert!(report.contains("Critical: 1"));
    assert!(report.contains("High: 1"));
    assert!(report.contains("Medium: 1"));
    assert!(report.contains("Violations by Severity"));
}

#[test]
fn test_generate_report_includes_location_info() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "src/main.rs");

    let result = detector
        .detect_violations("let x = 5;", "src/main.rs", &context)
        .unwrap();

    let report = detector.generate_report(&result.violations);

    assert!(report.contains("src/main.rs"));
    assert!(report.contains("test_entity"));
}

#[test]
fn test_generate_remediation_guidance_empty() {
    let detector = ViolationDetector::new();

    let guidance = detector.generate_remediation_guidance(&[]);

    assert_eq!(guidance, "No violations to remediate.");
}

#[test]
fn test_generate_remediation_guidance_single_violation() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let guidance = detector.generate_remediation_guidance(&result.violations);

    assert!(guidance.contains("Remediation Guidance"));
    assert!(guidance.contains("std-001"));
    assert!(guidance.contains("Step 1"));
    assert!(guidance.contains("Step 2"));
}

#[test]
fn test_generate_remediation_guidance_includes_examples() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let guidance = detector.generate_remediation_guidance(&result.violations);

    assert!(guidance.contains("Examples:"));
    assert!(guidance.contains("rust"));
    assert!(guidance.contains("let x = 5;"));
}

#[test]
fn test_generate_remediation_guidance_includes_effort() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    let guidance = detector.generate_remediation_guidance(&result.violations);

    assert!(guidance.contains("Effort Estimate: 1 hour"));
}

#[test]
fn test_violation_detection_with_disabled_standard() {
    let detector = ViolationDetector::new();

    let mut standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    standard.enabled = false;

    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    // Disabled standard should not produce violations
    assert!(result.passed);
    assert_eq!(result.violations.len(), 0);
}

#[test]
fn test_violation_detection_performance() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    // Detection should be reasonably fast (< 1000ms)
    assert!(result.duration_ms < 1000);
}

#[test]
fn test_violation_location_information() {
    let detector = ViolationDetector::new();
    let standard = create_test_standard("std-001", "Test Standard", ComplianceSeverity::High);
    detector.register_standard(standard).unwrap();

    let context = create_test_context("test-project", "test_entity", "src/lib.rs");

    let result = detector
        .detect_violations("let x = 5;", "src/lib.rs", &context)
        .unwrap();

    let violation = &result.violations[0];
    assert_eq!(violation.location.file, "src/lib.rs");
    assert_eq!(violation.location.entity, Some("test_entity".to_string()));
}

#[test]
fn test_violation_severity_levels() {
    let detector = ViolationDetector::new();

    let critical = create_test_standard("std-001", "Critical", ComplianceSeverity::Critical);
    let high = create_test_standard("std-002", "High", ComplianceSeverity::High);
    let medium = create_test_standard("std-003", "Medium", ComplianceSeverity::Medium);
    let low = create_test_standard("std-004", "Low", ComplianceSeverity::Low);

    detector.register_standard(critical).unwrap();
    detector.register_standard(high).unwrap();
    detector.register_standard(medium).unwrap();
    detector.register_standard(low).unwrap();

    let context = create_test_context("test-project", "test_entity", "test.rs");

    let result = detector
        .detect_violations("let x = 5;", "test.rs", &context)
        .unwrap();

    assert_eq!(result.violations.len(), 4);

    let severities: Vec<_> = result
        .violations
        .iter()
        .map(|v| &v.severity)
        .collect();

    assert!(severities.contains(&&ComplianceSeverity::Critical));
    assert!(severities.contains(&&ComplianceSeverity::High));
    assert!(severities.contains(&&ComplianceSeverity::Medium));
    assert!(severities.contains(&&ComplianceSeverity::Low));
}
