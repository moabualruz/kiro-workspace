#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correction_suggestion_deterministic() {
        let suggestion = CorrectionSuggestion::deterministic(
            "Rename to camelCase".to_string(),
            "let myVariable = 5;".to_string(),
            "Use camelCase for variable names".to_string(),
        );

        assert!(suggestion.is_deterministic);
        assert_eq!(
            suggestion.corrected_code,
            Some("let myVariable = 5;".to_string())
        );
    }

    #[test]
    fn test_correction_suggestion_guidance_only() {
        let suggestion = CorrectionSuggestion::guidance_only(
            "Reduce complexity".to_string(),
            "Break this function into smaller functions".to_string(),
        );

        assert!(!suggestion.is_deterministic);
        assert_eq!(suggestion.corrected_code, None);
    }

    #[test]
    fn test_violation_creation() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let violation = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        assert_eq!(violation.rule_id, "naming-camel");
        assert_eq!(violation.severity, ViolationSeverity::Warning);
        assert_eq!(violation.suggestion, None);
    }

    #[test]
    fn test_violation_with_suggestion() {
        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let suggestion = CorrectionSuggestion::deterministic(
            "Rename to camelCase".to_string(),
            "let myVar = 5;".to_string(),
            "Use camelCase for variable names".to_string(),
        );

        let violation = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        )
        .with_suggestion(suggestion);

        assert!(violation.suggestion.is_some());
        assert!(violation.suggestion.unwrap().is_deterministic);
    }

    #[test]
    fn test_violation_report_creation() {
        let mut report = ViolationReport::new();
        assert_eq!(report.total_violations, 0);
        assert!(!report.has_blocking_violations());

        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let violation = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        report.add_violation(violation);
        assert_eq!(report.total_violations, 1);
        assert!(!report.has_blocking_violations());
    }

    #[test]
    fn test_violation_report_critical_violations() {
        let mut report = ViolationReport::new();

        let location = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let violation = Violation::new(
            "security-sql-injection".to_string(),
            "SQL Injection Prevention".to_string(),
            ViolationSeverity::Critical,
            location,
            "Potential SQL injection vulnerability".to_string(),
            "let query = `SELECT * FROM users WHERE id = ${id}`;".to_string(),
        );

        report.add_violation(violation);
        assert!(report.has_critical_violations);
        assert!(report.has_blocking_violations());
    }

    #[test]
    fn test_violation_report_grouping() {
        let mut report = ViolationReport::new();

        let location1 = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let location2 = CodeLocation::new(
            "src/utils.rs".to_string(),
            15,
            5,
            "let AnotherVar = 10;".to_string(),
        );

        let violation1 = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location1,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        let violation2 = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location2,
            "Variable names must use camelCase".to_string(),
            "let AnotherVar = 10;".to_string(),
        );

        report.add_violation(violation1);
        report.add_violation(violation2);

        assert_eq!(report.violations_by_file.len(), 2);
        assert_eq!(report.violations_by_rule.len(), 1);
        assert_eq!(report.violations_for_file("src/main.rs").len(), 1);
        assert_eq!(report.violations_for_rule("naming-camel").len(), 2);
    }

    #[test]
    fn test_standards_validation_config_creation() {
        let config = StandardsValidationConfig::new("1.0.0".to_string());
        assert_eq!(config.version, "1.0.0");
        assert!(config.enabled);
    }

    #[test]
    fn test_standards_validation_config_critical_rules() {
        let config = StandardsValidationConfig::new("1.0.0".to_string())
            .mark_critical("security-*".to_string());

        assert!(config.is_critical_rule("security-sql-injection"));
        assert!(config.is_critical_rule("security-xss"));
        assert!(!config.is_critical_rule("naming-camel"));
    }

    #[test]
    fn test_violation_report_sort_by_severity() {
        let mut report = ViolationReport::new();

        let location1 = CodeLocation::new(
            "src/main.rs".to_string(),
            42,
            10,
            "let MyVar = 5;".to_string(),
        );

        let location2 = CodeLocation::new(
            "src/main.rs".to_string(),
            10,
            5,
            "let AnotherVar = 10;".to_string(),
        );

        let violation1 = Violation::new(
            "naming-camel".to_string(),
            "Camel Case Naming".to_string(),
            ViolationSeverity::Warning,
            location1,
            "Variable names must use camelCase".to_string(),
            "let MyVar = 5;".to_string(),
        );

        let violation2 = Violation::new(
            "security-sql".to_string(),
            "SQL Injection".to_string(),
            ViolationSeverity::Critical,
            location2,
            "Potential SQL injection".to_string(),
            "let query = `SELECT * FROM users WHERE id = ${id}`;".to_string(),
        );

        report.add_violation(violation1);
        report.add_violation(violation2);

        report.sort_by_severity_and_location();

        // Critical should come first
        assert_eq!(report.violations[0].severity, ViolationSeverity::Critical);
        assert_eq!(report.violations[1].severity, ViolationSeverity::Warning);
    }
}

