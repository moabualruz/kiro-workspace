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

