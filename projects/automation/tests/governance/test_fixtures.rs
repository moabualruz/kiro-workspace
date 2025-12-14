#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_test_governance_rule() {
        let rule = create_test_governance_rule();
        assert_eq!(rule.id, "rule-1");
        assert_eq!(rule.category, "security");
        assert_eq!(rule.severity, RuleSeverity::Error);
    }

    #[test]
    fn test_create_test_architectural_pattern() {
        let pattern = create_test_architectural_pattern();
        assert_eq!(pattern.id, "pattern-1");
        assert_eq!(pattern.category, "layered");
        assert_eq!(pattern.components.len(), 3);
    }

    #[test]
    fn test_create_test_audit_event() {
        let event = create_test_audit_event();
        assert_eq!(event.id, "event-1");
        assert_eq!(event.event_type, AuditEventType::DocumentUpload);
    }

    #[test]
    fn test_create_test_compliance_report() {
        let report = create_test_compliance_report();
        assert_eq!(report.project_id, "project-1");
        assert_eq!(report.status, ComplianceStatus::Compliant);
    }

    #[test]
    fn test_create_test_governance_rules() {
        let rules = create_test_governance_rules(3);
        assert_eq!(rules.len(), 3);
        assert_eq!(rules[0].id, "rule-0");
        assert_eq!(rules[1].id, "rule-1");
        assert_eq!(rules[2].id, "rule-2");
    }

    #[test]
    fn test_create_test_audit_events() {
        let events = create_test_audit_events(3);
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].id, "event-0");
        assert_eq!(events[1].id, "event-1");
        assert_eq!(events[2].id, "event-2");
    }
}

