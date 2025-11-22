#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{CodeLocation, StandardViolation};

    fn create_test_entry(
        standard_id: &str,
        workspace_id: &str,
        file: &str,
        correlation_id: &str,
    ) -> AuditLogEntry {
        AuditLogEntry::new(
            standard_id.to_string(),
            format!("Standard {}", standard_id),
            workspace_id.to_string(),
            file.to_string(),
            correlation_id.to_string(),
        )
    }

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
    ) -> StandardViolation {
        StandardViolation::new(
            standard_id.to_string(),
            format!("Standard {}", standard_id),
            "rule-1".to_string(),
            severity,
            CodeLocation::new(
                "src/main.rs".to_string(),
                42,
                10,
                "let x = 5;".to_string(),
            ),
            "Test violation".to_string(),
            "let myVar = 5;".to_string(),
        )
    }

    #[test]
    fn test_log_enforcement() {
        let mut auditor = InMemoryAuditor::new();
        let entry = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-123");

        let result = auditor.log_enforcement(entry);
        assert!(result.is_ok());
        assert_eq!(auditor.entry_count(), 1);
    }

    #[test]
    fn test_query_by_standard() {
        let mut auditor = InMemoryAuditor::new();
        let now = Utc::now();
        let range = DateRange::new(now - chrono::Duration::days(1), now + chrono::Duration::days(1));

        let entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
        let entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");

        auditor.log_enforcement(entry1).unwrap();
        auditor.log_enforcement(entry2).unwrap();

        let results = auditor.query_by_standard("naming", &range).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].standard_id, "naming");
    }

    #[test]
    fn test_query_by_severity() {
        let mut auditor = InMemoryAuditor::new();
        let now = Utc::now();
        let range = DateRange::new(now - chrono::Duration::days(1), now + chrono::Duration::days(1));

        let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
        let violation1 = create_test_violation("naming", ViolationSeverity::Critical);
        entry1 = entry1.with_violations(vec![violation1]);

        let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
        let violation2 = create_test_violation("formatting", ViolationSeverity::Warning);
        entry2 = entry2.with_violations(vec![violation2]);

        auditor.log_enforcement(entry1).unwrap();
        auditor.log_enforcement(entry2).unwrap();

        let critical_results = auditor.query_by_severity(ViolationSeverity::Critical, &range).unwrap();
        assert_eq!(critical_results.len(), 1);

        let warning_results = auditor.query_by_severity(ViolationSeverity::Warning, &range).unwrap();
        assert_eq!(warning_results.len(), 1);
    }

    #[test]
    fn test_query_by_project() {
        let mut auditor = InMemoryAuditor::new();
        let now = Utc::now();
        let range = DateRange::new(now - chrono::Duration::days(1), now + chrono::Duration::days(1));

        let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
        entry1 = entry1.with_project("project-1".to_string());

        let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
        entry2 = entry2.with_project("project-2".to_string());

        auditor.log_enforcement(entry1).unwrap();
        auditor.log_enforcement(entry2).unwrap();

        let results = auditor.query_by_project("project-1", &range).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].project_id, Some("project-1".to_string()));
    }

    #[test]
    fn test_query_by_date_range() {
        let mut auditor = InMemoryAuditor::new();
        let now = Utc::now();

        let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
        entry1.timestamp = now - chrono::Duration::days(5);

        let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
        entry2.timestamp = now;

        auditor.log_enforcement(entry1).unwrap();
        auditor.log_enforcement(entry2).unwrap();

        // Query for last 2 days
        let range = DateRange::new(now - chrono::Duration::days(2), now);
        let results = auditor.query_by_date_range(&range).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].correlation_id, "corr-2");
    }

    #[test]
    fn test_compliance_metrics() {
        let mut auditor = InMemoryAuditor::new();
        let now = Utc::now();
        let range = DateRange::new(now - chrono::Duration::days(1), now + chrono::Duration::days(1));

        let mut entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
        let violation1 = create_test_violation("naming", ViolationSeverity::Critical);
        entry1 = entry1.with_violations(vec![violation1]);
        entry1 = entry1.with_action(EnforcementAction::Blocked);

        let mut entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");
        let violation2 = create_test_violation("formatting", ViolationSeverity::Warning);
        entry2 = entry2.with_violations(vec![violation2]);
        entry2 = entry2.with_action(EnforcementAction::Warned);

        auditor.log_enforcement(entry1).unwrap();
        auditor.log_enforcement(entry2).unwrap();

        let metrics = auditor.get_compliance_metrics(&range).unwrap();
        assert_eq!(metrics.total_enforcements, 2);
        assert_eq!(metrics.total_violations, 2);
        assert_eq!(metrics.critical_violations, 1);
        assert_eq!(metrics.warning_violations, 1);
        assert_eq!(metrics.blocked_generations, 1);
        assert_eq!(metrics.approved_generations, 1);
        assert_eq!(metrics.compliance_percentage, 50.0);
    }

    #[test]
    fn test_get_all_entries() {
        let mut auditor = InMemoryAuditor::new();

        let entry1 = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
        let entry2 = create_test_entry("formatting", "workspace-1", "src/lib.rs", "corr-2");

        auditor.log_enforcement(entry1).unwrap();
        auditor.log_enforcement(entry2).unwrap();

        let all_entries = auditor.get_all_entries().unwrap();
        assert_eq!(all_entries.len(), 2);
    }

    #[test]
    fn test_clear() {
        let mut auditor = InMemoryAuditor::new();

        let entry = create_test_entry("naming", "workspace-1", "src/main.rs", "corr-1");
        auditor.log_enforcement(entry).unwrap();
        assert_eq!(auditor.entry_count(), 1);

        auditor.clear().unwrap();
        assert_eq!(auditor.entry_count(), 0);
    }

    #[test]
    fn test_date_range_contains() {
        let now = Utc::now();
        let range = DateRange::new(now - chrono::Duration::days(1), now + chrono::Duration::days(1));

        assert!(range.contains(now));
        assert!(range.contains(now - chrono::Duration::hours(12)));
        assert!(!range.contains(now - chrono::Duration::days(2)));
    }
}

