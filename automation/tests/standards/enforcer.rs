#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
        message: &str,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            1,
            1,
            "test code".to_string(),
        );
        StandardViolation::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            severity,
            location,
            message.to_string(),
            "test snippet".to_string(),
        )
    }

    #[test]
    fn test_enforcer_creation() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);
        assert_eq!(enforcer.config.critical_violations, EnforcementPolicy::Block);
    }

    #[test]
    fn test_enforce_no_violations() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);
        let result = ValidationResult::new();

        let enforcement_result = enforcer.enforce(&result).unwrap();
        assert!(enforcement_result.allowed);
        assert_eq!(enforcement_result.action, EnforcementAction::Reported);
    }

    #[test]
    fn test_enforce_critical_violation_blocks() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Critical violation",
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();
        assert!(!enforcement_result.allowed);
        assert_eq!(enforcement_result.action, EnforcementAction::Blocked);
    }

    #[test]
    fn test_enforce_warning_violation_warns() {
        let config = EnforcementConfig::default()
            .with_warning_policy(EnforcementPolicy::Warn);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            "formatting",
            ViolationSeverity::Warning,
            "Warning violation",
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();
        assert!(enforcement_result.allowed);
        assert_eq!(enforcement_result.action, EnforcementAction::Warned);
    }

    #[test]
    fn test_should_block_with_critical() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Critical violation",
        )];

        assert!(enforcer.should_block(&violations));
    }

    #[test]
    fn test_should_not_block_with_warning() {
        let config = EnforcementConfig::default()
            .with_warning_policy(EnforcementPolicy::Warn);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![create_test_violation(
            "formatting",
            ViolationSeverity::Warning,
            "Warning violation",
        )];

        assert!(!enforcer.should_block(&violations));
    }

    #[test]
    fn test_generate_error_message_single_violation() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        )];

        let message = enforcer.generate_error_message(&violations);
        assert!(message.contains("Standards Enforcement Report"));
        assert!(message.contains("Critical Violations"));
        assert!(message.contains("Variable names must use camelCase"));
    }

    #[test]
    fn test_generate_error_message_multiple_violations() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![
            create_test_violation(
                "naming",
                ViolationSeverity::Critical,
                "Variable names must use camelCase",
            ),
            create_test_violation(
                "formatting",
                ViolationSeverity::Warning,
                "Line exceeds maximum length",
            ),
        ];

        let message = enforcer.generate_error_message(&violations);
        assert!(message.contains("Critical Violations (1)"));
        assert!(message.contains("Warnings (1)"));
        assert!(message.contains("Summary: 2 total violations"));
    }

    #[test]
    fn test_generate_remediation_suggestions() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut violation1 = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        );
        violation1.remediation_suggestion = Some("Rename to camelCase".to_string());

        let mut violation2 = create_test_violation(
            "formatting",
            ViolationSeverity::Warning,
            "Line exceeds maximum length",
        );
        violation2.remediation_suggestion = Some("Break line into multiple statements".to_string());

        let violations = vec![violation1, violation2];
        let suggestions = enforcer.generate_remediation_suggestions(&violations);

        assert_eq!(suggestions.len(), 2);
        assert!(suggestions.iter().any(|s| s.contains("camelCase")));
        assert!(suggestions.iter().any(|s| s.contains("Break line")));
    }

    #[test]
    fn test_generate_remediation_suggestions_deduplication() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut violation1 = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        );
        violation1.remediation_suggestion = Some("Rename to camelCase".to_string());

        let mut violation2 = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Another naming violation",
        );
        violation2.remediation_suggestion = Some("Rename to camelCase".to_string());

        let violations = vec![violation1, violation2];
        let suggestions = enforcer.generate_remediation_suggestions(&violations);

        // Should deduplicate identical suggestions
        assert_eq!(suggestions.len(), 1);
    }

    #[test]
    fn test_policy_for_severity() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block)
            .with_error_policy(EnforcementPolicy::Warn)
            .with_warning_policy(EnforcementPolicy::Report);

        let enforcer = DefaultStandardsEnforcer::new(config);

        assert_eq!(
            enforcer.get_policy_for_severity(ViolationSeverity::Critical),
            EnforcementPolicy::Block
        );
        assert_eq!(
            enforcer.get_policy_for_severity(ViolationSeverity::Error),
            EnforcementPolicy::Warn
        );
        assert_eq!(
            enforcer.get_policy_for_severity(ViolationSeverity::Warning),
            EnforcementPolicy::Report
        );
    }

    #[test]
    fn test_determine_action_blocks_on_critical() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![
            create_test_violation(
                "naming",
                ViolationSeverity::Critical,
                "Critical violation",
            ),
            create_test_violation(
                "formatting",
                ViolationSeverity::Warning,
                "Warning violation",
            ),
        ];

        let action = enforcer.determine_action(&violations);
        assert_eq!(action, EnforcementAction::Blocked);
    }

    #[test]
    fn test_determine_action_warns_on_warning() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Report)
            .with_warning_policy(EnforcementPolicy::Warn);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![create_test_violation(
            "formatting",
            ViolationSeverity::Warning,
            "Warning violation",
        )];

        let action = enforcer.determine_action(&violations);
        assert_eq!(action, EnforcementAction::Warned);
    }

    #[test]
    fn test_determine_action_reports_on_info() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Report)
            .with_warning_policy(EnforcementPolicy::Report)
            .with_info_policy(EnforcementPolicy::Report);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![create_test_violation(
            "documentation",
            ViolationSeverity::Info,
            "Info violation",
        )];

        let action = enforcer.determine_action(&violations);
        assert_eq!(action, EnforcementAction::Reported);
    }

    #[test]
    fn test_group_violations_by_standard() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2"),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3"),
        ];

        let groups = enforcer.group_violations_by_standard(&violations);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, "formatting");
        assert_eq!(groups[1].0, "naming");
    }

    #[test]
    fn test_group_violations_by_severity() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1"),
            create_test_violation("formatting", ViolationSeverity::Warning, "Violation 2"),
            create_test_violation("documentation", ViolationSeverity::Info, "Violation 3"),
        ];

        let (critical, warnings, info) = enforcer.group_violations_by_severity(&violations);
        assert_eq!(critical.len(), 1);
        assert_eq!(warnings.len(), 1);
        assert_eq!(info.len(), 1);
    }

    #[test]
    fn test_format_violation() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut violation = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Variable names must use camelCase",
        );
        violation.remediation_suggestion = Some("Rename to camelCase".to_string());

        let formatted = enforcer.format_violation(&violation, 1);
        assert!(formatted.contains("[naming]"));
        assert!(formatted.contains("Variable names must use camelCase"));
        assert!(formatted.contains("test.rs"));
        assert!(formatted.contains("Rename to camelCase"));
    }

    #[test]
    fn test_enforcement_result_structure() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Critical violation",
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();
        assert!(!enforcement_result.allowed);
        assert_eq!(enforcement_result.action, EnforcementAction::Blocked);
        assert!(!enforcement_result.message.is_empty());
    }

    #[test]
    fn test_enforce_with_exceptions_no_matcher() {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Critical violation",
        ));

        // Should fall back to regular enforcement when no matcher is configured
        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();
        assert!(!enforcement_result.allowed);
    }

    #[test]
    fn test_enforce_with_exceptions_no_violations() {
        use crate::standards::exception_management::{
            DefaultExceptionMatcher, InMemoryExceptionRegistry,
        };
        use std::sync::Arc;

        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry));
        let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

        let result = ValidationResult::new();
        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        assert!(enforcement_result.allowed);
    }

    #[test]
    fn test_enforce_with_exceptions_violation_no_exception() {
        use crate::standards::exception_management::{
            DefaultExceptionMatcher, InMemoryExceptionRegistry,
        };
        use std::sync::Arc;

        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry));
        let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Critical violation",
        ));

        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        // Should be blocked because there's no exception
        assert!(!enforcement_result.allowed);
    }

    #[test]
    fn test_enforce_with_exceptions_violation_with_exception() {
        use crate::standards::exception_management::{
            ApprovedExceptionRecord, DefaultExceptionMatcher, ExceptionDuration, ExceptionScope,
            InMemoryExceptionRegistry, ExceptionRegistry,
        };
        use std::sync::Arc;

        let config = EnforcementConfig::default();
        let registry = Arc::new(InMemoryExceptionRegistry::new());
        let matcher = Arc::new(DefaultExceptionMatcher::new(registry.clone()));
        let enforcer = DefaultStandardsEnforcer::with_exception_matcher(config, matcher);

        // Register an exception for the violation
        let exception = ApprovedExceptionRecord::new(
            "exc-1".to_string(),
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "naming".to_string(),
            "Naming Standard".to_string(),
            CodeLocation::new("test.rs".to_string(), 1, 1, "test code".to_string()),
            "This is a valid rationale".to_string(),
            ExceptionScope::SingleFile("test.rs".to_string()),
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        );
        registry.register_exception(&exception).unwrap();

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Critical violation",
        ));

        let enforcement_result = enforcer.enforce_with_exceptions(&result, "ws-1").unwrap();

        // Should be allowed because the exception applies
        assert!(enforcement_result.allowed);
    }

    #[test]
    fn test_generate_error_message_with_exceptions() {
        use crate::standards::exception_management::{
            ApprovedExceptionRecord, ExceptionDuration, ExceptionScope,
        };

        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violation = create_test_violation(
            "naming",
            ViolationSeverity::Critical,
            "Critical violation",
        );

        let exception = ApprovedExceptionRecord::new(
            "exc-1".to_string(),
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "naming".to_string(),
            "Naming Standard".to_string(),
            CodeLocation::new("test.rs".to_string(), 1, 1, "test code".to_string()),
            "This is a valid rationale".to_string(),
            ExceptionScope::SingleFile("test.rs".to_string()),
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        );

        let message = enforcer.generate_error_message_with_exceptions(
            &[],
            &[(violation, exception)],
        );

        assert!(message.contains("Violations with Active Exceptions"));
        assert!(message.contains("EXCEPTION APPLIED"));
        assert!(message.contains("admin-1"));
    }
}

