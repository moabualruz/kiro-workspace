//! Standards Applier Interface

use crate::governance::enterprise_models::{ComplianceReport, ComplianceStatus, GovernanceRule, Violation};
use async_trait::async_trait;
use std::collections::HashMap;

/// Result type for standards operations
pub type StandardsResult<T> = Result<T, StandardsError>;

/// Standards applier error
#[derive(Debug, Clone)]
pub enum StandardsError {
    /// Rule not found
    RuleNotFound(String),
    /// Validation failed
    ValidationFailed(String),
    /// Application failed
    ApplicationFailed(String),
    /// Configuration error
    ConfigurationError(String),
}

impl std::fmt::Display for StandardsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StandardsError::RuleNotFound(msg) => write!(f, "Rule not found: {}", msg),
            StandardsError::ValidationFailed(msg) => write!(f, "Validation failed: {}", msg),
            StandardsError::ApplicationFailed(msg) => write!(f, "Application failed: {}", msg),
            StandardsError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
        }
    }
}

impl std::error::Error for StandardsError {}

/// Standards applier trait
#[async_trait]
pub trait StandardsApplier: Send + Sync {
    /// Apply standards to a project
    async fn apply_standards(
        &self,
        project_id: &str,
        project_content: &HashMap<String, String>,
        governance_rules: &[GovernanceRule],
    ) -> StandardsResult<ComplianceReport>;

    /// Validate compliance
    async fn validate_compliance(
        &self,
        project_id: &str,
        project_content: &HashMap<String, String>,
    ) -> StandardsResult<ComplianceReport>;

    /// Get governance rules
    async fn get_governance_rules(&self) -> StandardsResult<Vec<GovernanceRule>>;

    /// Report violations
    async fn report_violations(
        &self,
        project_id: &str,
        violations: &[Violation],
    ) -> StandardsResult<()>;
}

/// Default standards applier implementation
pub struct DefaultStandardsApplier {
    rules: std::sync::Arc<tokio::sync::Mutex<Vec<GovernanceRule>>>,
}

impl DefaultStandardsApplier {
    /// Create new standards applier
    pub fn new() -> Self {
        Self {
            rules: std::sync::Arc::new(tokio::sync::Mutex::new(Vec::new())),
        }
    }

    /// Add a governance rule
    pub async fn add_rule(&self, rule: GovernanceRule) -> StandardsResult<()> {
        let mut rules = self.rules.lock().await;
        rules.push(rule);
        Ok(())
    }
}

impl Default for DefaultStandardsApplier {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StandardsApplier for DefaultStandardsApplier {
    async fn apply_standards(
        &self,
        project_id: &str,
        _project_content: &HashMap<String, String>,
        governance_rules: &[GovernanceRule],
    ) -> StandardsResult<ComplianceReport> {
        let violations = Vec::new();

        Ok(ComplianceReport {
            id: format!("report-{}", project_id),
            project_id: project_id.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            status: if violations.is_empty() {
                ComplianceStatus::Compliant
            } else {
                ComplianceStatus::NonCompliant
            },
            violations,
            warnings: vec![],
            recommendations: vec![],
        })
    }

    async fn validate_compliance(
        &self,
        project_id: &str,
        _project_content: &HashMap<String, String>,
    ) -> StandardsResult<ComplianceReport> {
        Ok(ComplianceReport {
            id: format!("report-{}", project_id),
            project_id: project_id.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            status: ComplianceStatus::Compliant,
            violations: vec![],
            warnings: vec![],
            recommendations: vec![],
        })
    }

    async fn get_governance_rules(&self) -> StandardsResult<Vec<GovernanceRule>> {
        let rules = self.rules.lock().await;
        Ok(rules.clone())
    }

    async fn report_violations(
        &self,
        _project_id: &str,
        _violations: &[Violation],
    ) -> StandardsResult<()> {
        Ok(())
    }
}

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
