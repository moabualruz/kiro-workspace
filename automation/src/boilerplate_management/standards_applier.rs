//! Standards applier for enterprise boilerplates

use crate::boilerplate_management::{
    BoilerplateError, BoilerplateResult, GeneratedProject, ArchitecturalPatternEnforcer,
    ArchitecturalPatternDefinition,
};
use crate::governance::enterprise_models::{
    ArchitecturalPattern, ComplianceReport, ComplianceStatus, GovernanceRule, RuleSeverity,
    Violation,
};
use std::collections::HashMap;

/// Standards applier for enforcing governance rules
pub struct StandardsApplier {
    governance_rules: Vec<GovernanceRule>,
    architectural_patterns: Vec<ArchitecturalPattern>,
    pattern_enforcer: ArchitecturalPatternEnforcer,
}

impl StandardsApplier {
    /// Create a new standards applier
    pub fn new() -> Self {
        Self {
            governance_rules: Vec::new(),
            architectural_patterns: Vec::new(),
            pattern_enforcer: ArchitecturalPatternEnforcer::new(),
        }
    }

    /// Add a governance rule
    pub fn add_rule(&mut self, rule: GovernanceRule) {
        self.governance_rules.push(rule);
    }

    /// Add an architectural pattern
    pub fn add_pattern(&mut self, pattern: ArchitecturalPattern) {
        self.architectural_patterns.push(pattern);
    }

    /// Register an architectural pattern definition for enforcement
    pub fn register_pattern_definition(&mut self, pattern: ArchitecturalPatternDefinition) {
        self.pattern_enforcer.register_pattern(pattern);
    }

    /// Apply standards to a generated project
    pub fn apply_standards(
        &self,
        project: &GeneratedProject,
        project_id: &str,
    ) -> BoilerplateResult<ComplianceReport> {
        let mut violations = Vec::new();
        let mut warnings = Vec::new();
        let mut recommendations = Vec::new();

        // Check for required configuration files
        let required_configs = vec![
            "config/security.yaml",
            "config/compliance.yaml",
            "config/monitoring.yaml",
        ];

        for required_config in &required_configs {
            if !project
                .configuration_files
                .iter()
                .any(|f| f.path == *required_config)
            {
                violations.push(Violation {
                    id: format!("violation-{}", violations.len()),
                    rule_id: "required-config".to_string(),
                    description: format!("Missing required configuration file: {}", required_config),
                    severity: RuleSeverity::Error,
                    location: "project root".to_string(),
                    remediation: format!("Add {} to project configuration", required_config),
                });
            }
        }

        // Check for applied standards
        if project.applied_standards.is_empty() {
            warnings.push("No standards applied to project".to_string());
            recommendations.push("Consider applying security and compliance standards".to_string());
        }

        // Validate governance rules
        for rule in &self.governance_rules {
            if rule.enforced {
                // Check if rule conditions are met
                let rule_satisfied = self.check_rule_conditions(project, rule);
                if !rule_satisfied {
                    violations.push(Violation {
                        id: format!("violation-{}", violations.len()),
                        rule_id: rule.id.clone(),
                        description: format!("Governance rule '{}' not satisfied", rule.name),
                        severity: rule.severity.clone(),
                        location: "project structure".to_string(),
                        remediation: rule.remediation.clone(),
                    });
                }
            }
        }

        // Validate architectural patterns
        for applied_pattern in &project.applied_standards {
            if let Ok(dep_violations) = self.pattern_enforcer.validate_dependencies(project, applied_pattern) {
                for dep_viol in dep_violations {
                    violations.push(Violation {
                        id: format!("violation-{}", violations.len()),
                        rule_id: format!("pattern-{}", applied_pattern),
                        description: dep_viol.description,
                        severity: RuleSeverity::Error,
                        location: dep_viol.file_path,
                        remediation: dep_viol.remediation,
                    });
                }
            }
        }

        // Determine compliance status
        let status = if violations.is_empty() {
            ComplianceStatus::Compliant
        } else {
            ComplianceStatus::NonCompliant
        };

        Ok(ComplianceReport {
            id: format!("report-{}", project_id),
            project_id: project_id.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            status,
            violations,
            warnings,
            recommendations,
        })
    }

    /// Check if a governance rule's conditions are met
    fn check_rule_conditions(&self, project: &GeneratedProject, rule: &GovernanceRule) -> bool {
        // For now, we check if the project has applied standards
        // In a real implementation, this would evaluate the rule conditions
        if rule.conditions.is_empty() {
            return true;
        }

        // Check if any applied standards match the rule conditions
        for condition in &rule.conditions {
            if project.applied_standards.contains(condition) {
                return true;
            }
        }

        false
    }

    /// Get all governance rules
    pub fn get_rules(&self) -> &[GovernanceRule] {
        &self.governance_rules
    }

    /// Get all architectural patterns
    pub fn get_patterns(&self) -> &[ArchitecturalPattern] {
        &self.architectural_patterns
    }

    /// Validate compliance of a project
    pub fn validate_compliance(
        &self,
        project: &GeneratedProject,
        project_id: &str,
    ) -> BoilerplateResult<ComplianceReport> {
        self.apply_standards(project, project_id)
    }

    /// Report violations with guidance
    pub fn report_violations(
        &self,
        violations: &[Violation],
    ) -> HashMap<String, Vec<String>> {
        let mut report = HashMap::new();

        for violation in violations {
            let severity_key = match violation.severity {
                RuleSeverity::Error => "errors",
                RuleSeverity::Warning => "warnings",
                RuleSeverity::Info => "info",
            };

            report
                .entry(severity_key.to_string())
                .or_insert_with(Vec::new)
                .push(format!(
                    "{}: {} ({})",
                    violation.rule_id, violation.description, violation.remediation
                ));
        }

        report
    }
}

impl Default for StandardsApplier {
    fn default() -> Self {
        Self::new()
    }
}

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
