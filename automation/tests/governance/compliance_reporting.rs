#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remediation_status_creation() {
        let status = RemediationStatus::new();
        assert_eq!(status.resolved, 0);
        assert_eq!(status.pending, 0);
        assert_eq!(status.blocked, 0);
        assert_eq!(status.total(), 0);
    }

    #[test]
    fn test_remediation_status_total() {
        let status = RemediationStatus {
            resolved: 5,
            pending: 3,
            blocked: 2,
        };
        assert_eq!(status.total(), 10);
    }

    #[test]
    fn test_compliance_report_creation() {
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        assert_eq!(report.id, "report-1");
        assert_eq!(report.generated_by, "admin");
        assert_eq!(report.total_violations(), 0);
        assert_eq!(report.overall_compliance, 100.0);
    }

    #[test]
    fn test_compliance_snapshot_creation() {
        let snapshot = ComplianceSnapshot::new("project-1".to_string());
        assert_eq!(snapshot.project_id, "project-1");
        assert_eq!(snapshot.compliance_percentage, 100.0);
        assert_eq!(snapshot.violation_count, 0);
    }

    #[test]
    fn test_date_range_contains() {
        let now = Utc::now();
        let start = now - Duration::days(1);
        let end = now + Duration::days(1);
        let range = DateRange::new(start, end);

        assert!(range.contains(now));
        assert!(range.contains(start));
        assert!(range.contains(end));
        assert!(!range.contains(start - Duration::days(1)));
        assert!(!range.contains(end + Duration::days(1)));
    }

    #[test]
    fn test_severity_ordering() {
        assert!(Severity::Critical > Severity::High);
        assert!(Severity::High > Severity::Medium);
        assert!(Severity::Medium > Severity::Low);
        assert!(Severity::Low > Severity::Info);
    }

    #[test]
    fn test_time_granularity_duration() {
        assert_eq!(TimeGranularity::Daily.duration(), Duration::days(1));
        assert_eq!(TimeGranularity::Weekly.duration(), Duration::weeks(1));
        assert_eq!(TimeGranularity::Monthly.duration(), Duration::days(30));
    }

    #[test]
    fn test_audit_event_creation() {
        let details = serde_json::json!({
            "project": "test-project",
            "violations": 5
        });

        let event = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);
        assert_eq!(event.user, "user1");
        assert_eq!(event.action, "enforcement");
        assert_eq!(event.previous_hash, None);
    }

    #[test]
    fn test_audit_event_hash_calculation() {
        let details = serde_json::json!({
            "project": "test-project"
        });

        let mut event = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);
        event.calculate_hash();

        assert!(!event.hash.is_empty());
        assert_eq!(event.hash.len(), 64); // SHA256 hex is 64 chars
    }

    #[test]
    fn test_retention_policy_creation() {
        let policy = RetentionPolicy::new(90);
        assert_eq!(policy.retention_days, 90);
        assert!(!policy.archive_enabled);
    }

    #[test]
    fn test_retention_policy_should_delete() {
        let policy = RetentionPolicy::new(30);
        let old_timestamp = Utc::now() - Duration::days(60);
        let recent_timestamp = Utc::now() - Duration::days(10);

        assert!(policy.should_delete(old_timestamp));
        assert!(!policy.should_delete(recent_timestamp));
    }
}

