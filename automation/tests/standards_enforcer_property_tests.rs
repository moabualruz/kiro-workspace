use proptest::prelude::*;
use workspace_tools::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use workspace_tools::standards::enforcement_types::{
    CodeLocation, EnforcementAction, StandardViolation, ValidationResult, ViolationSeverity,
};
use workspace_tools::standards::enforcer::{DefaultStandardsEnforcer, StandardsEnforcer};

// ============================================================================
// Property Test Generators
// ============================================================================

/// Generate a random violation severity
fn arb_violation_severity() -> impl Strategy<Value = ViolationSeverity> {
    prop_oneof![
        Just(ViolationSeverity::Critical),
        Just(ViolationSeverity::Error),
        Just(ViolationSeverity::Warning),
        Just(ViolationSeverity::Info),
    ]
}

/// Generate a random enforcement policy
fn arb_enforcement_policy() -> impl Strategy<Value = EnforcementPolicy> {
    prop_oneof![
        Just(EnforcementPolicy::Block),
        Just(EnforcementPolicy::Warn),
        Just(EnforcementPolicy::Report),
    ]
}

/// Generate a random standard violation
fn arb_violation() -> impl Strategy<Value = StandardViolation> {
    (
        "[a-z-]{5,20}",
        "[A-Z][a-zA-Z ]{5,30}",
        "[a-z-]{5,20}",
        arb_violation_severity(),
        "[a-z0-9]{5,20}\\.rs",
        1usize..100,
        1usize..80,
        "[a-zA-Z0-9 ]{10,50}",
    )
        .prop_map(
            |(standard_id, standard_name, rule_id, severity, file, line, column, message)| {
                let location = CodeLocation::new(file, line, column, "context".to_string());
                StandardViolation::new(
                    standard_id,
                    standard_name,
                    rule_id,
                    severity,
                    location,
                    message,
                    "code snippet".to_string(),
                )
            },
        )
}

/// Generate a random enforcement configuration
fn arb_enforcement_config() -> impl Strategy<Value = EnforcementConfig> {
    (
        arb_enforcement_policy(),
        arb_enforcement_policy(),
        arb_enforcement_policy(),
        arb_enforcement_policy(),
    )
        .prop_map(|(critical, error, warning, info)| EnforcementConfig {
            critical_violations: critical,
            error_violations: error,
            warning_violations: warning,
            info_violations: info,
            auto_fix_enabled: false,
            auto_fix_standards: Vec::new(),
            audit_logging_enabled: true,
            audit_retention_days: 90,
            include_code_snippets: true,
            max_violations_per_message: 100,
        })
}

// ============================================================================
// Property 2: Enforcement Idempotence
// **Feature: standards-enforcement, Property 2: Enforcement Idempotence**
// **Validates: Requirements REQ-F4-2-1.1**
// ============================================================================

proptest! {
    /// Property 2: Enforcement Idempotence
    ///
    /// For any set of violations and enforcement policy, enforcing the same
    /// violations multiple times should produce the same result.
    ///
    /// This property ensures that the enforcement decision is deterministic
    /// and reproducible, which is critical for consistent code generation
    /// and compliance tracking.
    #[test]
    fn prop_enforcement_idempotence(
        config in arb_enforcement_config(),
        violations in prop::collection::vec(arb_violation(), 0..10),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config);

        // Create validation result with violations
        let mut result = ValidationResult::new();
        for violation in violations.iter() {
            result.add_violation(violation.clone());
        }

        // Enforce multiple times
        let enforcement_1 = enforcer.enforce(&result).expect("First enforcement should succeed");
        let enforcement_2 = enforcer.enforce(&result).expect("Second enforcement should succeed");
        let enforcement_3 = enforcer.enforce(&result).expect("Third enforcement should succeed");

        // All enforcement results should be identical
        prop_assert_eq!(
            enforcement_1.allowed, enforcement_2.allowed,
            "Enforcement decision should be consistent across multiple calls"
        );
        prop_assert_eq!(
            enforcement_1.allowed, enforcement_3.allowed,
            "Enforcement decision should be consistent across multiple calls"
        );

        prop_assert_eq!(
            enforcement_1.action, enforcement_2.action,
            "Enforcement action should be consistent across multiple calls"
        );
        prop_assert_eq!(
            enforcement_1.action, enforcement_3.action,
            "Enforcement action should be consistent across multiple calls"
        );

        // Error messages should be identical
        prop_assert_eq!(
            &enforcement_1.message, &enforcement_2.message,
            "Error message should be consistent across multiple calls"
        );
        prop_assert_eq!(
            &enforcement_1.message, &enforcement_3.message,
            "Error message should be consistent across multiple calls"
        );

        // Suggestions should be identical
        prop_assert_eq!(
            &enforcement_1.suggestions, &enforcement_2.suggestions,
            "Suggestions should be consistent across multiple calls"
        );
        prop_assert_eq!(
            &enforcement_1.suggestions, &enforcement_3.suggestions,
            "Suggestions should be consistent across multiple calls"
        );
    }
}

// ============================================================================
// Additional Property Tests for Enforcement Consistency
// ============================================================================

proptest! {
    /// Property: Blocking Decision Consistency
    ///
    /// For any set of violations, the should_block decision should be
    /// consistent and deterministic.
    #[test]
    fn prop_blocking_decision_consistency(
        config in arb_enforcement_config(),
        violations in prop::collection::vec(arb_violation(), 0..10),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config);

        // Check should_block multiple times
        let should_block_1 = enforcer.should_block(&violations);
        let should_block_2 = enforcer.should_block(&violations);
        let should_block_3 = enforcer.should_block(&violations);

        // All decisions should be identical
        prop_assert_eq!(
            should_block_1, should_block_2,
            "should_block decision should be consistent"
        );
        prop_assert_eq!(
            should_block_1, should_block_3,
            "should_block decision should be consistent"
        );
    }
}

proptest! {
    /// Property: Error Message Consistency
    ///
    /// For any set of violations, generating error messages multiple times
    /// should produce identical results.
    #[test]
    fn prop_error_message_consistency(
        config in arb_enforcement_config(),
        violations in prop::collection::vec(arb_violation(), 1..10),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config);

        // Generate error messages multiple times
        let message_1 = enforcer.generate_error_message(&violations);
        let message_2 = enforcer.generate_error_message(&violations);
        let message_3 = enforcer.generate_error_message(&violations);

        // All messages should be identical
        prop_assert_eq!(
            &message_1, &message_2,
            "Error messages should be consistent"
        );
        prop_assert_eq!(
            &message_1, &message_3,
            "Error messages should be consistent"
        );
    }
}

proptest! {
    /// Property: Remediation Suggestions Consistency
    ///
    /// For any set of violations, generating remediation suggestions multiple
    /// times should produce identical results.
    #[test]
    fn prop_remediation_suggestions_consistency(
        config in arb_enforcement_config(),
        violations in prop::collection::vec(arb_violation(), 1..10),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config);

        // Generate suggestions multiple times
        let suggestions_1 = enforcer.generate_remediation_suggestions(&violations);
        let suggestions_2 = enforcer.generate_remediation_suggestions(&violations);
        let suggestions_3 = enforcer.generate_remediation_suggestions(&violations);

        // All suggestions should be identical
        prop_assert_eq!(
            &suggestions_1, &suggestions_2,
            "Remediation suggestions should be consistent"
        );
        prop_assert_eq!(
            &suggestions_1, &suggestions_3,
            "Remediation suggestions should be consistent"
        );
    }
}

proptest! {
    /// Property: Empty Violations Always Allowed
    ///
    /// For any enforcement configuration, empty violations should always
    /// result in allowed generation.
    #[test]
    fn prop_empty_violations_always_allowed(
        config in arb_enforcement_config(),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config);
        let result = ValidationResult::new();

        let enforcement = enforcer.enforce(&result).expect("Enforcement should succeed");

        prop_assert!(
            enforcement.allowed,
            "Empty violations should always be allowed"
        );
    }
}

proptest! {
    /// Property: Critical Violations Respect Policy
    ///
    /// For any enforcement configuration, critical violations should be
    /// handled according to the configured policy.
    #[test]
    fn prop_critical_violations_respect_policy(
        critical_policy in arb_enforcement_policy(),
    ) {
        let config = EnforcementConfig {
            critical_violations: critical_policy,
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
        result.add_violation(StandardViolation::new(
            "test-standard".to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            ViolationSeverity::Critical,
            CodeLocation::new("test.rs".to_string(), 1, 1, "context".to_string()),
            "Critical violation".to_string(),
            "code snippet".to_string(),
        ));

        let enforcement = enforcer.enforce(&result).expect("Enforcement should succeed");

        match critical_policy {
            EnforcementPolicy::Block => {
                prop_assert!(
                    !enforcement.allowed,
                    "Critical violations with Block policy should not be allowed"
                );
                prop_assert_eq!(
                    enforcement.action, EnforcementAction::Blocked,
                    "Critical violations with Block policy should result in Blocked action"
                );
            }
            EnforcementPolicy::Warn => {
                prop_assert!(
                    enforcement.allowed,
                    "Critical violations with Warn policy should be allowed"
                );
                prop_assert_eq!(
                    enforcement.action, EnforcementAction::Warned,
                    "Critical violations with Warn policy should result in Warned action"
                );
            }
            EnforcementPolicy::Report => {
                prop_assert!(
                    enforcement.allowed,
                    "Critical violations with Report policy should be allowed"
                );
                prop_assert_eq!(
                    enforcement.action, EnforcementAction::Reported,
                    "Critical violations with Report policy should result in Reported action"
                );
            }
        }
    }
}

proptest! {
    /// Property: Error Messages Contain Violation Information
    ///
    /// For any set of violations, error messages should contain information
    /// about the violations (standard ID, message, or location).
    #[test]
    fn prop_error_messages_contain_violation_info(
        violations in prop::collection::vec(arb_violation(), 1..5),
    ) {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let message = enforcer.generate_error_message(&violations);

        // Message should not be empty
        prop_assert!(!message.is_empty(), "Error message should not be empty");

        // Message should contain at least one violation's standard ID or message
        let contains_violation_info = violations.iter().any(|v| {
            message.contains(&v.standard_id) || message.contains(&v.message)
        });
        prop_assert!(
            contains_violation_info,
            "Error message should contain violation information"
        );
    }
}

proptest! {
    /// Property: Enforcement Result Consistency with Violations
    ///
    /// For any set of violations, the enforcement result should be consistent
    /// with the violations (e.g., if there are critical violations and the
    /// policy is Block, the result should not be allowed).
    #[test]
    fn prop_enforcement_result_consistency(
        violations in prop::collection::vec(arb_violation(), 0..10),
    ) {
        let config = EnforcementConfig {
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
        };
        let enforcer = DefaultStandardsEnforcer::new(config);

        let mut result = ValidationResult::new();
        for violation in violations.iter() {
            result.add_violation(violation.clone());
        }

        let enforcement = enforcer.enforce(&result).expect("Enforcement should succeed");

        // Check if there are critical or error violations
        let has_critical_or_error = violations.iter().any(|v| {
            matches!(v.severity, ViolationSeverity::Critical | ViolationSeverity::Error)
        });

        if has_critical_or_error {
            prop_assert!(
                !enforcement.allowed,
                "Should not be allowed when there are critical or error violations"
            );
        }

        // Check if there are only info violations
        let has_only_info = violations.iter().all(|v| {
            matches!(v.severity, ViolationSeverity::Info)
        });

        if has_only_info && !violations.is_empty() {
            prop_assert!(
                enforcement.allowed,
                "Should be allowed when there are only info violations"
            );
        }
    }
}

proptest! {
    /// Property: Should Block Consistency with Enforcement
    ///
    /// For any set of violations, the should_block result should be
    /// consistent with the enforcement result's allowed flag.
    #[test]
    fn prop_should_block_consistency_with_enforcement(
        config in arb_enforcement_config(),
        violations in prop::collection::vec(arb_violation(), 0..10),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config);

        let should_block = enforcer.should_block(&violations);

        let mut result = ValidationResult::new();
        for violation in violations.iter() {
            result.add_violation(violation.clone());
        }

        let enforcement = enforcer.enforce(&result).expect("Enforcement should succeed");

        // If should_block is true, enforcement should not be allowed
        if should_block {
            prop_assert!(
                !enforcement.allowed,
                "If should_block is true, enforcement should not be allowed"
            );
        }
    }
}

proptest! {
    /// Property: Violation Count Consistency
    ///
    /// For any set of violations, the error message should reflect the
    /// correct number of violations.
    #[test]
    fn prop_violation_count_consistency(
        violations in prop::collection::vec(arb_violation(), 1..20),
    ) {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);

        let message = enforcer.generate_error_message(&violations);

        // Message should contain the violation count
        let violation_count_str = violations.len().to_string();
        prop_assert!(
            message.contains(&violation_count_str),
            "Error message should contain the violation count"
        );
    }
}
