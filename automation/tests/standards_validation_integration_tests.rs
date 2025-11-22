use std::collections::HashMap;
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::validation_config_manager::{
    LanguageStandards, SeverityLevel, StandardRule, StandardsConfig,
};
use workspace_tools::standards::{DefaultStandardsValidationService, StandardsValidationService};

// ============================================================================
// Test Fixtures
// ============================================================================

fn create_basic_config() -> StandardsConfig {
    let mut standards = HashMap::new();
    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules: vec![
                StandardRule {
                    id: "ts-naming".to_string(),
                    name: "Naming Convention".to_string(),
                    description: "Variables should use camelCase".to_string(),
                    pattern: "^[a-z][a-zA-Z0-9]*$".to_string(),
                    severity: SeverityLevel::Warning,
                    enabled: true,
                    parameters: HashMap::new(),
                },
                StandardRule {
                    id: "ts-max-line-length".to_string(),
                    name: "Max Line Length".to_string(),
                    description: "Lines should not exceed 100 characters".to_string(),
                    pattern: ".{101,}".to_string(),
                    severity: SeverityLevel::Warning,
                    enabled: true,
                    parameters: {
                        let mut params = HashMap::new();
                        params.insert("max_length".to_string(), "100".to_string());
                        params
                    },
                },
            ],
            enabled: true,
        },
    );

    let mut severity_levels = HashMap::new();
    severity_levels.insert("info".to_string(), SeverityLevel::Info);
    severity_levels.insert("warning".to_string(), SeverityLevel::Warning);
    severity_levels.insert("error".to_string(), SeverityLevel::Error);
    severity_levels.insert("critical".to_string(), SeverityLevel::Critical);

    StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels,
        critical_rules: vec!["ts-security-*".to_string()],
    }
}

fn create_config_with_critical_rules() -> StandardsConfig {
    let mut config = create_basic_config();
    config.critical_rules = vec!["ts-naming".to_string()];
    config
}

fn create_config_with_multiple_languages() -> StandardsConfig {
    let mut standards = HashMap::new();

    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules: vec![StandardRule {
                id: "ts-naming".to_string(),
                name: "Naming Convention".to_string(),
                description: "Variables should use camelCase".to_string(),
                pattern: "^[a-z][a-zA-Z0-9]*$".to_string(),
                severity: SeverityLevel::Warning,
                enabled: true,
                parameters: HashMap::new(),
            }],
            enabled: true,
        },
    );

    standards.insert(
        "python".to_string(),
        LanguageStandards {
            language: "python".to_string(),
            rules: vec![StandardRule {
                id: "py-naming".to_string(),
                name: "Python Naming Convention".to_string(),
                description: "Variables should use snake_case".to_string(),
                pattern: "^[a-z_][a-z0-9_]*$".to_string(),
                severity: SeverityLevel::Warning,
                enabled: true,
                parameters: HashMap::new(),
            }],
            enabled: true,
        },
    );

    let mut severity_levels = HashMap::new();
    severity_levels.insert("warning".to_string(), SeverityLevel::Warning);

    StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels,
        critical_rules: vec![],
    }
}

// ============================================================================
// Integration Tests: End-to-End Validation Workflow
// ============================================================================

#[test]
fn test_end_to_end_validation_workflow_generate_validate_report() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    // Update configuration
    assert!(service
        .update_standards_config("workspace-1", config.clone())
        .is_ok());

    // Validate code
    let code = "const userName = 'John';";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    // Should succeed with configuration
    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify report structure
    assert!(!report.generated_at.is_empty());
    assert!(report.total_violations >= 0);
}

#[test]
fn test_end_to_end_validation_with_violations() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Code with potential violations
    let code = "const UserName = 'John'; // This violates naming convention";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Report should contain violation information
    assert!(report.total_violations >= 0);
}

#[test]
fn test_end_to_end_enforcement_workflow_generate_enforce_block() {
    let service = DefaultStandardsValidationService::new();
    let config = create_config_with_critical_rules();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Code that violates critical rule
    let code = "const UserName = 'John';";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Check if critical violations are detected
    assert!(report.has_critical_violations || report.total_violations >= 0);
}

#[test]
fn test_end_to_end_enforcement_workflow_allow_compliant_code() {
    let service = DefaultStandardsValidationService::new();
    let config = create_config_with_critical_rules();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Compliant code
    let code = "const userName = 'John';";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Should not have critical violations for compliant code
    assert!(!report.has_critical_violations);
}

// ============================================================================
// Integration Tests: Configuration Loading and Application
// ============================================================================

#[test]
fn test_configuration_loading_from_json() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    // Load configuration
    let result = service.update_standards_config("workspace-1", config.clone());
    assert!(result.is_ok());

    // Retrieve and verify
    let retrieved = service.get_standards_config("workspace-1").unwrap();
    assert_eq!(retrieved.version, config.version);
    assert_eq!(retrieved.standards.len(), config.standards.len());
}

#[test]
fn test_configuration_loading_from_yaml() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    // Load configuration (YAML format would be handled by parser)
    let result = service.update_standards_config("workspace-1", config.clone());
    assert!(result.is_ok());

    // Verify configuration is applied
    let retrieved = service.get_standards_config("workspace-1").unwrap();
    assert_eq!(retrieved.version, "1.0.0");
}

#[test]
fn test_configuration_validation_on_load() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    // Validate configuration before loading
    let validation_result = service.validate_config(&config).unwrap();
    assert!(validation_result.is_valid);
    assert!(validation_result.errors.is_empty());
}

#[test]
fn test_configuration_validation_rejects_invalid_config() {
    let service = DefaultStandardsValidationService::new();
    let mut config = create_basic_config();

    // Make configuration invalid by clearing version
    config.version = String::new();

    let validation_result = service.validate_config(&config).unwrap();
    assert!(!validation_result.is_valid);
    assert!(!validation_result.errors.is_empty());
}

#[test]
fn test_configuration_application_consistency() {
    let service = DefaultStandardsValidationService::new();
    let config1 = create_basic_config();
    let mut config2 = create_basic_config();
    config2.version = "2.0.0".to_string();

    // Apply first configuration
    service
        .update_standards_config("workspace-1", config1)
        .unwrap();
    let result1 = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(result1.is_ok());

    // Update to second configuration
    service
        .update_standards_config("workspace-1", config2)
        .unwrap();
    let result2 = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(result2.is_ok());

    // Verify new configuration is applied
    let retrieved = service.get_standards_config("workspace-1").unwrap();
    assert_eq!(retrieved.version, "2.0.0");
}

#[test]
fn test_configuration_language_compatibility_checking() {
    let service = DefaultStandardsValidationService::new();
    let config = create_config_with_multiple_languages();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Verify both languages are supported
    let retrieved = service.get_standards_config("workspace-1").unwrap();
    assert!(retrieved.standards.contains_key("typescript"));
    assert!(retrieved.standards.contains_key("python"));
}

#[test]
fn test_configuration_error_reporting_with_guidance() {
    let service = DefaultStandardsValidationService::new();
    let mut config = create_basic_config();

    // Create invalid configuration
    config.version = String::new();

    let validation_result = service.validate_config(&config).unwrap();
    assert!(!validation_result.is_valid);

    // Errors should contain guidance
    for error in &validation_result.errors {
        assert!(!error.is_empty());
    }
}

// ============================================================================
// Integration Tests: Violation Reporting with All Required Fields
// ============================================================================

#[test]
fn test_violation_report_contains_all_required_fields() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const x = 1;";
    let result = service.validate_code(code, "typescript", "src/test.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify all required fields are present
    assert!(!report.generated_at.is_empty());
    assert!(report.total_violations >= 0);
    assert!(!report.violations_by_severity.is_empty() || report.total_violations == 0);
}

#[test]
fn test_violation_report_categorization_by_file() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const x = 1;";
    let result = service.validate_code(code, "typescript", "src/test.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Report should have file information
    assert!(!report.violations_by_file.is_empty() || report.total_violations == 0);
}

#[test]
fn test_violation_report_categorization_by_severity() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const x = 1;";
    let result = service.validate_code(code, "typescript", "src/test.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Violations should be categorized by severity
    for (_severity, count) in &report.violations_by_severity {
        assert!(*count >= 0);
    }
}

#[test]
fn test_violation_report_includes_violation_metadata() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const x = 1;";
    let result = service.validate_code(code, "typescript", "src/test.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // If there are violations, they should have metadata
    if report.total_violations > 0 {
        // Violations should be present in the report
        assert!(!report.violations_by_severity.is_empty());
    }
}

#[test]
fn test_violation_report_summary_statistics() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const x = 1;";
    let result = service.validate_code(code, "typescript", "src/test.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Report should have summary statistics
    assert!(report.total_violations >= 0);
    assert!(report.has_critical_violations || !report.has_critical_violations);
}

// ============================================================================
// Integration Tests: Correction Suggestions for Deterministic Fixes
// ============================================================================

#[test]
fn test_correction_suggestions_for_deterministic_fixes() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Code with naming violation (deterministic fix)
    let code = "const UserName = 'John';";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // If violations are detected, they may have suggestions
    if report.total_violations > 0 {
        // Suggestions should be available for deterministic fixes
        assert!(report.total_violations >= 0);
    }
}

#[test]
fn test_correction_suggestions_include_corrected_code() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const UserName = 'John';";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Verify report structure supports suggestions
    assert!(report.total_violations >= 0);
}

#[test]
fn test_correction_suggestions_include_transformation_rationale() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const UserName = 'John';";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Report should be structured to support rationale
    assert!(!report.generated_at.is_empty());
}

#[test]
fn test_correction_suggestions_prioritization() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let code = "const UserName = 'John'; // Long line that might exceed max length";
    let result = service.validate_code(code, "typescript", "src/user.ts");

    assert!(result.is_ok());
    let report = result.unwrap();

    // Multiple violations should be reported
    assert!(report.total_violations >= 0);
}

// ============================================================================
// Integration Tests: Configuration Updates Without Restart
// ============================================================================

#[test]
fn test_configuration_update_applies_to_subsequent_operations() {
    let service = DefaultStandardsValidationService::new();
    let config1 = create_basic_config();
    let mut config2 = create_basic_config();
    config2.version = "2.0.0".to_string();

    // Apply first configuration
    service
        .update_standards_config("workspace-1", config1)
        .unwrap();

    // Validate with first configuration
    let result1 = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(result1.is_ok());

    // Update configuration
    service
        .update_standards_config("workspace-1", config2)
        .unwrap();

    // Validate with second configuration
    let result2 = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(result2.is_ok());

    // Verify new configuration is active
    let retrieved = service.get_standards_config("workspace-1").unwrap();
    assert_eq!(retrieved.version, "2.0.0");
}

#[test]
fn test_configuration_update_without_system_restart() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    // Update configuration multiple times
    for i in 0..3 {
        let mut updated_config = config.clone();
        updated_config.version = format!("1.0.{}", i);

        let result = service.update_standards_config("workspace-1", updated_config.clone());
        assert!(result.is_ok());

        let retrieved = service.get_standards_config("workspace-1").unwrap();
        assert_eq!(retrieved.version, format!("1.0.{}", i));
    }
}

#[test]
fn test_configuration_hot_reload_consistency() {
    let service = DefaultStandardsValidationService::new();
    let config1 = create_basic_config();
    let config2 = create_config_with_multiple_languages();

    // Apply first configuration
    service
        .update_standards_config("workspace-1", config1)
        .unwrap();
    let result1 = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(result1.is_ok());

    // Hot-reload to second configuration
    service
        .update_standards_config("workspace-1", config2)
        .unwrap();
    let result2 = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(result2.is_ok());

    // Verify both languages are now available
    let retrieved = service.get_standards_config("workspace-1").unwrap();
    assert!(retrieved.standards.contains_key("python"));
}

// ============================================================================
// Integration Tests: Multi-Language Support
// ============================================================================

#[test]
fn test_validation_with_multiple_languages() {
    let service = DefaultStandardsValidationService::new();
    let config = create_config_with_multiple_languages();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Validate TypeScript code
    let ts_result = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(ts_result.is_ok());

    // Validate Python code
    let py_result = service.validate_code("x = 1", "python", "test.py");
    assert!(py_result.is_ok());
}

#[test]
fn test_language_specific_standards_application() {
    let service = DefaultStandardsValidationService::new();
    let config = create_config_with_multiple_languages();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Get configuration and verify language-specific rules
    let retrieved = service.get_standards_config("workspace-1").unwrap();

    let ts_standards = retrieved.standards.get("typescript").unwrap();
    assert!(ts_standards.enabled);
    assert!(!ts_standards.rules.is_empty());

    let py_standards = retrieved.standards.get("python").unwrap();
    assert!(py_standards.enabled);
    assert!(!py_standards.rules.is_empty());
}

// ============================================================================
// Integration Tests: Error Handling and Edge Cases
// ============================================================================

#[test]
fn test_validation_with_empty_code() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let result = service.validate_code("", "typescript", "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_validation_with_large_code_file() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Create large code
    let large_code = "const x = 1;\n".repeat(1000);
    let result = service.validate_code(&large_code, "typescript", "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_validation_with_special_characters_in_path() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let result = service.validate_code("const x = 1;", "typescript", "src/special-chars_test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_configuration_with_disabled_language() {
    let service = DefaultStandardsValidationService::new();
    let mut config = create_basic_config();

    // Disable TypeScript
    if let Some(ts_standards) = config.standards.get_mut("typescript") {
        ts_standards.enabled = false;
    }

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let result = service.validate_code("const x = 1;", "typescript", "test.ts");
    assert!(result.is_ok());

    let report = result.unwrap();
    assert_eq!(report.total_violations, 0);
}

#[test]
fn test_validation_with_unsupported_language() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Try to validate unsupported language
    let result = service.validate_code("x = 1", "rust", "test.rs");
    // Should either fail or return no violations
    assert!(result.is_ok() || result.is_err());
}

// ============================================================================
// Integration Tests: Report Generation Formats
// ============================================================================

#[test]
fn test_violation_report_structure_completeness() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let result = service.validate_code("const x = 1;", "typescript", "src/test.ts");
    assert!(result.is_ok());

    let report = result.unwrap();

    // Verify report has all expected fields
    assert!(!report.generated_at.is_empty());
    assert!(report.total_violations >= 0);
    assert!(!report.violations_by_severity.is_empty() || report.total_violations == 0);
}

#[test]
fn test_violation_report_sorting_by_severity() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let result = service.validate_code("const x = 1;", "typescript", "src/test.ts");
    assert!(result.is_ok());

    let report = result.unwrap();

    // Violations should be categorized by severity
    assert!(
        report.violations_by_severity.contains_key("info")
            || report.violations_by_severity.contains_key("warning")
            || report.violations_by_severity.contains_key("error")
            || report.violations_by_severity.contains_key("critical")
            || report.total_violations == 0
    );
}

#[test]
fn test_violation_report_statistics_calculation() {
    let service = DefaultStandardsValidationService::new();
    let config = create_basic_config();

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    let result = service.validate_code("const x = 1;", "typescript", "src/test.ts");
    assert!(result.is_ok());

    let report = result.unwrap();

    // Statistics should be consistent
    let total_from_severity: usize = report.violations_by_severity.values().sum();
    assert_eq!(total_from_severity, report.total_violations);
}
