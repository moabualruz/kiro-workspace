#[cfg(test)]
mod tests {
    use super::*;
    use crate::boilerplate_management::{
        ConfigurationFile, ProjectStructure, SourceFile,
    };
    use crate::governance::enterprise_models::ComplianceStatus;

    fn create_test_project() -> GeneratedProject {
        GeneratedProject {
            root_path: "./test-project".to_string(),
            structure: ProjectStructure {
                root: "test-project".to_string(),
                directories: vec!["src".to_string(), "config".to_string()],
            },
            configuration_files: vec![
                ConfigurationFile {
                    path: "config/security.yaml".to_string(),
                    content: "# Security config".to_string(),
                },
                ConfigurationFile {
                    path: "config/compliance.yaml".to_string(),
                    content: "# Compliance config".to_string(),
                },
                ConfigurationFile {
                    path: "config/monitoring.yaml".to_string(),
                    content: "# Monitoring config".to_string(),
                },
            ],
            source_files: vec![],
            documentation_files: vec![],
            cicd_files: vec![],
            applied_standards: vec!["security".to_string(), "compliance".to_string()],
            compliance_status: crate::boilerplate_management::ComplianceStatus::Compliant,
        }
    }

    #[test]
    fn test_apply_standards_compliant() {
        let applier = StandardsApplier::new();
        let project = create_test_project();

        let report = applier.apply_standards(&project, "project-1").unwrap();
        assert_eq!(report.status, ComplianceStatus::Compliant);
        assert!(report.violations.is_empty());
    }

    #[test]
    fn test_apply_standards_missing_config() {
        let applier = StandardsApplier::new();
        let mut project = create_test_project();
        project.configuration_files.clear();

        let report = applier.apply_standards(&project, "project-1").unwrap();
        match report.status {
            ComplianceStatus::NonCompliant => {
                // Expected - has violations
            }
            _ => panic!("Expected non-compliant status"),
        }
        assert!(!report.violations.is_empty());
    }

    #[test]
    fn test_add_governance_rule() {
        let mut applier = StandardsApplier::new();
        let rule = GovernanceRule {
            id: "rule-1".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            category: "test".to_string(),
            enforced: true,
            severity: RuleSeverity::Warning,
            conditions: vec!["security".to_string()],
            remediation: "Fix it".to_string(),
        };

        applier.add_rule(rule);
        assert_eq!(applier.get_rules().len(), 1);
    }

    #[test]
    fn test_add_architectural_pattern() {
        let mut applier = StandardsApplier::new();
        let pattern = ArchitecturalPattern {
            id: "pattern-1".to_string(),
            name: "Layered Architecture".to_string(),
            description: "A layered architecture pattern".to_string(),
            category: "layered".to_string(),
            components: vec!["presentation".to_string(), "business".to_string()],
            best_practices: vec!["Separate concerns".to_string()],
            anti_patterns: vec!["God object".to_string()],
        };

        applier.add_pattern(pattern);
        assert_eq!(applier.get_patterns().len(), 1);
    }

    #[test]
    fn test_report_violations() {
        let applier = StandardsApplier::new();
        let violations = vec![
            Violation {
                id: "v1".to_string(),
                rule_id: "rule-1".to_string(),
                description: "Missing security config".to_string(),
                severity: RuleSeverity::Error,
                location: "config".to_string(),
                remediation: "Add security config".to_string(),
            },
            Violation {
                id: "v2".to_string(),
                rule_id: "rule-2".to_string(),
                description: "Missing logging".to_string(),
                severity: RuleSeverity::Warning,
                location: "src".to_string(),
                remediation: "Add logging".to_string(),
            },
        ];

        let report = applier.report_violations(&violations);
        assert!(report.contains_key("errors"));
        assert!(report.contains_key("warnings"));
    }
}

