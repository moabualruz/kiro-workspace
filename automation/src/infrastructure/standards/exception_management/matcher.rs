use crate::infrastructure::standards::enforcement_types::StandardViolation;
use crate::infrastructure::standards::exception_management::{
    ApprovedExceptionRecord, ExceptionManagementResult, ExceptionRegistry,
};
use std::sync::Arc;

/// Trait for matching violations to active exceptions
pub trait ExceptionMatcher: Send + Sync {
    /// Find an exception that applies to a violation
    fn find_exception_for_violation(
        &self,
        violation: &StandardViolation,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>>;

    /// Check if an exception matches a violation based on scope
    fn matches_scope(
        &self,
        exception: &ApprovedExceptionRecord,
        violation: &StandardViolation,
    ) -> bool;

    /// Check if an exception is currently active
    fn is_active(&self, exception: &ApprovedExceptionRecord) -> bool;

    /// Check if an exception is expired
    fn is_expired(&self, exception: &ApprovedExceptionRecord) -> bool;
}

/// Default implementation of ExceptionMatcher
pub struct DefaultExceptionMatcher {
    registry: Arc<dyn ExceptionRegistry>,
}

impl DefaultExceptionMatcher {
    /// Create a new exception matcher
    pub fn new(registry: Arc<dyn ExceptionRegistry>) -> Self {
        Self { registry }
    }
}

impl ExceptionMatcher for DefaultExceptionMatcher {
    fn find_exception_for_violation(
        &self,
        violation: &StandardViolation,
        workspace_id: &str,
    ) -> ExceptionManagementResult<Option<ApprovedExceptionRecord>> {
        // Find all matching exceptions for this violation
        let matching_exceptions = self.registry.find_matching_exceptions(
            workspace_id,
            &violation.standard_id,
            &violation.location,
        )?;

        // Return the first active exception that matches
        for exception in matching_exceptions {
            if self.is_active(&exception) && self.matches_scope(&exception, violation) {
                return Ok(Some(exception));
            }
        }

        Ok(None)
    }

    fn matches_scope(
        &self,
        exception: &ApprovedExceptionRecord,
        violation: &StandardViolation,
    ) -> bool {
        exception.scope.matches(&violation.location.file)
    }

    fn is_active(&self, exception: &ApprovedExceptionRecord) -> bool {
        exception.is_active()
    }

    fn is_expired(&self, exception: &ApprovedExceptionRecord) -> bool {
        exception.duration.is_expired()
    }
}
