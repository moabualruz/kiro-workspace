use proptest::prelude::*;
use workspace_tools::standards::enforcer::{DefaultStandardsEnforcer, StandardsEnforcer};
use workspace_tools::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use workspace_tools::standards::enforcement_types::{
    CodeLocation, StandardViolation, ValidationResult, ViolationSeverity,
};

// Strategies for generating test data
fn arb_file_path() -> impl Strategy<Value = String> {
    r"[a-z0-9_/]+\.rs"
}

fn arb_standard_id() -> impl Strategy<Value = String> {
    r"[a-z0-9_-]+"
}

fn arb_message() -> impl Strategy<Value = String> {
    r"[a-zA-Z0-9 ]+"
}

fn create_test_violation(
    standard_id: String,
    file_path: String,
    severity: ViolationSeverity,
    message: String,
) -> StandardViolation {
    StandardViolation::new(
        standard_id,
        "Test Standard".to_string(),
        "rule-1".to_string(),
        severity,
        CodeLocation::new(file_path, 10, 5, "context".to_string()),
        message,
        "code snippet".to_string(),
    )
}

// Property 7: Critical Violation Blocking
// For any code with critical violations, the system SHALL prevent generation from completing
// and return a non-zero exit status
proptest! {
    #[test]
    fn prop_critical_violation_blocking_blocks_generation(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Generation should be blocked
        prop_assert!(!enforcement_result.allowed);
        // Should indicate blocking action
        prop_assert_eq!(
            enforcement_result.action,
            workspace_tools::standards::enforcement_types::EnforcementAction::Blocked
        );
    }
}

// Property 7: Critical Violation Blocking - Multiple critical violations block
proptest! {
    #[test]
    fn prop_critical_violation_blocking_multiple_critical_violations_block(
        standard_id_1 in arb_standard_id(),
        standard_id_2 in arb_standard_id(),
        file_path_1 in arb_file_path(),
        file_path_2 in arb_file_path(),
        message_1 in arb_message(),
        message_2 in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id_1,
            file_path_1,
            ViolationSeverity::Critical,
            message_1,
        ));
        result.add_violation(create_test_violation(
            standard_id_2,
            file_path_2,
            ViolationSeverity::Critical,
            message_2,
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Generation should be blocked
        prop_assert!(!enforcement_result.allowed);
    }
}

// Property 7: Critical Violation Blocking - Critical violation blocks even with warnings
proptest! {
    #[test]
    fn prop_critical_violation_blocking_critical_blocks_with_warnings(
        standard_id_critical in arb_standard_id(),
        standard_id_warning in arb_standard_id(),
        file_path in arb_file_path(),
        message_critical in arb_message(),
        message_warning in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block)
            .with_warning_policy(EnforcementPolicy::Warn);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id_critical,
            file_path.clone(),
            ViolationSeverity::Critical,
            message_critical,
        ));
        result.add_violation(create_test_violation(
            standard_id_warning,
            file_path,
            ViolationSeverity::Warning,
            message_warning,
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Generation should be blocked due to critical violation
        prop_assert!(!enforcement_result.allowed);
    }
}

// Property 7: Critical Violation Blocking - should_block returns true for critical
proptest! {
    #[test]
    fn prop_critical_violation_blocking_should_block_true(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        )];

        prop_assert!(enforcer.should_block(&violations));
    }
}

// Property 7: Critical Violation Blocking - Error severity also blocks
proptest! {
    #[test]
    fn prop_critical_violation_blocking_error_severity_blocks(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_error_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Error,
            message,
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Generation should be blocked
        prop_assert!(!enforcement_result.allowed);
    }
}

// Property 8: Critical Violation Error Messaging
// For any generation blocked due to critical violations, the system SHALL provide
// a clear error message indicating which violations must be resolved
proptest! {
    #[test]
    fn prop_critical_violation_error_messaging_provides_message(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id.clone(),
            file_path.clone(),
            ViolationSeverity::Critical,
            message.clone(),
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Should have a non-empty error message
        prop_assert!(!enforcement_result.message.is_empty());
        // Message should contain the violation details
        prop_assert!(enforcement_result.message.contains(&standard_id) ||
                     enforcement_result.message.contains(&file_path) ||
                     enforcement_result.message.contains(&message));
    }
}

// Property 8: Critical Violation Error Messaging - Message includes violation count
proptest! {
    #[test]
    fn prop_critical_violation_error_messaging_includes_count(
        standard_id_1 in arb_standard_id(),
        standard_id_2 in arb_standard_id(),
        file_path in arb_file_path(),
        message_1 in arb_message(),
        message_2 in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id_1,
            file_path.clone(),
            ViolationSeverity::Critical,
            message_1,
        ));
        result.add_violation(create_test_violation(
            standard_id_2,
            file_path,
            ViolationSeverity::Critical,
            message_2,
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Message should indicate there are violations
        prop_assert!(enforcement_result.message.contains("violation") ||
                     enforcement_result.message.contains("Violation"));
    }
}

// Property 8: Critical Violation Error Messaging - Message includes file location
proptest! {
    #[test]
    fn prop_critical_violation_error_messaging_includes_location(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id,
            file_path.clone(),
            ViolationSeverity::Critical,
            message,
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Message should contain file path or line information
        prop_assert!(enforcement_result.message.contains(&file_path) ||
                     enforcement_result.message.contains("File") ||
                     enforcement_result.message.contains("Line"));
    }
}

// Property 8: Critical Violation Error Messaging - Message is consistent
proptest! {
    #[test]
    fn prop_critical_violation_error_messaging_consistent(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id.clone(),
            file_path.clone(),
            ViolationSeverity::Critical,
            message.clone(),
        ));

        let enforcement_result1 = enforcer.enforce(&result).unwrap();
        
        let mut result2 = ValidationResult::new();
        result2.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        ));
        let enforcement_result2 = enforcer.enforce(&result2).unwrap();

        // Messages should be identical for the same violations
        prop_assert_eq!(enforcement_result1.message, enforcement_result2.message);
    }
}

// Property 9: Critical Violation Resolution Round-Trip
// For any code with critical violations, once all critical violations are fixed,
// the system SHALL allow generation to proceed on the next attempt
proptest! {
    #[test]
    fn prop_critical_violation_resolution_roundtrip_allows_after_fix(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        // First validation: with critical violation
        let mut result_with_violation = ValidationResult::new();
        result_with_violation.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        ));

        let enforcement_result_blocked = enforcer.enforce(&result_with_violation).unwrap();
        prop_assert!(!enforcement_result_blocked.allowed);

        // Second validation: after fix (no violations)
        let result_fixed = ValidationResult::new();
        let enforcement_result_allowed = enforcer.enforce(&result_fixed).unwrap();

        // Should now be allowed
        prop_assert!(enforcement_result_allowed.allowed);
    }
}

// Property 9: Critical Violation Resolution Round-Trip - No config changes needed
proptest! {
    #[test]
    fn prop_critical_violation_resolution_roundtrip_no_config_changes(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        // First validation: with critical violation
        let mut result_with_violation = ValidationResult::new();
        result_with_violation.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        ));

        let enforcement_result_blocked = enforcer.enforce(&result_with_violation).unwrap();
        prop_assert!(!enforcement_result_blocked.allowed);

        // Second validation: after fix (no violations)
        // Using the same enforcer and config
        let result_fixed = ValidationResult::new();
        let enforcement_result_allowed = enforcer.enforce(&result_fixed).unwrap();

        // Should be allowed without any config changes
        prop_assert!(enforcement_result_allowed.allowed);
    }
}

// Property 9: Critical Violation Resolution Round-Trip - Partial fix still blocks
proptest! {
    #[test]
    fn prop_critical_violation_resolution_roundtrip_partial_fix_blocks(
        standard_id_1 in arb_standard_id(),
        standard_id_2 in arb_standard_id(),
        file_path in arb_file_path(),
        message_1 in arb_message(),
        message_2 in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        // First validation: with two critical violations
        let mut result_with_violations = ValidationResult::new();
        result_with_violations.add_violation(create_test_violation(
            standard_id_1.clone(),
            file_path.clone(),
            ViolationSeverity::Critical,
            message_1.clone(),
        ));
        result_with_violations.add_violation(create_test_violation(
            standard_id_2,
            file_path.clone(),
            ViolationSeverity::Critical,
            message_2,
        ));

        let enforcement_result_blocked = enforcer.enforce(&result_with_violations).unwrap();
        prop_assert!(!enforcement_result_blocked.allowed);

        // Second validation: after partial fix (one violation remains)
        let mut result_partial_fix = ValidationResult::new();
        result_partial_fix.add_violation(create_test_violation(
            standard_id_1,
            file_path,
            ViolationSeverity::Critical,
            message_1,
        ));

        let enforcement_result_still_blocked = enforcer.enforce(&result_partial_fix).unwrap();

        // Should still be blocked
        prop_assert!(!enforcement_result_still_blocked.allowed);
    }
}

// Property 9: Critical Violation Resolution Round-Trip - Non-critical violations don't block
proptest! {
    #[test]
    fn prop_critical_violation_resolution_roundtrip_non_critical_allows(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block)
            .with_warning_policy(EnforcementPolicy::Warn);
        let enforcer = DefaultStandardsEnforcer::new(config);

        // Validation: with only warning violations
        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Warning,
            message,
        ));

        let enforcement_result = enforcer.enforce(&result).unwrap();

        // Should be allowed (warnings don't block)
        prop_assert!(enforcement_result.allowed);
    }
}

// Property 9: Critical Violation Resolution Round-Trip - Consistency across attempts
proptest! {
    #[test]
    fn prop_critical_violation_resolution_roundtrip_consistent(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        // First attempt: with violation
        let mut result_with_violation = ValidationResult::new();
        result_with_violation.add_violation(create_test_violation(
            standard_id.clone(),
            file_path.clone(),
            ViolationSeverity::Critical,
            message.clone(),
        ));

        let enforcement_result_1 = enforcer.enforce(&result_with_violation).unwrap();

        // Second attempt: same violation
        let mut result_with_violation_2 = ValidationResult::new();
        result_with_violation_2.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        ));

        let enforcement_result_2 = enforcer.enforce(&result_with_violation_2).unwrap();

        // Both should be blocked consistently
        prop_assert_eq!(enforcement_result_1.allowed, enforcement_result_2.allowed);
        prop_assert!(!enforcement_result_1.allowed);
        prop_assert!(!enforcement_result_2.allowed);
    }
}
