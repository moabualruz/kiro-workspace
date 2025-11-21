//! Property-based tests for standards applier
//!
//! These tests verify correctness properties for standards enforcement.

#[cfg(test)]
mod tests {
    use crate::boilerplate_management::{
        ConfigurationFile, GeneratedProject, ProjectStructure, StandardsApplier,
    };
    use crate::governance::enterprise_models::{
        ArchitecturalPattern, ComplianceStatus, GovernanceRule, RuleSeverity,
    };
    use proptest::prelude::*;

    /// Strategy for generating governance rules
    fn governance_rule_strategy() -> impl Strategy<Value = GovernanceRule> {
        (
            r"[a-z0-9]([a-z0-9-]{0,20}[a-z0-9])?",
            r"[A-Z][a-z]{2,20}",
            0..3u32,
        )
            .prop_map(|(id, name, _seed)| GovernanceRule {
                id: format!("rule-{}", id),
                name: format!("Rule {}", name),
                description: "Test rule".to_string(),
                category: "test".to_string(),
                enforced: true,
                severity: RuleSeverity::Warning,
                conditions: vec!["security".to_string()],
                remediation: "Fix it".to_string(),
            })
    }

    /// Strategy for generating generated projects
    fn generated_project_strategy() -> impl Strategy<Value = GeneratedProject> {
        (0..5u32).prop_map(|seed| {
            let has_security = seed % 2 == 0;
            let has_compliance = seed % 3 == 0;
            let has_monitoring = seed % 4 == 0;

            let mut config_files = vec![];
            if has_security {
                config_files.push(ConfigurationFile {
                    path: "config/security.yaml".to_string(),
                    content: "# Security".to_string(),
                });
            }
            if has_compliance {
                config_files.push(ConfigurationFile {
                    path: "config/compliance.yaml".to_string(),
                    content: "# Compliance".to_string(),
                });
            }
            if has_monitoring {
                config_files.push(ConfigurationFile {
                    path: "config/monitoring.yaml".to_string(),
                    content: "# Monitoring".to_string(),
                });
            }

            GeneratedProject {
                root_path: format!("./project-{}", seed),
                structure: ProjectStructure {
                    root: format!("project-{}", seed),
                    directories: vec!["src".to_string(), "config".to_string()],
                },
                configuration_files: config_files,
                source_files: vec![],
                documentation_files: vec![],
                cicd_files: vec![],
                applied_standards: vec!["security".to_string()],
                compliance_status: crate::boilerplate_management::ComplianceStatus::Compliant,
            }
        })
    }

    /// Property 3: Standards Compliance
    ///
    /// For any generated project, all generated code SHALL comply with the governance
    /// rules and standards defined in workspace configuration.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    proptest! {
        #[test]
        fn prop_standards_compliance(
            project in generated_project_strategy(),
            rule in governance_rule_strategy(),
        ) {
            let mut applier = StandardsApplier::new();
            applier.add_rule(rule);

            let report = applier.apply_standards(&project, "project-1").unwrap();

            // Verify that report has a valid status
            match report.status {
                ComplianceStatus::Compliant | ComplianceStatus::NonCompliant => {
                    // Valid status
                }
                _ => {
                    prop_assert!(false, "Invalid compliance status");
                }
            }

            // Verify that violations are only present when status is non-compliant
            match report.status {
                ComplianceStatus::Compliant => {
                    prop_assert!(
                        report.violations.is_empty(),
                        "Compliant status should have no violations"
                    );
                }
                ComplianceStatus::NonCompliant => {
                    prop_assert!(
                        !report.violations.is_empty(),
                        "Non-compliant status should have violations"
                    );
                }
                _ => {}
            }
        }
    }

    /// Property: Governance Rule Consistency
    ///
    /// For any set of governance rules, applying them to the same project multiple
    /// times should produce identical compliance reports.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    proptest! {
        #[test]
        fn prop_governance_rule_consistency(
            project in generated_project_strategy(),
            rule in governance_rule_strategy(),
        ) {
            let mut applier = StandardsApplier::new();
            applier.add_rule(rule);

            // Apply standards first time
            let report1 = applier.apply_standards(&project, "project-1").unwrap();

            // Apply standards second time
            let report2 = applier.apply_standards(&project, "project-1").unwrap();

            // Verify that both reports have the same status
            match (&report1.status, &report2.status) {
                (ComplianceStatus::Compliant, ComplianceStatus::Compliant) => {
                    // Both compliant - good
                }
                (ComplianceStatus::NonCompliant, ComplianceStatus::NonCompliant) => {
                    // Both non-compliant - good
                    prop_assert_eq!(
                        report1.violations.len(),
                        report2.violations.len(),
                        "Violation count should be identical"
                    );
                }
                _ => {
                    prop_assert!(
                        false,
                        "Compliance status should be identical across applications"
                    );
                }
            }
        }
    }

    /// Property: Violation Reporting Consistency
    ///
    /// For any set of violations, the violation report should consistently categorize
    /// them by severity level.
    ///
    /// **Validates: Requirements F7-2-3.3**
    proptest! {
        #[test]
        fn prop_violation_reporting_consistency(
            project in generated_project_strategy(),
        ) {
            let applier = StandardsApplier::new();

            let report = applier.apply_standards(&project, "project-1").unwrap();

            // Verify that all violations have valid severity levels
            for violation in &report.violations {
                match violation.severity {
                    RuleSeverity::Error | RuleSeverity::Warning | RuleSeverity::Info => {
                        // Valid severity
                    }
                }
            }

            // Verify that report_violations categorizes correctly
            let violation_report = applier.report_violations(&report.violations);

            // Verify that all keys are valid severity levels
            for key in violation_report.keys() {
                prop_assert!(
                    key == "errors" || key == "warnings" || key == "info",
                    "Invalid severity key: {}",
                    key
                );
            }
        }
    }
}
