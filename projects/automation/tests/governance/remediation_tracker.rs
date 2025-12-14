#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remediation_record_creation() {
        let record = RemediationRecord::new("viol-001".to_string());

        assert_eq!(record.violation_id, "viol-001");
        assert_eq!(record.status, RemediationStatusType::Pending);
        assert_eq!(record.updated_by, "system");
        assert_eq!(record.notes, None);
    }

    #[test]
    fn test_remediation_record_update_status() {
        let mut record = RemediationRecord::new("viol-001".to_string());

        let result = record.update_status(
            RemediationStatusType::Resolved,
            "user1".to_string(),
            Some("Fixed".to_string()),
        );

        assert!(result.is_ok());
        assert_eq!(record.status, RemediationStatusType::Resolved);
        assert_eq!(record.updated_by, "user1");
        assert_eq!(record.notes, Some("Fixed".to_string()));
    }

    #[test]
    fn test_remediation_record_invalid_transition() {
        let mut record = RemediationRecord::new("viol-001".to_string());

        // First transition to Resolved
        record
            .update_status(
                RemediationStatusType::Resolved,
                "user1".to_string(),
                None,
            )
            .unwrap();

        // Try to transition from Resolved (should fail)
        let result = record.update_status(
            RemediationStatusType::Pending,
            "user1".to_string(),
            None,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_remediation_statistics_creation() {
        let stats = RemediationStatistics::new();

        assert_eq!(stats.total_violations, 0);
        assert_eq!(stats.total_resolved, 0);
        assert_eq!(stats.total_pending, 0);
        assert_eq!(stats.total_blocked, 0);
        assert_eq!(stats.avg_resolution_time, 0.0);
    }

    #[test]
    fn test_remediation_statistics_resolution_percentage() {
        let mut stats = RemediationStatistics {
            total_violations: 10,
            total_resolved: 5,
            total_pending: 3,
            total_blocked: 2,
            avg_resolution_time: 0.0,
            resolution_percentage: 0.0,
        };

        stats.calculate_resolution_percentage();

        assert_eq!(stats.resolution_percentage, 50.0);
    }

    #[test]
    fn test_remediation_statistics_resolution_percentage_zero_violations() {
        let mut stats = RemediationStatistics::new();
        stats.calculate_resolution_percentage();

        assert_eq!(stats.resolution_percentage, 100.0);
    }

    #[tokio::test]
    async fn test_tracker_track_remediation() {
        let tracker = DefaultRemediationTracker::new();

        let record = tracker
            .track_remediation("viol-001".to_string())
            .await
            .unwrap();

        assert_eq!(record.violation_id, "viol-001");
        assert_eq!(record.status, RemediationStatusType::Pending);
    }

    #[tokio::test]
    async fn test_tracker_update_status() {
        let tracker = DefaultRemediationTracker::new();

        tracker
            .track_remediation("viol-001".to_string())
            .await
            .unwrap();

        let result = tracker
            .update_status(
                "viol-001",
                RemediationStatusType::Resolved,
                "user1".to_string(),
                Some("Fixed".to_string()),
            )
            .await;

        assert!(result.is_ok());

        let record = tracker.get_status("viol-001").await.unwrap();
        assert!(record.is_some());
        assert_eq!(record.unwrap().status, RemediationStatusType::Resolved);
    }

    #[tokio::test]
    async fn test_tracker_get_status_not_found() {
        let tracker = DefaultRemediationTracker::new();

        let record = tracker.get_status("viol-999").await.unwrap();
        assert!(record.is_none());
    }

    #[tokio::test]
    async fn test_tracker_get_project_summary() {
        let tracker = DefaultRemediationTracker::new();

        tracker
            .track_remediation("viol-001".to_string())
            .await
            .unwrap();
        tracker
            .track_remediation("viol-002".to_string())
            .await
            .unwrap();

        tracker
            .update_status(
                "viol-001",
                RemediationStatusType::Resolved,
                "user1".to_string(),
                None,
            )
            .await
            .unwrap();

        let summary = tracker.get_project_summary("proj-001").await.unwrap();

        assert_eq!(summary.resolved, 1);
        assert_eq!(summary.pending, 1);
        assert_eq!(summary.blocked, 0);
        assert_eq!(summary.total(), 2);
    }

    #[tokio::test]
    async fn test_tracker_calculate_summary() {
        let tracker = DefaultRemediationTracker::new();

        tracker
            .track_remediation("viol-001".to_string())
            .await
            .unwrap();
        tracker
            .track_remediation("viol-002".to_string())
            .await
            .unwrap();

        tracker
            .update_status(
                "viol-001",
                RemediationStatusType::Resolved,
                "user1".to_string(),
                None,
            )
            .await
            .unwrap();

        let violations = vec![
            Violation {
                id: "viol-001".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-001".to_string(),
                severity: Severity::High,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
            Violation {
                id: "viol-002".to_string(),
                standard_id: "std-001".to_string(),
                rule_id: "rule-002".to_string(),
                severity: Severity::Medium,
                location: CodeLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                },
                message: "Test".to_string(),
                suggestion: None,
            },
        ];

        let summary = tracker.calculate_summary(&violations).await.unwrap();

        assert_eq!(summary.resolved, 1);
        assert_eq!(summary.pending, 1);
        assert_eq!(summary.blocked, 0);
    }

    #[tokio::test]
    async fn test_tracker_get_statistics() {
        let tracker = DefaultRemediationTracker::new();

        tracker
            .track_remediation("viol-001".to_string())
            .await
            .unwrap();
        tracker
            .track_remediation("viol-002".to_string())
            .await
            .unwrap();
        tracker
            .track_remediation("viol-003".to_string())
            .await
            .unwrap();

        tracker
            .update_status(
                "viol-001",
                RemediationStatusType::Resolved,
                "user1".to_string(),
                None,
            )
            .await
            .unwrap();

        tracker
            .update_status(
                "viol-003",
                RemediationStatusType::Blocked,
                "user1".to_string(),
                None,
            )
            .await
            .unwrap();

        let stats = tracker.get_statistics().await.unwrap();

        assert_eq!(stats.total_violations, 3);
        assert_eq!(stats.total_resolved, 1);
        assert_eq!(stats.total_pending, 1);
        assert_eq!(stats.total_blocked, 1);
        assert_eq!(stats.resolution_percentage, 33.333336);
    }
}

