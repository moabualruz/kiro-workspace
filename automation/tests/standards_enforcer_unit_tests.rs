use workspace_tools::standards::enforcer::{DefaultStandardsEnforcer, StandardsEnforcer};
use workspace_tools::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use workspace_tools::standards::enforcement_types::{
    StandardViolation, ValidationResult, ViolationSeverity, EnforcementAction, CodeLocation,
};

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
) -> StandardViolation {
    StandardViolation::new(
        rule_id.to_string(),
        rule_name.to_string(),
        format!("rule-{}", rule_id),
        severity,
        CodeLocation::new(file.to_string(), line, column, "context".to_string()),
        format!("Violation: {}", rule_id),
        "code snippet".to_string(),
    )
}

fn create_default_config() -> EnforcementConfig {
    EnforcementConfig {
        critical_violations: EnforcementPolicy::Block,
        error_violations: EnforcementPolicy::Block,
        warning_violations: EnforcementPolicy::Warn,
        info_violations: EnforcementPolicy::Report,
        auto_fix_enabled: false,
        auto_fix_standards: Vec::new(),
        audit_logging_enabled: true,
        audit_retention_days: 90,
        include_code_snippets: true,
        max_violations_per_message: 100,
    }
}

fn create_permissive_config() -> EnforcementConfig {
    EnforcementConfig {
        critical_violations: EnforcementPolicy::Warn,
        error_violations: EnforcementPolicy::Warn,
        warning_violations: EnforcementPolicy::Report,
        info_violations: EnforcementPolicy::Report,
        auto_fix_enabled: false,
        auto_fix_standards: Vec::new(),
        audit_logging_enabled: true,
        audit_retention_days: 90,
        include_code_snippets: true,
        max_violations_per_message: 100,
    }
}

fn create_strict_config() -> EnforcementConfig {
    EnforcementConfig {
        critical_violations: EnforcementPolicy::Block,
        error_violations: EnforcementPolicy::Block,
        warning_violations: EnforcementPolicy::Block,
        info_violations: EnforcementPolicy::Warn,
        auto_fix_enabled: false,
        auto_fix_standards: Vec::new(),
        audit_logging_enabled: true,
        audit_retention_days: 90,
        include_code_snippets: true,
        max_violations_per_message: 100,
    }
}

// ============================================================================
// Enforcer Creation Tests
// ============================================================================

#[test]
fn test_enforcer_creation() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    // Should be created successfully
    let result = enforcer.enforce(&ValidationResult::new());
    assert!(result.is_ok());
}

#[test]
fn test_enforcer_with_default_config() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Warned);
}

#[test]
fn test_enforcer_with_permissive_config() {
    let config = create_permissive_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Error,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Warned);
}

#[test]
fn test_enforcer_with_strict_config() {
    let config = create_strict_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Blocked);
}

// ============================================================================
// Critical Violation Blocking Tests
// ============================================================================

#[test]
fn test_critical_violation_blocking() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-security",
        "Security Issue",
        ViolationSeverity::Critical,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Blocked);
    assert!(!enforcement.allowed);
}

#[test]
fn test_error_violation_blocking() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-syntax",
        "Syntax Error",
        ViolationSeverity::Error,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Blocked);
    assert!(!enforcement.allowed);
}

#[test]
fn test_warning_violation_not_blocking() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Warned);
    assert!(enforcement.allowed);
}

#[test]
fn test_info_violation_not_blocking() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-info",
        "Info Message",
        ViolationSeverity::Info,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Reported);
    assert!(enforcement.allowed);
}

#[test]
fn test_multiple_violations_with_critical() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    ));
    result.add_violation(create_test_violation(
        "ts-security",
        "Security Issue",
        ViolationSeverity::Critical,
        "test.ts",
        2,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Blocked);
    assert!(!enforcement.allowed);
}

// ============================================================================
// Error Message Generation Tests
// ============================================================================

#[test]
fn test_error_message_generation_for_critical() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-security",
        "Security Issue",
        ViolationSeverity::Critical,
        "test.ts",
        1,
        1,
    )];

    let message = enforcer.generate_error_message(&violations);
    assert!(!message.is_empty());
    assert!(message.contains("Critical") || message.contains("critical") || message.contains("Security"));
}

#[test]
fn test_error_message_generation_for_multiple_violations() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![
        create_test_violation(
            "ts-naming",
            "Naming Convention",
            ViolationSeverity::Warning,
            "test.ts",
            1,
            1,
        ),
        create_test_violation(
            "ts-security",
            "Security Issue",
            ViolationSeverity::Critical,
            "test.ts",
            2,
            1,
        ),
    ];

    let message = enforcer.generate_error_message(&violations);
    assert!(!message.is_empty());
    assert!(message.len() > 10);
}

#[test]
fn test_error_message_includes_file_information() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "src/user.ts",
        10,
        5,
    )];

    let message = enforcer.generate_error_message(&violations);
    assert!(message.contains("user.ts") || message.contains("src/user.ts"));
}

#[test]
fn test_error_message_includes_line_information() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        42,
        5,
    )];

    let message = enforcer.generate_error_message(&violations);
    assert!(message.contains("42") || message.contains("line"));
}

#[test]
fn test_error_message_includes_rule_information() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    )];

    let message = enforcer.generate_error_message(&violations);
    assert!(message.contains("Naming Convention") || message.contains("ts-naming"));
}

// ============================================================================
// Non-Zero Exit Status Tests
// ============================================================================

#[test]
fn test_non_zero_exit_status_on_critical_violation() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-security",
        "Security Issue",
        ViolationSeverity::Critical,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert!(!enforcement.allowed);
    assert_eq!(enforcement.action, EnforcementAction::Blocked);
}

#[test]
fn test_zero_exit_status_on_no_violations() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let result = ValidationResult::new();

    let enforcement = enforcer.enforce(&result).unwrap();
    assert!(enforcement.allowed);
    assert_eq!(enforcement.action, EnforcementAction::Reported);
}

#[test]
fn test_zero_exit_status_on_warning_only() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert!(enforcement.allowed);
    assert_eq!(enforcement.action, EnforcementAction::Warned);
}

// ============================================================================
// Should Block Tests
// ============================================================================

#[test]
fn test_should_block_on_critical() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-security",
        "Security Issue",
        ViolationSeverity::Critical,
        "test.ts",
        1,
        1,
    )];

    assert!(enforcer.should_block(&violations));
}

#[test]
fn test_should_block_on_error() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-syntax",
        "Syntax Error",
        ViolationSeverity::Error,
        "test.ts",
        1,
        1,
    )];

    assert!(enforcer.should_block(&violations));
}

#[test]
fn test_should_not_block_on_warning() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    )];

    assert!(!enforcer.should_block(&violations));
}

#[test]
fn test_should_not_block_on_info() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-info",
        "Info Message",
        ViolationSeverity::Info,
        "test.ts",
        1,
        1,
    )];

    assert!(!enforcer.should_block(&violations));
}

#[test]
fn test_should_block_on_empty_violations() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![];

    assert!(!enforcer.should_block(&violations));
}

// ============================================================================
// Remediation Suggestions Tests
// ============================================================================

#[test]
fn test_remediation_suggestions_generation() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    ).with_remediation("Use camelCase for variable names".to_string())];

    let suggestions = enforcer.generate_remediation_suggestions(&violations);
    assert!(!suggestions.is_empty());
}

#[test]
fn test_remediation_suggestions_for_multiple_violations() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![
        create_test_violation(
            "ts-naming",
            "Naming Convention",
            ViolationSeverity::Warning,
            "test.ts",
            1,
            1,
        ).with_remediation("Use camelCase for variable names".to_string()),
        create_test_violation(
            "ts-security",
            "Security Issue",
            ViolationSeverity::Critical,
            "test.ts",
            2,
            1,
        ).with_remediation("Remove hardcoded credentials".to_string()),
    ];

    let suggestions = enforcer.generate_remediation_suggestions(&violations);
    assert!(suggestions.len() >= violations.len());
}

#[test]
fn test_remediation_suggestions_are_actionable() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    )];

    let suggestions = enforcer.generate_remediation_suggestions(&violations);
    for suggestion in suggestions {
        assert!(!suggestion.is_empty());
        assert!(suggestion.len() > 5);
    }
}

// ============================================================================
// Edge Case Tests
// ============================================================================

#[test]
fn test_enforcer_with_empty_violations() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let result = ValidationResult::new();

    let enforcement = enforcer.enforce(&result).unwrap();
    assert!(enforcement.allowed);
}

#[test]
fn test_enforcer_with_many_violations() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    for i in 0..100 {
        result.add_violation(create_test_violation(
            &format!("rule-{}", i),
            &format!("Rule {}", i),
            if i % 2 == 0 { ViolationSeverity::Warning } else { ViolationSeverity::Error },
            "test.ts",
            i,
            1,
        ));
    }

    let enforcement = enforcer.enforce(&result).unwrap();
    assert!(!enforcement.allowed);
}

#[test]
fn test_enforcer_with_special_characters_in_message() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "Naming Convention: <special> & \"quoted\"",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    )];

    let message = enforcer.generate_error_message(&violations);
    assert!(!message.is_empty());
}

#[test]
fn test_enforcer_with_unicode_in_message() {
    let config = create_default_config();
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let violations = vec![create_test_violation(
        "ts-naming",
        "命名约定",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    )];

    let message = enforcer.generate_error_message(&violations);
    assert!(!message.is_empty());
}

// ============================================================================
// Policy Application Tests
// ============================================================================

#[test]
fn test_policy_application_critical_block() {
    let config = EnforcementConfig {
        critical_violations: EnforcementPolicy::Block,
        error_violations: EnforcementPolicy::Report,
        warning_violations: EnforcementPolicy::Report,
        info_violations: EnforcementPolicy::Report,
        auto_fix_enabled: false,
        auto_fix_standards: Vec::new(),
        audit_logging_enabled: true,
        audit_retention_days: 90,
        include_code_snippets: true,
        max_violations_per_message: 100,
    };
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-security",
        "Security Issue",
        ViolationSeverity::Critical,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Blocked);
}

#[test]
fn test_policy_application_error_warn() {
    let config = EnforcementConfig {
        critical_violations: EnforcementPolicy::Report,
        error_violations: EnforcementPolicy::Warn,
        warning_violations: EnforcementPolicy::Report,
        info_violations: EnforcementPolicy::Report,
        auto_fix_enabled: false,
        auto_fix_standards: Vec::new(),
        audit_logging_enabled: true,
        audit_retention_days: 90,
        include_code_snippets: true,
        max_violations_per_message: 100,
    };
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-syntax",
        "Syntax Error",
        ViolationSeverity::Error,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Warned);
}

#[test]
fn test_policy_application_warning_report() {
    let config = EnforcementConfig {
        critical_violations: EnforcementPolicy::Report,
        error_violations: EnforcementPolicy::Report,
        warning_violations: EnforcementPolicy::Report,
        info_violations: EnforcementPolicy::Report,
        auto_fix_enabled: false,
        auto_fix_standards: Vec::new(),
        audit_logging_enabled: true,
        audit_retention_days: 90,
        include_code_snippets: true,
        max_violations_per_message: 100,
    };
    let enforcer = DefaultStandardsEnforcer::new(config);
    
    let mut result = ValidationResult::new();
    result.add_violation(create_test_violation(
        "ts-naming",
        "Naming Convention",
        ViolationSeverity::Warning,
        "test.ts",
        1,
        1,
    ));

    let enforcement = enforcer.enforce(&result).unwrap();
    assert_eq!(enforcement.action, EnforcementAction::Reported);
}
