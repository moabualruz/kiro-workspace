#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_violation_severity_blocks_generation() {
        assert!(ViolationSeverity::Critical.blocks_generation());
        assert!(ViolationSeverity::Error.blocks_generation());
        assert!(!ViolationSeverity::Warning.blocks_generation());
        assert!(!ViolationSeverity::Info.blocks_generation());
    }

    #[test]
    fn test_violation_severity_display() {
        assert_eq!(ViolationSeverity::Critical.to_string(), "critical");
        assert_eq!(ViolationSeverity::Error.to_string(), "error");
        assert_eq!(ViolationSeverity::Warning.to_string(), "warning");
        assert_eq!(ViolationSeverity::Info.to_string(), "info");
    }

    #[test]
    fn test_code_location_creation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        assert_eq!(location.file, "src/main.rs");
        assert_eq!(location.line, 42);
        assert_eq!(location.column, 10);
    }

    #[test]
    fn test_standard_violation_creation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        let violation = StandardViolation::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "camel-case".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let myVar = 5;".to_string(),
        );

        assert_eq!(violation.standard_id, "naming");
        assert_eq!(violation.severity, ViolationSeverity::Warning);
        assert_eq!(violation.remediation_suggestion, None);
    }

    #[test]
    fn test_standard_violation_with_remediation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        let violation = StandardViolation::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "camel-case".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let myVar = 5;".to_string(),
        )
        .with_remediation("Rename to myVar".to_string());

        assert_eq!(
            violation.remediation_suggestion,
            Some("Rename to myVar".to_string())
        );
    }

    #[test]
    fn test_validation_result_tracking() {
        let mut result = ValidationResult::new();
        assert!(result.is_valid());
        assert!(!result.has_blocking_violations());

        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        let violation = StandardViolation::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "camel-case".to_string(),
            ViolationSeverity::Critical,
            location,
            "Variable names must use camelCase".to_string(),
            "let myVar = 5;".to_string(),
        );

        result.add_violation(violation);
        assert!(!result.is_valid());
        assert!(result.has_blocking_violations());
        assert!(result.has_critical);
        assert_eq!(result.total_violations, 1);
    }

    #[test]
    fn test_enforcement_action_display() {
        assert_eq!(EnforcementAction::Blocked.to_string(), "blocked");
        assert_eq!(EnforcementAction::Warned.to_string(), "warned");
        assert_eq!(EnforcementAction::Reported.to_string(), "reported");
        assert_eq!(EnforcementAction::AutoFixed.to_string(), "auto_fixed");
    }

    #[test]
    fn test_enforcement_result_creation() {
        let result = EnforcementResult::blocked(
            "Generation blocked".to_string(),
            vec!["Fix naming".to_string()],
        );
        assert!(!result.allowed);
        assert_eq!(result.action, EnforcementAction::Blocked);
        assert_eq!(result.suggestions.len(), 1);
    }

    #[test]
    fn test_audit_log_entry_creation() {
        let entry = AuditLogEntry::new(
            "naming".to_string(),
            "Naming Conventions".to_string(),
            "workspace-1".to_string(),
            "src/main.rs".to_string(),
            "corr-123".to_string(),
        );

        assert_eq!(entry.standard_id, "naming");
        assert_eq!(entry.workspace_id, "workspace-1");
        assert_eq!(entry.violation_count, 0);
    }

    #[test]
    fn test_audit_event_type_display() {
        assert_eq!(AuditEventType::StandardsEnforced.to_string(), "standards_enforced");
        assert_eq!(AuditEventType::GenerationBlocked.to_string(), "generation_blocked");
    }
}

