use crate::standards::enforcement_config::{EnforcementConfig, EnforcementPolicy};
use crate::standards::enforcement_types::{
    EnforcementAction, EnforcementResult, StandardViolation, ValidationResult, ViolationSeverity,
};
use crate::standards::errors::StandardsEnforcementResult;

/// Trait for enforcing standards and making enforcement decisions
pub trait StandardsEnforcer: Send + Sync {
    /// Enforce standards based on validation result and policy
    fn enforce(&self, validation_result: &ValidationResult) -> StandardsEnforcementResult<EnforcementResult>;

    /// Determine if generation should be blocked based on violations
    fn should_block(&self, violations: &[StandardViolation]) -> bool;

    /// Generate a formatted error message for violations
    fn generate_error_message(&self, violations: &[StandardViolation]) -> String;

    /// Generate remediation suggestions for violations
    fn generate_remediation_suggestions(&self, violations: &[StandardViolation]) -> Vec<String>;
}

/// Default implementation of StandardsEnforcer using enforcement policies
pub struct DefaultStandardsEnforcer {
    config: EnforcementConfig,
}

impl DefaultStandardsEnforcer {
    /// Create a new DefaultStandardsEnforcer with the given configuration
    pub fn new(config: EnforcementConfig) -> Self {
        Self { config }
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
}
