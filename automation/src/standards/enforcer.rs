use crate::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use crate::standards::enforcement_types::{
    EnforcementAction, EnforcementResult, StandardViolation, ValidationResult, ViolationSeverity,
};
use crate::standards::errors::StandardsEnforcementResult;
use crate::standards::exception_management::{ApprovedExceptionRecord, ExceptionMatcher};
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
                    crate::standards::exception_management::ExceptionDuration::Permanent => {
                        output.push_str("     Exception Duration: Permanent\n");
                    }
                    crate::standards::exception_management::ExceptionDuration::TimeLimited { expires_at } => {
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
