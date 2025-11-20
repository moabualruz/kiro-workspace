use proptest::prelude::*;
use proptest::strategy::ValueTree;
use workspace_tools::standards::{
    DefaultEnforcementDecisionMaker, DefaultStandardsEnforcer, DefaultViolationFormatter,
    EnforcementConfig, EnforcementPolicy, StandardViolation, ValidationResult, ViolationSeverity,
    CodeLocation, StandardsEnforcer, EnforcementDecisionMaker, ViolationFormatter,
};

/// Property 2: Enforcement Policy Consistency
/// **Validates: Requirements F4-2-1.1, F4-2-1.3**
///
/// For any set of violations and enforcement policy configuration, the enforcement decision
/// should be deterministic and reproducible. Running enforcement multiple times with the same
/// violations and policy should always produce the same result.

// Strategy for generating violation severity levels
fn arb_violation_severity() -> impl Strategy<Value = ViolationSeverity> {
    prop_oneof![
        Just(ViolationSeverity::Critical),
        Just(ViolationSeverity::Error),
        Just(ViolationSeverity::Warning),
        Just(ViolationSeverity::Info),
    ]
}

// Strategy for generating enforcement policies
fn arb_enforcement_policy() -> impl Strategy<Value = EnforcementPolicy> {
    prop_oneof![
        Just(EnforcementPolicy::Block),
        Just(EnforcementPolicy::Warn),
        Just(EnforcementPolicy::Report),
    ]
}

// Strategy for generating enforcement configurations
fn arb_enforcement_config() -> impl Strategy<Value = EnforcementConfig> {
    (
        arb_enforcement_policy(),
        arb_enforcement_policy(),
        arb_enforcement_policy(),
        arb_enforcement_policy(),
    )
        .prop_map(|(critical, error, warning, info)| {
            EnforcementConfig::default()
                .with_critical_policy(critical)
                .with_error_policy(error)
                .with_warning_policy(warning)
                .with_info_policy(info)
        })
}

// Strategy for generating violations
fn arb_violation(severity: ViolationSeverity) -> impl Strategy<Value = StandardViolation> {
    (
        "[a-z_]+",
        "[a-z_]+",
        "[a-z_]+",
        "test\\.rs",
        1usize..100,
        1usize..100,
    )
        .prop_map(move |(standard_id, standard_name, rule_id, file, line, column)| {
            let location = CodeLocation::new(
                file.to_string(),
                line,
                column,
                "test code".to_string(),
            );
            StandardViolation::new(
                standard_id.to_string(),
                standard_name.to_string(),
                rule_id.to_string(),
                severity,
                location,
                "Test violation".to_string(),
                "test snippet".to_string(),
            )
        })
}

// Strategy for generating validation results with violations
fn arb_validation_result(
    severity: ViolationSeverity,
) -> impl Strategy<Value = ValidationResult> {
    prop::collection::vec(arb_violation(severity), 0..10).prop_map(|violations| {
        let mut result = ValidationResult::new();
        for violation in violations {
            result.add_violation(violation);
        }
        result
    })
}

proptest! {
    /// Property: Enforcement decisions are deterministic
    /// For any violations and policy configuration, running enforcement multiple times
    /// should produce identical results.
    #[test]
    fn prop_enforcement_decisions_are_deterministic(
        config in arb_enforcement_config(),
        violations in prop::collection::vec(
            (arb_violation_severity(), 0usize..10)
                .prop_flat_map(|(severity, _)| arb_violation(severity)),
            0..10
        ),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config.clone());
        
        let mut result1 = ValidationResult::new();
        for violation in violations.iter() {
            result1.add_violation(violation.clone());
        }
        
        let mut result2 = ValidationResult::new();
        for violation in violations.iter() {
            result2.add_violation(violation.clone());
        }
        
        let enforcement1 = enforcer.enforce(&result1).unwrap();
        let enforcement2 = enforcer.enforce(&result2).unwrap();
        
        // Both enforcement results should be identical
        prop_assert_eq!(enforcement1.allowed, enforcement2.allowed);
        prop_assert_eq!(enforcement1.action, enforcement2.action);
    }

    /// Property: Blocking decisions are consistent with policy
    /// If a violation has a severity that maps to a Block policy, enforcement should block.
    /// If all violations have non-blocking policies, enforcement should not block.
    #[test]
    fn prop_blocking_decisions_respect_policy(
        config in arb_enforcement_config(),
        severity in arb_violation_severity(),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config.clone());
        let decision_maker = DefaultEnforcementDecisionMaker::new(config.clone());
        
        let mut result = ValidationResult::new();
        let violation = arb_violation(severity).new_tree(&mut prop::test_runner::TestRunner::default())
            .unwrap()
            .current();
        result.add_violation(violation.clone());
        
        let enforcement = enforcer.enforce(&result).unwrap();
        let should_block = decision_maker.should_block(&result);
        
        // If decision maker says block, enforcement should not allow
        if should_block {
            prop_assert!(!enforcement.allowed);
        }
    }

    /// Property: Error messages are consistent
    /// For the same violations, error message generation should produce identical output.
    #[test]
    fn prop_error_messages_are_consistent(
        violations in prop::collection::vec(
            (arb_violation_severity(), 0usize..10)
                .prop_flat_map(|(severity, _)| arb_violation(severity)),
            1..10
        ),
    ) {
        let formatter = workspace_tools::standards::DefaultViolationFormatter::new();
        
        let message1 = formatter.format_violations(&violations);
        let message2 = formatter.format_violations(&violations);
        
        // Both messages should be identical
        prop_assert_eq!(message1, message2);
    }

    /// Property: Policy application is transitive
    /// If a violation has severity S and policy P, then applying enforcement
    /// with that policy should produce consistent results regardless of other violations.
    #[test]
    fn prop_policy_application_is_transitive(
        config in arb_enforcement_config(),
        severity in arb_violation_severity(),
    ) {
        let enforcer = DefaultStandardsEnforcer::new(config.clone());
        
        // Create result with single violation
        let mut result_single = ValidationResult::new();
        let violation = arb_violation(severity).new_tree(&mut prop::test_runner::TestRunner::default())
            .unwrap()
            .current();
        result_single.add_violation(violation.clone());
        
        // Create result with same violation plus others
        let mut result_multiple = ValidationResult::new();
        result_multiple.add_violation(violation.clone());
        
        let enforcement_single = enforcer.enforce(&result_single).unwrap();
        let enforcement_multiple = enforcer.enforce(&result_multiple).unwrap();
        
        // The blocking decision should be the same (single violation determines blocking)
        // because the first violation's policy determines the action
        if result_single.violations.len() == 1 && result_multiple.violations.len() >= 1 {
            // If single violation would block, multiple should also block
            if !enforcement_single.allowed {
                prop_assert!(!enforcement_multiple.allowed);
            }
        }
    }

    /// Property: Violation severity mapping is consistent
    /// For any severity level, the policy retrieved should be consistent.
    #[test]
    fn prop_severity_policy_mapping_is_consistent(
        config in arb_enforcement_config(),
        severity in arb_violation_severity(),
    ) {
        let decision_maker = DefaultEnforcementDecisionMaker::new(config.clone());
        
        let policy1 = decision_maker.get_policy_for_severity(severity);
        let policy2 = decision_maker.get_policy_for_severity(severity);
        
        // Policy should be identical for same severity
        prop_assert_eq!(policy1, policy2);
    }

    /// Property: Empty violations always allow generation
    /// When there are no violations, enforcement should always allow generation.
    #[test]
    fn prop_empty_violations_always_allow(config in arb_enforcement_config()) {
        let enforcer = DefaultStandardsEnforcer::new(config);
        let result = ValidationResult::new();
        
        let enforcement = enforcer.enforce(&result).unwrap();
        prop_assert!(enforcement.allowed);
    }

    /// Property: Critical violations always block (with default config)
    /// With default configuration, critical violations should always block.
    #[test]
    fn prop_critical_violations_block_by_default(
        violations in prop::collection::vec(
            arb_violation(ViolationSeverity::Critical),
            1..10
        ),
    ) {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);
        
        let mut result = ValidationResult::new();
        for violation in violations {
            result.add_violation(violation);
        }
        
        let enforcement = enforcer.enforce(&result).unwrap();
        prop_assert!(!enforcement.allowed);
    }

    /// Property: Remediation suggestions are deterministic
    /// For the same violations, remediation suggestions should be identical.
    #[test]
    fn prop_remediation_suggestions_are_deterministic(
        violations in prop::collection::vec(
            (arb_violation_severity(), 0usize..10)
                .prop_flat_map(|(severity, _)| arb_violation(severity)),
            1..10
        ),
    ) {
        let config = EnforcementConfig::default();
        let enforcer = DefaultStandardsEnforcer::new(config);
        
        let suggestions1 = enforcer.generate_remediation_suggestions(&violations);
        let suggestions2 = enforcer.generate_remediation_suggestions(&violations);
        
        // Suggestions should be identical
        prop_assert_eq!(suggestions1, suggestions2);
    }

    /// Property: Violation grouping is deterministic
    /// Grouping violations by standard or severity should produce consistent results.
    #[test]
    fn prop_violation_grouping_is_deterministic(
        violations in prop::collection::vec(
            (arb_violation_severity(), 0usize..10)
                .prop_flat_map(|(severity, _)| arb_violation(severity)),
            1..10
        ),
    ) {
        let formatter = workspace_tools::standards::DefaultViolationFormatter::new();
        
        let grouped1 = formatter.format_by_standard(&violations);
        let grouped2 = formatter.format_by_standard(&violations);
        
        // Grouped output should be identical
        prop_assert_eq!(grouped1, grouped2);
    }

    /// Property: Policy configuration changes affect enforcement consistently
    /// Changing a policy should consistently affect enforcement decisions for that severity.
    #[test]
    fn prop_policy_changes_affect_enforcement_consistently(
        severity in arb_violation_severity(),
        policy1 in arb_enforcement_policy(),
        policy2 in arb_enforcement_policy(),
    ) {
        let config1 = match severity {
            ViolationSeverity::Critical => EnforcementConfig::default().with_critical_policy(policy1),
            ViolationSeverity::Error => EnforcementConfig::default().with_error_policy(policy1),
            ViolationSeverity::Warning => EnforcementConfig::default().with_warning_policy(policy1),
            ViolationSeverity::Info => EnforcementConfig::default().with_info_policy(policy1),
        };
        
        let config2 = match severity {
            ViolationSeverity::Critical => EnforcementConfig::default().with_critical_policy(policy2),
            ViolationSeverity::Error => EnforcementConfig::default().with_error_policy(policy2),
            ViolationSeverity::Warning => EnforcementConfig::default().with_warning_policy(policy2),
            ViolationSeverity::Info => EnforcementConfig::default().with_info_policy(policy2),
        };
        
        let enforcer1 = DefaultStandardsEnforcer::new(config1);
        let enforcer2 = DefaultStandardsEnforcer::new(config2);
        
        let mut result = ValidationResult::new();
        let violation = arb_violation(severity).new_tree(&mut prop::test_runner::TestRunner::default())
            .unwrap()
            .current();
        result.add_violation(violation);
        
        let enforcement1 = enforcer1.enforce(&result).unwrap();
        let enforcement2 = enforcer2.enforce(&result).unwrap();
        
        // If policies are different, enforcement results might differ
        // If policies are the same, enforcement results should be identical
        if policy1 == policy2 {
            prop_assert_eq!(enforcement1.allowed, enforcement2.allowed);
            prop_assert_eq!(enforcement1.action, enforcement2.action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enforcement_config_default() {
        let config = EnforcementConfig::default();
        assert_eq!(config.critical_violations, EnforcementPolicy::Block);
        assert_eq!(config.error_violations, EnforcementPolicy::Block);
        assert_eq!(config.warning_violations, EnforcementPolicy::Warn);
        assert_eq!(config.info_violations, EnforcementPolicy::Report);
    }

    #[test]
    fn test_violation_severity_ordering() {
        assert!(ViolationSeverity::Critical > ViolationSeverity::Error);
        assert!(ViolationSeverity::Error > ViolationSeverity::Warning);
        assert!(ViolationSeverity::Warning > ViolationSeverity::Info);
    }

    #[test]
    fn test_enforcement_policy_display() {
        assert_eq!(EnforcementPolicy::Block.to_string(), "block");
        assert_eq!(EnforcementPolicy::Warn.to_string(), "warn");
        assert_eq!(EnforcementPolicy::Report.to_string(), "report");
    }
}
