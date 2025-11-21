//! Enterprise governance models

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Governance rule for enterprise standards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceRule {
    /// Unique identifier
    pub id: String,
    /// Rule name
    pub name: String,
    /// Rule description
    pub description: String,
    /// Rule category (security, compliance, quality, etc.)
    pub category: String,
    /// Whether rule is enforced
    pub enforced: bool,
    /// Rule severity (error, warning, info)
    pub severity: RuleSeverity,
    /// Rule conditions
    pub conditions: Vec<String>,
    /// Remediation guidance
    pub remediation: String,
}

/// Rule severity level
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RuleSeverity {
    /// Critical error that blocks generation
    Error,
    /// Warning that should be addressed
    Warning,
    /// Informational message
    Info,
}

/// Architectural pattern definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitecturalPattern {
    /// Pattern identifier
    pub id: String,
    /// Pattern name
    pub name: String,
    /// Pattern description
    pub description: String,
    /// Pattern category (layered, microservices, event-driven, etc.)
    pub category: String,
    /// Components in the pattern
    pub components: Vec<String>,
    /// Best practices for this pattern
    pub best_practices: Vec<String>,
    /// Anti-patterns to avoid
    pub anti_patterns: Vec<String>,
}

/// Audit event for compliance tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    /// Unique event identifier
    pub id: String,
    /// Event timestamp (ISO 8601)
    pub timestamp: String,
    /// Event type
    pub event_type: AuditEventType,
    /// Project identifier
    pub project_id: String,
    /// User who triggered the event
    pub user_id: String,
    /// Event details
    pub details: HashMap<String, String>,
    /// IP address (optional)
    pub ip_address: Option<String>,
}

/// Types of audit events
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AuditEventType {
    /// Document uploaded
    DocumentUpload,
    /// Document used in generation
    DocumentUsage,
    /// Project generated
    ProjectGeneration,
    /// Standards violation detected
    StandardsViolation,
    /// Compliance check performed
    ComplianceCheck,
    /// Access control event
    AccessControl,
}

/// Compliance report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    /// Report identifier
    pub id: String,
    /// Project identifier
    pub project_id: String,
    /// Report timestamp (ISO 8601)
    pub timestamp: String,
    /// Overall compliance status
    pub status: ComplianceStatus,
    /// Violations found
    pub violations: Vec<Violation>,
    /// Warnings
    pub warnings: Vec<String>,
    /// Recommendations
    pub recommendations: Vec<String>,
}

/// Compliance status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ComplianceStatus {
    /// Fully compliant
    Compliant,
    /// Has violations
    NonCompliant,
    /// Compliance check pending
    Pending,
}

/// Compliance violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    /// Violation identifier
    pub id: String,
    /// Violated rule
    pub rule_id: String,
    /// Violation description
    pub description: String,
    /// Severity level
    pub severity: RuleSeverity,
    /// Location in code (file path, line number)
    pub location: String,
    /// Remediation steps
    pub remediation: String,
}

/// Standards configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardsConfiguration {
    /// Configuration identifier
    pub id: String,
    /// Enabled standards
    pub enabled_standards: Vec<String>,
    /// Governance rules
    pub governance_rules: Vec<GovernanceRule>,
    /// Architectural patterns
    pub architectural_patterns: Vec<ArchitecturalPattern>,
    /// Custom configuration
    pub custom_config: HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_governance_rule_creation() {
        let rule = GovernanceRule {
            id: "rule-1".to_string(),
            name: "Security Rule".to_string(),
            description: "Enforce security standards".to_string(),
            category: "security".to_string(),
            enforced: true,
            severity: RuleSeverity::Error,
            conditions: vec!["has_authentication".to_string()],
            remediation: "Add authentication".to_string(),
        };

        assert_eq!(rule.id, "rule-1");
        assert_eq!(rule.severity, RuleSeverity::Error);
    }

    #[test]
    fn test_audit_event_creation() {
        let event = AuditEvent {
            id: "event-1".to_string(),
            timestamp: "2024-01-01T00:00:00Z".to_string(),
            event_type: AuditEventType::DocumentUpload,
            project_id: "project-1".to_string(),
            user_id: "user-1".to_string(),
            details: HashMap::new(),
            ip_address: Some("192.168.1.1".to_string()),
        };

        assert_eq!(event.event_type, AuditEventType::DocumentUpload);
    }

    #[test]
    fn test_compliance_report_creation() {
        let report = ComplianceReport {
            id: "report-1".to_string(),
            project_id: "project-1".to_string(),
            timestamp: "2024-01-01T00:00:00Z".to_string(),
            status: ComplianceStatus::Compliant,
            violations: vec![],
            warnings: vec![],
            recommendations: vec![],
        };

        assert_eq!(report.status, ComplianceStatus::Compliant);
    }
}
