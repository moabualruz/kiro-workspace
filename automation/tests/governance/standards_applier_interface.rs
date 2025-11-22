#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_standards_applier() {
        let applier = DefaultStandardsApplier::new();
        let rules = applier.get_governance_rules().await.unwrap();
        assert_eq!(rules.len(), 0);
    }

    #[tokio::test]
    async fn test_add_rule() {
        let applier = DefaultStandardsApplier::new();
        let rule = GovernanceRule {
            id: "rule-1".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            category: "test".to_string(),
            enforced: true,
            severity: crate::governance::enterprise_models::RuleSeverity::Warning,
            conditions: vec![],
            remediation: "Fix it".to_string(),
        };

        applier.add_rule(rule).await.unwrap();
        let rules = applier.get_governance_rules().await.unwrap();
        assert_eq!(rules.len(), 1);
    }

    #[tokio::test]
    async fn test_validate_compliance() {
        let applier = DefaultStandardsApplier::new();
        let project_content = HashMap::new();

        let report = applier
            .validate_compliance("project-1", &project_content)
            .await
            .unwrap();

        assert_eq!(report.project_id, "project-1");
        assert_eq!(report.status, ComplianceStatus::Compliant);
    }
}

