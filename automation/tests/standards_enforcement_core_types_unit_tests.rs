use workspace_tools::standards::enforcement_config::EnforcementConfig;
use workspace_tools::standards::enforcement_config::EnforcementPolicy;
use workspace_tools::standards::enforcement_types::CodeLocation;
use workspace_tools::standards::{
    AuditEventType, AuditLogEntry, EnforcementAction, EnforcementResult, StandardViolation,
    ValidationResult, ViolationSeverity,
};

#[test]
fn test_violation_severity_creation() {
    assert_eq!(ViolationSeverity::Info.to_string(), "info");
    assert_eq!(ViolationSeverity::Warning.to_string(), "warning");
    assert_eq!(ViolationSeverity::Error.to_string(), "error");
    assert_eq!(ViolationSeverity::Critical.to_string(), "critical");
}

#[test]
fn test_violation_severity_blocks_generation() {
    assert!(!ViolationSeverity::Info.blocks_generation());
    assert!(!ViolationSeverity::Warning.blocks_generation());
    assert!(ViolationSeverity::Error.blocks_generation());
    assert!(ViolationSeverity::Critical.blocks_generation());
}

#[test]
fn test_violation_severity_ordering() {
    assert!(ViolationSeverity::Info < ViolationSeverity::Warning);
    assert!(ViolationSeverity::Warning < ViolationSeverity::Error);
    assert!(ViolationSeverity::Error < ViolationSeverity::Critical);
}

#[test]
fn test_code_location_creation() {
    let location = CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string());

    assert_eq!(location.file, "src/main.rs");
    assert_eq!(location.line, 42);
    assert_eq!(location.column, 10);
    assert_eq!(location.context, "let x = 5;");
}

#[test]
fn test_standard_violation_creation() {
    let location = CodeLocation::new(
        "src/services/user.service.ts".to_string(),
        42,
        10,
        "let UserName = 'John';".to_string(),
    );

    let violation = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Warning,
        location,
        "Variable names must use camelCase".to_string(),
        "let UserName = 'John';".to_string(),
    );

    assert_eq!(violation.standard_id, "naming");
    assert_eq!(violation.standard_name, "Naming Conventions");
    assert_eq!(violation.rule_id, "camel-case");
    assert_eq!(violation.severity, ViolationSeverity::Warning);
    assert_eq!(violation.message, "Variable names must use camelCase");
    assert_eq!(violation.remediation_suggestion, None);
}

#[test]
fn test_standard_violation_with_remediation() {
    let location = CodeLocation::new(
        "src/services/user.service.ts".to_string(),
        42,
        10,
        "let UserName = 'John';".to_string(),
    );

    let violation = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Warning,
        location,
        "Variable names must use camelCase".to_string(),
        "let UserName = 'John';".to_string(),
    )
    .with_remediation("Rename to userName".to_string());

    assert_eq!(
        violation.remediation_suggestion,
        Some("Rename to userName".to_string())
    );
}

#[test]
fn test_validation_result_empty() {
    let result = ValidationResult::new();

    assert!(result.is_valid());
    assert!(!result.has_blocking_violations());
    assert!(!result.has_critical);
    assert!(!result.has_errors);
    assert!(!result.has_warnings);
    assert_eq!(result.total_violations, 0);
    assert_eq!(result.violations.len(), 0);
}

#[test]
fn test_validation_result_add_critical_violation() {
    let mut result = ValidationResult::new();

    let location = CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string());

    let violation = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Critical,
        location,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    result.add_violation(violation);

    assert!(!result.is_valid());
    assert!(result.has_blocking_violations());
    assert!(result.has_critical);
    assert!(!result.has_errors);
    assert!(!result.has_warnings);
    assert_eq!(result.total_violations, 1);
}

#[test]
fn test_validation_result_add_multiple_violations() {
    let mut result = ValidationResult::new();

    let location1 = CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string());

    let violation1 = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Critical,
        location1,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    let location2 = CodeLocation::new(
        "src/main.rs".to_string(),
        50,
        5,
        "const MAX_SIZE = 100;".to_string(),
    );

    let violation2 = StandardViolation::new(
        "formatting".to_string(),
        "Code Formatting".to_string(),
        "line-length".to_string(),
        ViolationSeverity::Warning,
        location2,
        "Line exceeds maximum length".to_string(),
        "const MAX_SIZE = 100;".to_string(),
    );

    result.add_violation(violation1);
    result.add_violation(violation2);

    assert!(!result.is_valid());
    assert!(result.has_blocking_violations());
    assert!(result.has_critical);
    assert!(result.has_warnings);
    assert_eq!(result.total_violations, 2);
}

#[test]
fn test_enforcement_action_display() {
    assert_eq!(EnforcementAction::Blocked.to_string(), "blocked");
    assert_eq!(EnforcementAction::Warned.to_string(), "warned");
    assert_eq!(EnforcementAction::Reported.to_string(), "reported");
    assert_eq!(EnforcementAction::AutoFixed.to_string(), "auto_fixed");
}

#[test]
fn test_enforcement_result_allowed() {
    let result = EnforcementResult::allowed("Code is compliant".to_string());

    assert!(result.allowed);
    assert_eq!(result.action, EnforcementAction::Reported);
    assert_eq!(result.message, "Code is compliant");
    assert_eq!(result.suggestions.len(), 0);
}

#[test]
fn test_enforcement_result_blocked() {
    let suggestions = vec!["Fix naming".to_string(), "Fix formatting".to_string()];
    let result = EnforcementResult::blocked("Generation blocked".to_string(), suggestions);

    assert!(!result.allowed);
    assert_eq!(result.action, EnforcementAction::Blocked);
    assert_eq!(result.message, "Generation blocked");
    assert_eq!(result.suggestions.len(), 2);
}

#[test]
fn test_enforcement_result_warned() {
    let suggestions = vec!["Consider fixing naming".to_string()];
    let result =
        EnforcementResult::warned("Generation allowed with warnings".to_string(), suggestions);

    assert!(result.allowed);
    assert_eq!(result.action, EnforcementAction::Warned);
    assert_eq!(result.message, "Generation allowed with warnings");
    assert_eq!(result.suggestions.len(), 1);
}

#[test]
fn test_enforcement_result_with_suggestion() {
    let result = EnforcementResult::blocked("Generation blocked".to_string(), vec![])
        .with_suggestion("Fix naming".to_string())
        .with_suggestion("Fix formatting".to_string());

    assert_eq!(result.suggestions.len(), 2);
    assert_eq!(result.suggestions[0], "Fix naming");
    assert_eq!(result.suggestions[1], "Fix formatting");
}

#[test]
fn test_audit_log_entry_creation() {
    let entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    );

    assert_eq!(entry.standard_id, "naming");
    assert_eq!(entry.standard_name, "Naming Conventions");
    assert_eq!(entry.workspace_id, "workspace-1");
    assert_eq!(entry.generated_file, "src/main.rs");
    assert_eq!(entry.correlation_id, "corr-123");
    assert_eq!(entry.violation_count, 0);
    assert_eq!(entry.critical_count, 0);
    assert_eq!(entry.warning_count, 0);
    assert_eq!(entry.event_type, AuditEventType::StandardsEnforced);
}

#[test]
fn test_audit_log_entry_with_violations() {
    let location = CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string());

    let violation1 = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Critical,
        location.clone(),
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    let violation2 = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Warning,
        location,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    let entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_violations(vec![violation1, violation2]);

    assert_eq!(entry.violation_count, 2);
    assert_eq!(entry.critical_count, 1);
    assert_eq!(entry.warning_count, 1);
}

#[test]
fn test_audit_log_entry_with_user() {
    let entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_user("user-123".to_string());

    assert_eq!(entry.user_id, Some("user-123".to_string()));
}

#[test]
fn test_audit_log_entry_with_project() {
    let entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_project("project-456".to_string());

    assert_eq!(entry.project_id, Some("project-456".to_string()));
}

#[test]
fn test_audit_log_entry_with_action() {
    let entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_action(EnforcementAction::Blocked);

    assert_eq!(entry.enforcement_action, EnforcementAction::Blocked);
}

#[test]
fn test_audit_log_entry_with_event_type() {
    let entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_event_type(AuditEventType::GenerationBlocked);

    assert_eq!(entry.event_type, AuditEventType::GenerationBlocked);
}

#[test]
fn test_audit_event_type_display() {
    assert_eq!(
        AuditEventType::StandardsEnforced.to_string(),
        "standards_enforced"
    );
    assert_eq!(
        AuditEventType::ViolationDetected.to_string(),
        "violation_detected"
    );
    assert_eq!(
        AuditEventType::GenerationBlocked.to_string(),
        "generation_blocked"
    );
    assert_eq!(
        AuditEventType::GenerationApproved.to_string(),
        "generation_approved"
    );
    assert_eq!(
        AuditEventType::StandardsUpdated.to_string(),
        "standards_updated"
    );
}

#[test]
fn test_enforcement_config_default() {
    let config = EnforcementConfig::default();

    assert_eq!(config.critical_violations, EnforcementPolicy::Block);
    assert_eq!(config.error_violations, EnforcementPolicy::Block);
    assert_eq!(config.warning_violations, EnforcementPolicy::Warn);
    assert_eq!(config.info_violations, EnforcementPolicy::Report);
    assert!(!config.auto_fix_enabled);
    assert!(config.audit_logging_enabled);
    assert_eq!(config.audit_retention_days, 90);
    assert!(config.include_code_snippets);
    assert_eq!(config.max_violations_per_message, 100);
}

#[test]
fn test_enforcement_config_builder() {
    let config = EnforcementConfig::new()
        .with_critical_policy(EnforcementPolicy::Warn)
        .with_error_policy(EnforcementPolicy::Report)
        .with_auto_fix(true)
        .add_auto_fix_standard("naming".to_string())
        .add_auto_fix_standard("formatting".to_string())
        .with_audit_retention(30)
        .with_code_snippets(false)
        .with_max_violations(50);

    assert_eq!(config.critical_violations, EnforcementPolicy::Warn);
    assert_eq!(config.error_violations, EnforcementPolicy::Report);
    assert!(config.auto_fix_enabled);
    assert_eq!(config.audit_retention_days, 30);
    assert!(!config.include_code_snippets);
    assert_eq!(config.max_violations_per_message, 50);
}

#[test]
fn test_enforcement_config_can_auto_fix() {
    let config = EnforcementConfig::new()
        .with_auto_fix(true)
        .add_auto_fix_standard("naming".to_string())
        .add_auto_fix_standard("formatting".to_string());

    assert!(config.can_auto_fix("naming"));
    assert!(config.can_auto_fix("formatting"));
    assert!(!config.can_auto_fix("documentation"));
}

#[test]
fn test_enforcement_config_auto_fix_disabled() {
    let config = EnforcementConfig::new().add_auto_fix_standard("naming".to_string());

    assert!(!config.can_auto_fix("naming"));
}

#[test]
fn test_enforcement_policy_display() {
    assert_eq!(EnforcementPolicy::Block.to_string(), "block");
    assert_eq!(EnforcementPolicy::Warn.to_string(), "warn");
    assert_eq!(EnforcementPolicy::Report.to_string(), "report");
}

#[test]
fn test_standard_violation_serialization() {
    let location = CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string());

    let violation = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Warning,
        location,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    )
    .with_remediation("Rename to myVar".to_string());

    let json = serde_json::to_string(&violation).expect("Failed to serialize");
    let deserialized: StandardViolation =
        serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(violation.standard_id, deserialized.standard_id);
    assert_eq!(violation.severity, deserialized.severity);
    assert_eq!(
        violation.remediation_suggestion,
        deserialized.remediation_suggestion
    );
}

#[test]
fn test_validation_result_serialization() {
    let mut result = ValidationResult::new();

    let location = CodeLocation::new("src/main.rs".to_string(), 42, 10, "let x = 5;".to_string());

    let violation = StandardViolation::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "camel-case".to_string(),
        ViolationSeverity::Critical,
        location,
        "Variable names must use camelCase".to_string(),
        "let MyVar = 5;".to_string(),
    );

    result.add_violation(violation);

    let json = serde_json::to_string(&result).expect("Failed to serialize");
    let deserialized: ValidationResult =
        serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(result.total_violations, deserialized.total_violations);
    assert_eq!(result.has_critical, deserialized.has_critical);
}

#[test]
fn test_enforcement_config_serialization() {
    let config = EnforcementConfig::new()
        .with_critical_policy(EnforcementPolicy::Warn)
        .with_auto_fix(true)
        .add_auto_fix_standard("naming".to_string());

    let json = serde_json::to_string(&config).expect("Failed to serialize");
    let deserialized: EnforcementConfig =
        serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(config.critical_violations, deserialized.critical_violations);
    assert_eq!(config.auto_fix_enabled, deserialized.auto_fix_enabled);
}

#[test]
fn test_audit_log_entry_serialization() {
    let entry = AuditLogEntry::new(
        "naming".to_string(),
        "Naming Conventions".to_string(),
        "workspace-1".to_string(),
        "src/main.rs".to_string(),
        "corr-123".to_string(),
    )
    .with_user("user-123".to_string())
    .with_action(EnforcementAction::Blocked);

    let json = serde_json::to_string(&entry).expect("Failed to serialize");
    let deserialized: AuditLogEntry = serde_json::from_str(&json).expect("Failed to deserialize");

    assert_eq!(entry.standard_id, deserialized.standard_id);
    assert_eq!(entry.user_id, deserialized.user_id);
    assert_eq!(entry.enforcement_action, deserialized.enforcement_action);
}
