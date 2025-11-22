use crate::infrastructure::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use crate::infrastructure::standards::enforcement_types::{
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
    fn get_auto_fixable<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> Vec<&'a StandardViolation>;

    /// Get violations that cannot be auto-fixed
    fn get_non_auto_fixable<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> Vec<&'a StandardViolation>;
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

    fn get_auto_fixable<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> Vec<&'a StandardViolation> {
        violations.iter().filter(|v| self.can_auto_fix(v)).collect()
    }

    fn get_non_auto_fixable<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> Vec<&'a StandardViolation> {
        violations
            .iter()
            .filter(|v| !self.can_auto_fix(v))
            .collect()
    }
}
