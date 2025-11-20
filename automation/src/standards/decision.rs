use crate::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use crate::standards::enforcement_types::{
    EnforcementAction, StandardViolation, ValidationResult, ViolationSeverity,
};

/// Trait for making enforcement decisions
pub trait EnforcementDecisionMaker: Send + Sync {
    /// Determine if generation should be blocked
    fn should_block(&self, validation_result: &ValidationResult) -> bool;

    /// Determine the enforcement action to take
    fn determine_action(&self, validation_result: &ValidationResult) -> EnforcementAction;

    /// Check if a specific violation should block generation
    fn violation_blocks(&self, violation: &StandardViolation) -> bool;

    /// Get the policy for a given severity level
    fn get_policy_for_severity(&self, severity: ViolationSeverity) -> EnforcementPolicy;
}

/// Default implementation of EnforcementDecisionMaker
pub struct DefaultEnforcementDecisionMaker {
    config: EnforcementConfig,
}

impl DefaultEnforcementDecisionMaker {
    /// Create a new DefaultEnforcementDecisionMaker
    pub fn new(config: EnforcementConfig) -> Self {
        Self { config }
    }

    /// Get the configuration
    pub fn config(&self) -> &EnforcementConfig {
        &self.config
    }

    /// Check if any violation has blocking severity
    fn has_blocking_violation(&self, violations: &[StandardViolation]) -> bool {
        violations.iter().any(|v| self.violation_blocks(v))
    }

    /// Check if any violation has warning severity
    fn has_warning_violation(&self, violations: &[StandardViolation]) -> bool {
        violations.iter().any(|v| {
            let policy = self.get_policy_for_severity(v.severity);
            policy == EnforcementPolicy::Warn
        })
    }

    /// Check if any violation should be reported
    fn has_reportable_violation(&self, violations: &[StandardViolation]) -> bool {
        violations.iter().any(|v| {
            let policy = self.get_policy_for_severity(v.severity);
            policy == EnforcementPolicy::Report
        })
    }
}

impl EnforcementDecisionMaker for DefaultEnforcementDecisionMaker {
    fn should_block(&self, validation_result: &ValidationResult) -> bool {
        self.has_blocking_violation(&validation_result.violations)
    }

    fn determine_action(&self, validation_result: &ValidationResult) -> EnforcementAction {
        if validation_result.violations.is_empty() {
            return EnforcementAction::Reported;
        }

        // Check for blocking violations first
        if self.has_blocking_violation(&validation_result.violations) {
            return EnforcementAction::Blocked;
        }

        // Check for warning violations
        if self.has_warning_violation(&validation_result.violations) {
            return EnforcementAction::Warned;
        }

        // Otherwise, just report
        EnforcementAction::Reported
    }

    fn violation_blocks(&self, violation: &StandardViolation) -> bool {
        let policy = self.get_policy_for_severity(violation.severity);
        policy == EnforcementPolicy::Block
    }

    fn get_policy_for_severity(&self, severity: ViolationSeverity) -> EnforcementPolicy {
        match severity {
            ViolationSeverity::Critical => self.config.critical_violations,
            ViolationSeverity::Error => self.config.error_violations,
            ViolationSeverity::Warning => self.config.warning_violations,
            ViolationSeverity::Info => self.config.info_violations,
        }
    }
}

/// Auto-fix decision maker for determining if violations can be auto-fixed
pub trait AutoFixDecisionMaker: Send + Sync {
    /// Determine if a violation can be auto-fixed
    fn can_auto_fix(&self, violation: &StandardViolation) -> bool;

    /// Determine if all violations can be auto-fixed
    fn can_auto_fix_all(&self, violations: &[StandardViolation]) -> bool;

    /// Get violations that can be auto-fixed
    fn get_auto_fixable<'a>(&self, violations: &'a [StandardViolation]) -> Vec<&'a StandardViolation>;

    /// Get violations that cannot be auto-fixed
    fn get_non_auto_fixable<'a>(&self, violations: &'a [StandardViolation]) -> Vec<&'a StandardViolation>;
}

/// Default implementation of AutoFixDecisionMaker
pub struct DefaultAutoFixDecisionMaker {
    config: EnforcementConfig,
}

impl DefaultAutoFixDecisionMaker {
    /// Create a new DefaultAutoFixDecisionMaker
    pub fn new(config: EnforcementConfig) -> Self {
        Self { config }
    }

    /// Get the configuration
    pub fn config(&self) -> &EnforcementConfig {
        &self.config
    }
}

impl AutoFixDecisionMaker for DefaultAutoFixDecisionMaker {
    fn can_auto_fix(&self, violation: &StandardViolation) -> bool {
        self.config.can_auto_fix(&violation.standard_id)
    }

    fn can_auto_fix_all(&self, violations: &[StandardViolation]) -> bool {
        if !self.config.auto_fix_enabled {
            return false;
        }

        violations.iter().all(|v| self.can_auto_fix(v))
    }

    fn get_auto_fixable<'a>(&self, violations: &'a [StandardViolation]) -> Vec<&'a StandardViolation> {
        violations.iter().filter(|v| self.can_auto_fix(v)).collect()
    }

    fn get_non_auto_fixable<'a>(&self, violations: &'a [StandardViolation]) -> Vec<&'a StandardViolation> {
        violations.iter().filter(|v| !self.can_auto_fix(v)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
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
            "Test violation".to_string(),
            "test snippet".to_string(),
        )
    }

    #[test]
    fn test_decision_maker_creation() {
        let config = EnforcementConfig::default();
        let maker = DefaultEnforcementDecisionMaker::new(config);
        assert_eq!(maker.config.critical_violations, EnforcementPolicy::Block);
    }

    #[test]
    fn test_should_block_with_critical() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("naming", ViolationSeverity::Critical));

        assert!(maker.should_block(&result));
    }

    #[test]
    fn test_should_not_block_with_warning() {
        let config = EnforcementConfig::default()
            .with_warning_policy(EnforcementPolicy::Warn);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("formatting", ViolationSeverity::Warning));

        assert!(!maker.should_block(&result));
    }

    #[test]
    fn test_determine_action_blocks() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("naming", ViolationSeverity::Critical));

        let action = maker.determine_action(&result);
        assert_eq!(action, EnforcementAction::Blocked);
    }

    #[test]
    fn test_determine_action_warns() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Report)
            .with_warning_policy(EnforcementPolicy::Warn);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("formatting", ViolationSeverity::Warning));

        let action = maker.determine_action(&result);
        assert_eq!(action, EnforcementAction::Warned);
    }

    #[test]
    fn test_determine_action_reports() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Report)
            .with_warning_policy(EnforcementPolicy::Report)
            .with_info_policy(EnforcementPolicy::Report);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let mut result = ValidationResult::new();
        result.add_violation(create_test_violation("documentation", ViolationSeverity::Info));

        let action = maker.determine_action(&result);
        assert_eq!(action, EnforcementAction::Reported);
    }

    #[test]
    fn test_determine_action_empty_violations() {
        let config = EnforcementConfig::default();
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let result = ValidationResult::new();
        let action = maker.determine_action(&result);
        assert_eq!(action, EnforcementAction::Reported);
    }

    #[test]
    fn test_violation_blocks() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let violation = create_test_violation("naming", ViolationSeverity::Critical);
        assert!(maker.violation_blocks(&violation));
    }

    #[test]
    fn test_violation_does_not_block() {
        let config = EnforcementConfig::default()
            .with_warning_policy(EnforcementPolicy::Warn);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let violation = create_test_violation("formatting", ViolationSeverity::Warning);
        assert!(!maker.violation_blocks(&violation));
    }

    #[test]
    fn test_get_policy_for_severity() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block)
            .with_error_policy(EnforcementPolicy::Warn)
            .with_warning_policy(EnforcementPolicy::Report);

        let maker = DefaultEnforcementDecisionMaker::new(config);

        assert_eq!(
            maker.get_policy_for_severity(ViolationSeverity::Critical),
            EnforcementPolicy::Block
        );
        assert_eq!(
            maker.get_policy_for_severity(ViolationSeverity::Error),
            EnforcementPolicy::Warn
        );
        assert_eq!(
            maker.get_policy_for_severity(ViolationSeverity::Warning),
            EnforcementPolicy::Report
        );
    }

    #[test]
    fn test_auto_fix_decision_maker_creation() {
        let config = EnforcementConfig::default()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);
        assert!(maker.config.auto_fix_enabled);
    }

    #[test]
    fn test_can_auto_fix() {
        let config = EnforcementConfig::default()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);

        let violation = create_test_violation("naming", ViolationSeverity::Critical);
        assert!(maker.can_auto_fix(&violation));
    }

    #[test]
    fn test_cannot_auto_fix_disabled() {
        let config = EnforcementConfig::default()
            .add_auto_fix_standard("naming".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);

        let violation = create_test_violation("naming", ViolationSeverity::Critical);
        assert!(!maker.can_auto_fix(&violation));
    }

    #[test]
    fn test_cannot_auto_fix_not_in_list() {
        let config = EnforcementConfig::default()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);

        let violation = create_test_violation("formatting", ViolationSeverity::Critical);
        assert!(!maker.can_auto_fix(&violation));
    }

    #[test]
    fn test_can_auto_fix_all() {
        let config = EnforcementConfig::default()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string())
            .add_auto_fix_standard("formatting".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);

        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical),
            create_test_violation("formatting", ViolationSeverity::Warning),
        ];

        assert!(maker.can_auto_fix_all(&violations));
    }

    #[test]
    fn test_cannot_auto_fix_all() {
        let config = EnforcementConfig::default()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);

        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical),
            create_test_violation("formatting", ViolationSeverity::Warning),
        ];

        assert!(!maker.can_auto_fix_all(&violations));
    }

    #[test]
    fn test_get_auto_fixable() {
        let config = EnforcementConfig::default()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);

        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical),
            create_test_violation("formatting", ViolationSeverity::Warning),
        ];

        let auto_fixable = maker.get_auto_fixable(&violations);
        assert_eq!(auto_fixable.len(), 1);
        assert_eq!(auto_fixable[0].standard_id, "naming");
    }

    #[test]
    fn test_get_non_auto_fixable() {
        let config = EnforcementConfig::default()
            .with_auto_fix(true)
            .add_auto_fix_standard("naming".to_string());
        let maker = DefaultAutoFixDecisionMaker::new(config);

        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical),
            create_test_violation("formatting", ViolationSeverity::Warning),
        ];

        let non_auto_fixable = maker.get_non_auto_fixable(&violations);
        assert_eq!(non_auto_fixable.len(), 1);
        assert_eq!(non_auto_fixable[0].standard_id, "formatting");
    }

    #[test]
    fn test_has_blocking_violation() {
        let config = EnforcementConfig::default()
            .with_critical_policy(EnforcementPolicy::Block);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical),
            create_test_violation("formatting", ViolationSeverity::Warning),
        ];

        assert!(maker.has_blocking_violation(&violations));
    }

    #[test]
    fn test_has_warning_violation() {
        let config = EnforcementConfig::default()
            .with_warning_policy(EnforcementPolicy::Warn);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let violations = vec![
            create_test_violation("formatting", ViolationSeverity::Warning),
        ];

        assert!(maker.has_warning_violation(&violations));
    }

    #[test]
    fn test_has_reportable_violation() {
        let config = EnforcementConfig::default()
            .with_info_policy(EnforcementPolicy::Report);
        let maker = DefaultEnforcementDecisionMaker::new(config);

        let violations = vec![
            create_test_violation("documentation", ViolationSeverity::Info),
        ];

        assert!(maker.has_reportable_violation(&violations));
    }
}
