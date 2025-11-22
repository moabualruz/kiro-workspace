#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_integrity_issue_creation() {
        let issue = IntegrityIssue {
            issue_type: IntegrityIssueType::InvalidSyntax,
            severity: IntegritySeverity::High,
            template_name: "test-template".to_string(),
            description: "Test issue".to_string(),
            remediation: "Fix it".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        assert_eq!(issue.issue_type, IntegrityIssueType::InvalidSyntax);
        assert_eq!(issue.severity, IntegritySeverity::High);
    }

    #[test]
    fn test_integrity_check_result_add_issue() {
        let mut result = IntegrityCheckResult::new();
        let issue = IntegrityIssue {
            issue_type: IntegrityIssueType::Corrupted,
            severity: IntegritySeverity::Critical,
            template_name: "test".to_string(),
            description: "Corrupted".to_string(),
            remediation: "Restore".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        result.add_issue(issue);

        assert_eq!(result.total_issues, 1);
        assert_eq!(result.critical_count, 1);
        assert!(!result.passed);
    }

    #[test]
    fn test_balanced_braces() {
        assert!(TemplateSyntaxValidator::check_balanced_braces(
            "{ [ ( ) ] }"
        ));
        assert!(!TemplateSyntaxValidator::check_balanced_braces("{ [ ( ] }"));
        assert!(!TemplateSyntaxValidator::check_balanced_braces("{ [ ( ) }"));
    }

    #[test]
    fn test_template_syntax_validator_empty_file() {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(b"").unwrap();

        let issues = TemplateSyntaxValidator::validate_syntax(file.path(), "test-template");
        assert!(!issues.is_empty());
        assert_eq!(issues[0].issue_type, IntegrityIssueType::InvalidSyntax);
    }

    #[test]
    fn test_template_syntax_validator_valid_file() {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(b"{{ template content }}").unwrap();

        let issues = TemplateSyntaxValidator::validate_syntax(file.path(), "test-template");
        assert!(issues.is_empty());
    }

    #[test]
    fn test_integrity_severity_ordering() {
        assert!(IntegritySeverity::Low < IntegritySeverity::Medium);
        assert!(IntegritySeverity::Medium < IntegritySeverity::High);
        assert!(IntegritySeverity::High < IntegritySeverity::Critical);
    }

    #[test]
    fn test_integrity_issue_type_display() {
        assert_eq!(
            IntegrityIssueType::InvalidSyntax.to_string(),
            "Invalid Syntax"
        );
        assert_eq!(IntegrityIssueType::Corrupted.to_string(), "Corrupted");
    }
}

