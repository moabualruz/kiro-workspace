use crate::infrastructure::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use crate::infrastructure::standards::enforcement_types::{
    EnforcementAction, EnforcementResult, StandardViolation, ValidationResult, ViolationSeverity,
};
use crate::infrastructure::standards::errors::StandardsEnforcementResult;
use crate::infrastructure::standards::exception_management::{ApprovedExceptionRecord, ExceptionMatcher};
use std::sync::Arc;

/// Trait for enforcing standards and making enforcement decisions
pub trait StandardsEnforcer: Send + Sync {
    /// Enforce standards based on validation result and policy
    fn enforce(&self, validation_result: &ValidationResult) -> StandardsEnforcementResult<EnforcementResult>;

    /// Enforce standards with exception checking
    fn enforce_with_exceptions(
        &self,
        validation_result: &ValidationResult,
        workspace_id: &str,
    ) -> StandardsEnforcementResult<EnforcementResult>;

    /// Determine if generation should be blocked based on violations
    fn should_block(&self, violations: &[StandardViolation]) -> bool;

    /// Generate a formatted error message for violations
    fn generate_error_message(&self, violations: &[StandardViolation]) -> String;

    /// Generate a formatted error message for violations with exception information
    fn generate_error_message_with_exceptions(
        &self,
        violations: &[StandardViolation],
        exceptions: &[(StandardViolation, ApprovedExceptionRecord)],
    ) -> String;

    /// Generate remediation suggestions for violations
    fn generate_remediation_suggestions(&self, violations: &[StandardViolation]) -> Vec<String>;
}

/// Default implementation of StandardsEnforcer using enforcement policies
pub struct DefaultStandardsEnforcer {
    config: EnforcementConfig,
    exception_matcher: Option<Arc<dyn ExceptionMatcher>>,
}

impl DefaultStandardsEnforcer {
    /// Create a new DefaultStandardsEnforcer with the given configuration
    pub fn new(config: EnforcementConfig) -> Self {
        Self {
            config,
            exception_matcher: None,
        }
    }

    /// Create a new DefaultStandardsEnforcer with exception matching support
    pub fn with_exception_matcher(
        config: EnforcementConfig,
        exception_matcher: Arc<dyn ExceptionMatcher>,
    ) -> Self {
        Self {
            config,
            exception_matcher: Some(exception_matcher),
        }
    }

    /// Get the enforcement policy for a given severity level
    fn get_policy_for_severity(&self, severity: ViolationSeverity) -> EnforcementPolicy {
        match severity {
            ViolationSeverity::Critical => self.config.critical_violations,
            ViolationSeverity::Error => self.config.error_violations,
            ViolationSeverity::Warning => self.config.warning_violations,
            ViolationSeverity::Info => self.config.info_violations,
        }
    }

    /// Determine the enforcement action based on violations and policies
    fn determine_action(&self, violations: &[StandardViolation]) -> EnforcementAction {
        // Check if any violation should block generation
        for violation in violations {
            let policy = self.get_policy_for_severity(violation.severity);
            if policy == EnforcementPolicy::Block {
                return EnforcementAction::Blocked;
            }
        }

        // Check if any violation should warn
        for violation in violations {
            let policy = self.get_policy_for_severity(violation.severity);
            if policy == EnforcementPolicy::Warn {
                return EnforcementAction::Warned;
            }
        }

        // Otherwise, just report
        EnforcementAction::Reported
    }

    /// Group violations by standard for better organization
    fn group_violations_by_standard<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> Vec<(String, Vec<&'a StandardViolation>)> {
        let mut groups: std::collections::HashMap<String, Vec<&StandardViolation>> =
            std::collections::HashMap::new();

        for violation in violations {
            groups
                .entry(violation.standard_id.clone())
                .or_insert_with(Vec::new)
                .push(violation);
        }

        let mut result: Vec<_> = groups.into_iter().collect();
        result.sort_by(|a, b| a.0.cmp(&b.0));
        result
    }

    /// Group violations by severity for better organization
    fn group_violations_by_severity<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> (Vec<&'a StandardViolation>, Vec<&'a StandardViolation>, Vec<&'a StandardViolation>) {
        let mut critical = Vec::new();
        let mut warnings = Vec::new();
        let mut info = Vec::new();

        for violation in violations {
            match violation.severity {
                ViolationSeverity::Critical | ViolationSeverity::Error => critical.push(violation),
                ViolationSeverity::Warning => warnings.push(violation),
                ViolationSeverity::Info => info.push(violation),
            }
        }

        (critical, warnings, info)
    }

    /// Format a single violation for display
    fn format_violation(&self, violation: &StandardViolation, index: usize) -> String {
        let mut output = String::new();

        output.push_str(&format!(
            "  {}. [{}] {}\n",
            index, violation.standard_id, violation.message
        ));
        output.push_str(&format!(
            "     File: {}, Line {}, Column {}\n",
            violation.location.file, violation.location.line, violation.location.column
        ));

        if !violation.code_snippet.is_empty() {
            output.push_str(&format!("     Code: {}\n", violation.code_snippet.trim()));
        }

        if let Some(suggestion) = &violation.remediation_suggestion {
            output.push_str(&format!("     Suggestion: {}\n", suggestion));
        }

        output
    }
}

impl StandardsEnforcer for DefaultStandardsEnforcer {
    fn enforce(&self, validation_result: &ValidationResult) -> StandardsEnforcementResult<EnforcementResult> {
        if validation_result.violations.is_empty() {
            return Ok(EnforcementResult::allowed(
                "No violations detected. Code generation allowed.".to_string(),
            ));
        }

        let action = self.determine_action(&validation_result.violations);
        let message = self.generate_error_message(&validation_result.violations);
        let suggestions = self.generate_remediation_suggestions(&validation_result.violations);

        let result = match action {
            EnforcementAction::Blocked => EnforcementResult::blocked(message, suggestions),
            EnforcementAction::Warned => EnforcementResult::warned(message, suggestions),
            _ => EnforcementResult::allowed(message),
        };

        Ok(result)
    }

    fn enforce_with_exceptions(
        &self,
        validation_result: &ValidationResult,
        workspace_id: &str,
    ) -> StandardsEnforcementResult<EnforcementResult> {
        if validation_result.violations.is_empty() {
            return Ok(EnforcementResult::allowed(
                "No violations detected. Code generation allowed.".to_string(),
            ));
        }

        // If no exception matcher is configured, fall back to regular enforcement
        let exception_matcher = match &self.exception_matcher {
            Some(matcher) => matcher,
            None => return self.enforce(validation_result),
        };

        // Check each violation for active exceptions
        let mut filtered_violations = Vec::new();
        let mut exceptions_applied = Vec::new();

        for violation in &validation_result.violations {
            match exception_matcher.find_exception_for_violation(violation, workspace_id) {
                Ok(Some(exception)) => {
                    // Exception applies to this violation
                    exceptions_applied.push((violation.clone(), exception));
                }
                Ok(None) => {
                    // No exception applies, keep the violation
                    filtered_violations.push(violation.clone());
                }
                Err(_) => {
                    // Error checking exceptions, keep the violation to be safe
                    filtered_violations.push(violation.clone());
                }
            }
        }

        // If all violations have exceptions, allow generation
        if filtered_violations.is_empty() {
            let message = if exceptions_applied.is_empty() {
                "No violations detected. Code generation allowed.".to_string()
            } else {
                format!(
                    "All {} violations have active exceptions. Code generation allowed.",
                    exceptions_applied.len()
                )
            };
            let mut result = EnforcementResult::allowed(message);
            for (_, exception) in &exceptions_applied {
                result = result.with_exception_applied(format!(
                    "Exception {} approved by {} for standard {}",
                    exception.id, exception.approver_id, exception.standard_id
                ));
            }
            return Ok(result);
        }

        // Otherwise, enforce based on remaining violations
        let action = self.determine_action(&filtered_violations);
        let message = self.generate_error_message_with_exceptions(&filtered_violations, &exceptions_applied);
        let suggestions = self.generate_remediation_suggestions(&filtered_violations);

        let mut result = match action {
            EnforcementAction::Blocked => EnforcementResult::blocked(message, suggestions),
            EnforcementAction::Warned => EnforcementResult::warned(message, suggestions),
            _ => EnforcementResult::allowed(message),
        };

        for (_, exception) in &exceptions_applied {
            result = result.with_exception_applied(format!(
                "Exception {} approved by {} for standard {}",
                exception.id, exception.approver_id, exception.standard_id
            ));
        }

        Ok(result)
    }

    fn should_block(&self, violations: &[StandardViolation]) -> bool {
        for violation in violations {
            let policy = self.get_policy_for_severity(violation.severity);
            if policy == EnforcementPolicy::Block {
                return true;
            }
        }
        false
    }

    fn generate_error_message(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report\n");
        output.push_str("============================\n\n");

        let (critical, warnings, info) = self.group_violations_by_severity(violations);

        // Report critical violations
        if !critical.is_empty() {
            output.push_str(&format!(
                "Critical Violations ({}):\n",
                critical.len()
            ));
            for (idx, violation) in critical.iter().enumerate() {
                output.push_str(&self.format_violation(violation, idx + 1));
            }
            output.push('\n');
        }

        // Report warnings
        if !warnings.is_empty() {
            output.push_str(&format!(
                "Warnings ({}):\n",
                warnings.len()
            ));
            for (idx, violation) in warnings.iter().enumerate() {
                output.push_str(&self.format_violation(violation, idx + 1));
            }
            output.push('\n');
        }

        // Report info
        if !info.is_empty() {
            output.push_str(&format!(
                "Information ({}):\n",
                info.len()
            ));
            for (idx, violation) in info.iter().enumerate() {
                output.push_str(&self.format_violation(violation, idx + 1));
            }
            output.push('\n');
        }

        // Add summary
        output.push_str(&format!(
            "Summary: {} total violations ({} critical, {} warnings, {} info)\n",
            violations.len(),
            critical.len(),
            warnings.len(),
            info.len()
        ));

        output
    }

    fn generate_error_message_with_exceptions(
        &self,
        violations: &[StandardViolation],
        exceptions: &[(StandardViolation, ApprovedExceptionRecord)],
    ) -> String {
        let mut output = String::new();
        output.push_str("Standards Enforcement Report\n");
        output.push_str("============================\n\n");

        // Report violations without exceptions
        if !violations.is_empty() {
            let (critical, warnings, info) = self.group_violations_by_severity(violations);

            if !critical.is_empty() {
                output.push_str(&format!(
                    "Critical Violations ({}):\n",
                    critical.len()
                ));
                for (idx, violation) in critical.iter().enumerate() {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
                output.push('\n');
            }

            if !warnings.is_empty() {
                output.push_str(&format!(
                    "Warnings ({}):\n",
                    warnings.len()
                ));
                for (idx, violation) in warnings.iter().enumerate() {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
                output.push('\n');
            }

            if !info.is_empty() {
                output.push_str(&format!(
                    "Information ({}):\n",
                    info.len()
                ));
                for (idx, violation) in info.iter().enumerate() {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
                output.push('\n');
            }
        }

        // Report violations with active exceptions
        if !exceptions.is_empty() {
            output.push_str(&format!(
                "Violations with Active Exceptions ({}):\n",
                exceptions.len()
            ));
            for (idx, (violation, exception)) in exceptions.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {} (EXCEPTION APPLIED)\n",
                    idx + 1, violation.standard_id, violation.message
                ));
                output.push_str(&format!(
                    "     File: {}, Line {}, Column {}\n",
                    violation.location.file, violation.location.line, violation.location.column
                ));
                output.push_str(&format!(
                    "     Exception Scope: {}\n",
                    exception.scope
                ));
                
                // Include expiration date for time-limited exceptions
                match &exception.duration {
                    crate::infrastructure::standards::exception_management::ExceptionDuration::Permanent => {
                        output.push_str("     Exception Duration: Permanent\n");
                    }
                    crate::infrastructure::standards::exception_management::ExceptionDuration::TimeLimited { expires_at } => {
                        output.push_str(&format!(
                            "     Exception Duration: Time-limited (expires: {})\n",
                            expires_at.format("%Y-%m-%d %H:%M:%S UTC")
                        ));
                    }
                }
                
                output.push_str(&format!(
                    "     Approved by: {}\n",
                    exception.approver_id
                ));
                if let Some(notes) = &exception.approval_notes {
                    output.push_str(&format!(
                        "     Approval Notes: {}\n",
                        notes
                    ));
                }
            }
            output.push('\n');
        }

        // Add summary
        output.push_str(&format!(
            "Summary: {} violations without exceptions, {} violations with active exceptions\n",
            violations.len(),
            exceptions.len()
        ));

        output
    }

    fn generate_remediation_suggestions(&self, violations: &[StandardViolation]) -> Vec<String> {
        let mut suggestions = Vec::new();
        let mut seen_suggestions = std::collections::HashSet::new();

        for violation in violations {
            if let Some(suggestion) = &violation.remediation_suggestion {
                if !seen_suggestions.contains(suggestion) {
                    suggestions.push(suggestion.clone());
                    seen_suggestions.insert(suggestion.clone());
                }
            }
        }

        suggestions
    }
}


