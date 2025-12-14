use crate::infrastructure::standards::enforcement_config::EnforcementConfig;
use crate::infrastructure::standards::enforcement_types::{
    EnforcementResult, StandardViolation, ValidationResult,
};
use crate::infrastructure::standards::enforcer::{DefaultStandardsEnforcer, StandardsEnforcer};
use crate::infrastructure::standards::errors::{
    StandardsEnforcementError, StandardsEnforcementResult,
};
use crate::infrastructure::standards::exception_management::{
    ExceptionManagementResult, ExceptionMatcher,
};
use std::sync::Arc;

/// Trait for enforcing standards with exception support
pub trait ExceptionAwareEnforcer {
    /// Enforce standards with exception checking
    fn enforce_with_exceptions(
        &self,
        validation_result: &ValidationResult,
        workspace_id: &str,
    ) -> StandardsEnforcementResult<EnforcementResult>;

    /// Filter violations to remove those with active exceptions
    fn filter_violations_with_exceptions(
        &self,
        violations: &[StandardViolation],
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<StandardViolation>>;
}

/// Default implementation of ExceptionAwareEnforcer
pub struct DefaultExceptionAwareEnforcer {
    base_enforcer: DefaultStandardsEnforcer,
    exception_matcher: Arc<dyn ExceptionMatcher>,
}

impl DefaultExceptionAwareEnforcer {
    /// Create a new exception-aware enforcer
    pub fn new(config: EnforcementConfig, exception_matcher: Arc<dyn ExceptionMatcher>) -> Self {
        Self {
            base_enforcer: DefaultStandardsEnforcer::new(config),
            exception_matcher,
        }
    }
}

impl ExceptionAwareEnforcer for DefaultExceptionAwareEnforcer {
    fn enforce_with_exceptions(
        &self,
        validation_result: &ValidationResult,
        workspace_id: &str,
    ) -> StandardsEnforcementResult<EnforcementResult> {
        // Filter out violations that have active exceptions
        let filtered_violations = self
            .filter_violations_with_exceptions(&validation_result.violations, workspace_id)
            .map_err(|e| {
                StandardsEnforcementError::EnforcementFailed(format!(
                    "Exception management error: {}",
                    e
                ))
            })?;

        // Create a new validation result with filtered violations
        let mut filtered_result = ValidationResult::new();
        for violation in filtered_violations {
            filtered_result.add_violation(violation);
        }

        // Enforce using the base enforcer with filtered violations
        self.base_enforcer.enforce(&filtered_result)
    }

    fn filter_violations_with_exceptions(
        &self,
        violations: &[StandardViolation],
        workspace_id: &str,
    ) -> ExceptionManagementResult<Vec<StandardViolation>> {
        let mut filtered = Vec::new();

        for violation in violations {
            // Check if there's an active exception for this violation
            let exception = self
                .exception_matcher
                .find_exception_for_violation(violation, workspace_id)?;

            // If no exception applies, keep the violation
            if exception.is_none() {
                filtered.push(violation.clone());
            }
            // If an exception applies, skip this violation (don't add to filtered)
        }

        Ok(filtered)
    }
}
