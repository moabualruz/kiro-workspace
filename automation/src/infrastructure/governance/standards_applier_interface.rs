//! Standards Applier Interface

use crate::infrastructure::governance::enterprise_models::{
    ComplianceReport, ComplianceStatus, GovernanceRule, Violation,
};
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
        _governance_rules: &[GovernanceRule],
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
