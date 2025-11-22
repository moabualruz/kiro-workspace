//! Test fixtures for governance

use crate::infrastructure::governance::enterprise_models::{
    ArchitecturalPattern, AuditEvent, AuditEventType, ComplianceReport, ComplianceStatus,
    GovernanceRule, RuleSeverity, StandardsConfiguration, Violation,
};
use std::collections::HashMap;

/// Create a test governance rule
pub fn create_test_governance_rule() -> GovernanceRule {
    GovernanceRule {
        id: "rule-1".to_string(),
        name: "Security Rule".to_string(),
        description: "Enforce security standards".to_string(),
        category: "security".to_string(),
        enforced: true,
        severity: RuleSeverity::Error,
        conditions: vec!["has_authentication".to_string()],
        remediation: "Add authentication to the project".to_string(),
    }
}

/// Create a test architectural pattern
pub fn create_test_architectural_pattern() -> ArchitecturalPattern {
    ArchitecturalPattern {
        id: "pattern-1".to_string(),
        name: "Layered Architecture".to_string(),
        description: "Traditional layered architecture pattern".to_string(),
        category: "layered".to_string(),
        components: vec![
            "presentation".to_string(),
            "business".to_string(),
            "persistence".to_string(),
        ],
        best_practices: vec![
            "Separate concerns".to_string(),
            "Use dependency injection".to_string(),
        ],
        anti_patterns: vec!["Circular dependencies".to_string()],
    }
}

/// Create a test audit event
pub fn create_test_audit_event() -> AuditEvent {
    AuditEvent {
        id: "event-1".to_string(),
        timestamp: "2024-01-01T00:00:00Z".to_string(),
        event_type: AuditEventType::DocumentUpload,
        project_id: "project-1".to_string(),
        user_id: "user-1".to_string(),
        details: {
            let mut details = HashMap::new();
            details.insert("document_id".to_string(), "doc-1".to_string());
            details
        },
        ip_address: Some("192.168.1.1".to_string()),
    }
}

/// Create a test compliance violation
pub fn create_test_violation() -> Violation {
    Violation {
        id: "violation-1".to_string(),
        rule_id: "rule-1".to_string(),
        description: "Missing authentication".to_string(),
        severity: RuleSeverity::Error,
        location: "src/main.rs:42".to_string(),
        remediation: "Add authentication middleware".to_string(),
    }
}

/// Create a test compliance report
pub fn create_test_compliance_report() -> ComplianceReport {
    ComplianceReport {
        id: "report-1".to_string(),
        project_id: "project-1".to_string(),
        timestamp: "2024-01-01T00:00:00Z".to_string(),
        status: ComplianceStatus::Compliant,
        violations: vec![],
        warnings: vec![],
        recommendations: vec!["Add logging".to_string()],
    }
}

/// Create a test standards configuration
pub fn create_test_standards_configuration() -> StandardsConfiguration {
    StandardsConfiguration {
        id: "config-1".to_string(),
        enabled_standards: vec!["security".to_string(), "logging".to_string()],
        governance_rules: vec![create_test_governance_rule()],
        architectural_patterns: vec![create_test_architectural_pattern()],
        custom_config: {
            let mut config = HashMap::new();
            config.insert("log_level".to_string(), "info".to_string());
            config
        },
    }
}

/// Create multiple test governance rules
pub fn create_test_governance_rules(count: usize) -> Vec<GovernanceRule> {
    (0..count)
        .map(|i| {
            let mut rule = create_test_governance_rule();
            rule.id = format!("rule-{}", i);
            rule.name = format!("Rule {}", i);
            rule
        })
        .collect()
}

/// Create multiple test audit events
pub fn create_test_audit_events(count: usize) -> Vec<AuditEvent> {
    (0..count)
        .map(|i| {
            let mut event = create_test_audit_event();
            event.id = format!("event-{}", i);
            event
        })
        .collect()
}

