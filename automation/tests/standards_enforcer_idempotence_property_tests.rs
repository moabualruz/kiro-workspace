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

fn arb_violation_severity() -> impl Strategy<Value = ViolationSeverity> {
    prop_oneof![
        Just(ViolationSeverity::Critical),
        Just(ViolationSeverity::Error),
        Just(ViolationSeverity::Warning),
        Just(ViolationSeverity::Info),
    ]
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

// Property 2: Enforcement Idempotence
// For any validation result and enforcement configuration, enforcing twice should produce the same result
// This ensures that enforcement decisions are deterministic and consistent
//
// **Feature: standards-enforcement, Property 2: Enforcement Idempotence**
// **Validates: Requirements REQ-F4-2-1.1**
proptest! {
    #[test]
    fn prop_enforcement_idempotence_no_violations(
        critical_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        error_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        warning_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        info_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(critical_policy)
            .with_error_policy(error_policy)
            .with_warning_policy(warning_policy)
            .with_info_policy(info_policy);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let result = ValidationResult::new();

        // Enforce twice
        let enforcement_result_1 = enforcer.enforce(&result).unwrap();
        let enforcement_result_2 = enforcer.enforce(&result).unwrap();

        // Results should be identical
        prop_assert_eq!(enforcement_result_1.allowed, enforcement_result_2.allowed);
        prop_assert_eq!(enforcement_result_1.action, enforcement_result_2.action);
        prop_assert_eq!(enforcement_result_1.message, enforcement_result_2.message);
        prop_assert_eq!(enforcement_result_1.suggestions.len(), enforcement_result_2.suggestions.len());
    }
}

// Property 2: Enforcement Idempotence - Single violation
proptest! {
    #[test]
    fn prop_enforcement_idempotence_single_violation(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        severity in arb_violation_severity(),
        message in arb_message(),
        critical_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(critical_policy);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id,
            file_path,
            severity,
            message,
        ));

        // Enforce twice
        let enforcement_result_1 = enforcer.enforce(&result).unwrap();
        let enforcement_result_2 = enforcer.enforce(&result).unwrap();

        // Results should be identical
        prop_assert_eq!(enforcement_result_1.allowed, enforcement_result_2.allowed);
        prop_assert_eq!(enforcement_result_1.action, enforcement_result_2.action);
        prop_assert_eq!(enforcement_result_1.message, enforcement_result_2.message);
        prop_assert_eq!(enforcement_result_1.suggestions.len(), enforcement_result_2.suggestions.len());
    }
}

// Property 2: Enforcement Idempotence - Multiple violations
proptest! {
    #[test]
    fn prop_enforcement_idempotence_multiple_violations(
        violations in prop::collection::vec(
            (
                arb_standard_id(),
                arb_file_path(),
                arb_violation_severity(),
                arb_message(),
            ),
            1..10
        ),
        critical_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        error_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        warning_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(critical_policy)
            .with_error_policy(error_policy)
            .with_warning_policy(warning_policy);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        for (standard_id, file_path, severity, message) in violations {
            result.add_violation(create_test_violation(
                standard_id,
                file_path,
                severity,
                message,
            ));
        }

        // Enforce twice
        let enforcement_result_1 = enforcer.enforce(&result).unwrap();
        let enforcement_result_2 = enforcer.enforce(&result).unwrap();

        // Results should be identical
        prop_assert_eq!(enforcement_result_1.allowed, enforcement_result_2.allowed);
        prop_assert_eq!(enforcement_result_1.action, enforcement_result_2.action);
        prop_assert_eq!(enforcement_result_1.message, enforcement_result_2.message);
        prop_assert_eq!(enforcement_result_1.suggestions.len(), enforcement_result_2.suggestions.len());
    }
}

// Property 2: Enforcement Idempotence - Blocking decision consistency
proptest! {
    #[test]
    fn prop_enforcement_idempotence_blocking_consistency(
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

        // Enforce twice
        let enforcement_result_1 = enforcer.enforce(&result).unwrap();
        let enforcement_result_2 = enforcer.enforce(&result).unwrap();

        // Both should block
        prop_assert!(!enforcement_result_1.allowed);
        prop_assert!(!enforcement_result_2.allowed);
        
        // Blocking action should be consistent
        prop_assert_eq!(
            enforcement_result_1.action,
            workspace_tools::standards::enforcement_types::EnforcementAction::Blocked
        );
        prop_assert_eq!(
            enforcement_result_2.action,
            workspace_tools::standards::enforcement_types::EnforcementAction::Blocked
        );
    }
}

// Property 2: Enforcement Idempotence - Warning decision consistency
proptest! {
    #[test]
    fn prop_enforcement_idempotence_warning_consistency(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Report)
            .with_warning_policy(EnforcementPolicy::Warn);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Warning,
            message,
        ));

        // Enforce twice
        let enforcement_result_1 = enforcer.enforce(&result).unwrap();
        let enforcement_result_2 = enforcer.enforce(&result).unwrap();

        // Both should warn
        prop_assert!(enforcement_result_1.allowed);
        prop_assert!(enforcement_result_2.allowed);
        
        // Warning action should be consistent
        prop_assert_eq!(
            enforcement_result_1.action,
            workspace_tools::standards::enforcement_types::EnforcementAction::Warned
        );
        prop_assert_eq!(
            enforcement_result_2.action,
            workspace_tools::standards::enforcement_types::EnforcementAction::Warned
        );
    }
}

// Property 2: Enforcement Idempotence - Remediation suggestions consistency
proptest! {
    #[test]
    fn prop_enforcement_idempotence_suggestions_consistency(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        let mut violation = create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        );
        violation.remediation_suggestion = Some("Fix this issue".to_string());
        result.add_violation(violation);

        // Enforce twice
        let enforcement_result_1 = enforcer.enforce(&result).unwrap();
        let enforcement_result_2 = enforcer.enforce(&result).unwrap();

        // Suggestions should be identical
        prop_assert_eq!(enforcement_result_1.suggestions.len(), enforcement_result_2.suggestions.len());
        for (sugg1, sugg2) in enforcement_result_1.suggestions.iter().zip(enforcement_result_2.suggestions.iter()) {
            prop_assert_eq!(sugg1, sugg2);
        }
    }
}

// Property 2: Enforcement Idempotence - should_block consistency
proptest! {
    #[test]
    fn prop_enforcement_idempotence_should_block_consistency(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        severity in arb_violation_severity(),
        message in arb_message(),
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let violations = vec![create_test_violation(
            standard_id,
            file_path,
            severity,
            message,
        )];

        // Check should_block twice
        let should_block_1 = enforcer.should_block(&violations);
        let should_block_2 = enforcer.should_block(&violations);

        // Results should be identical
        prop_assert_eq!(should_block_1, should_block_2);
    }
}

// Property 2: Enforcement Idempotence - Error message consistency
proptest! {
    #[test]
    fn prop_enforcement_idempotence_error_message_consistency(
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

        // Generate error message twice
        let error_msg_1 = enforcer.generate_error_message(&violations);
        let error_msg_2 = enforcer.generate_error_message(&violations);

        // Messages should be identical
        prop_assert_eq!(error_msg_1, error_msg_2);
    }
}

// Property 2: Enforcement Idempotence - Enforcement with different policies
proptest! {
    #[test]
    fn prop_enforcement_idempotence_different_policies(
        standard_id in arb_standard_id(),
        file_path in arb_file_path(),
        message in arb_message(),
        critical_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        error_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        warning_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
        info_policy in prop_oneof![
            Just(EnforcementPolicy::Block),
            Just(EnforcementPolicy::Warn),
            Just(EnforcementPolicy::Report),
        ],
    ) {
        let config = EnforcementConfig::default()
            .with_critical_policy(critical_policy)
            .with_error_policy(error_policy)
            .with_warning_policy(warning_policy)
            .with_info_policy(info_policy);
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation(
            standard_id,
            file_path,
            ViolationSeverity::Critical,
            message,
        ));

        // Enforce twice with same configuration
        let enforcement_result_1 = enforcer.enforce(&result).unwrap();
        let enforcement_result_2 = enforcer.enforce(&result).unwrap();

        // Results should be identical regardless of policy configuration
        prop_assert_eq!(enforcement_result_1.allowed, enforcement_result_2.allowed);
        prop_assert_eq!(enforcement_result_1.action, enforcement_result_2.action);
    }
}
