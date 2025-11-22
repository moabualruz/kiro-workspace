#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_create_audit_trail() {
        let temp_dir = TempDir::new().unwrap();
        let trail = CollaborationAuditTrail::new(temp_dir.path().join("collab_audit.jsonl"), 30);

        assert!(trail.is_ok());
    }

    #[test]
    fn test_record_event() {
        let temp_dir = TempDir::new().unwrap();
        let mut trail =
            CollaborationAuditTrail::new(temp_dir.path().join("collab_audit.jsonl"), 30).unwrap();

        let entry = CollaborationAuditEntry::new(
            CollaborationEventType::UpdateSubmitted,
            "project1",
            "user-entity",
            "dev1",
        )
        .with_reason("Adding user entity".to_string());

        trail.record(entry).unwrap();
        assert_eq!(trail.all_entries().len(), 1);
    }

    #[test]
    fn test_entries_for_project() {
        let temp_dir = TempDir::new().unwrap();
        let mut trail =
            CollaborationAuditTrail::new(temp_dir.path().join("collab_audit.jsonl"), 30).unwrap();

        trail
            .record(CollaborationAuditEntry::new(
                CollaborationEventType::UpdateSubmitted,
                "project1",
                "user-entity",
                "dev1",
            ))
            .unwrap();

        trail
            .record(CollaborationAuditEntry::new(
                CollaborationEventType::UpdateSubmitted,
                "project2",
                "order-entity",
                "dev2",
            ))
            .unwrap();

        let project1_entries = trail.entries_for_project("project1");
        assert_eq!(project1_entries.len(), 1);
    }

    #[test]
    fn test_entries_by_actor() {
        let temp_dir = TempDir::new().unwrap();
        let mut trail =
            CollaborationAuditTrail::new(temp_dir.path().join("collab_audit.jsonl"), 30).unwrap();

        trail
            .record(CollaborationAuditEntry::new(
                CollaborationEventType::UpdateSubmitted,
                "project1",
                "user-entity",
                "dev1",
            ))
            .unwrap();

        trail
            .record(CollaborationAuditEntry::new(
                CollaborationEventType::UpdateSubmitted,
                "project1",
                "order-entity",
                "dev2",
            ))
            .unwrap();

        let dev1_entries = trail.entries_by_actor("dev1");
        assert_eq!(dev1_entries.len(), 1);
    }

    #[test]
    fn test_conflict_statistics() {
        let temp_dir = TempDir::new().unwrap();
        let mut trail =
            CollaborationAuditTrail::new(temp_dir.path().join("collab_audit.jsonl"), 30).unwrap();

        trail
            .record(
                CollaborationAuditEntry::new(
                    CollaborationEventType::ConflictsDetected,
                    "project1",
                    "user-entity",
                    "dev1",
                )
                .with_conflict_count(2),
            )
            .unwrap();

        trail
            .record(
                CollaborationAuditEntry::new(
                    CollaborationEventType::ConflictsAutoResolved,
                    "project1",
                    "user-entity",
                    "dev1",
                )
                .with_resolution_count(2),
            )
            .unwrap();

        let stats = trail.get_conflict_statistics("project1");
        assert_eq!(stats.conflicts_detected, 1);
        assert_eq!(stats.conflicts_auto_resolved, 1);
    }

    #[test]
    fn test_collaboration_statistics() {
        let temp_dir = TempDir::new().unwrap();
        let mut trail =
            CollaborationAuditTrail::new(temp_dir.path().join("collab_audit.jsonl"), 30).unwrap();

        trail
            .record(CollaborationAuditEntry::new(
                CollaborationEventType::UpdateSubmitted,
                "project1",
                "user-entity",
                "dev1",
            ))
            .unwrap();

        trail
            .record(CollaborationAuditEntry::new(
                CollaborationEventType::UpdateCommitted,
                "project1",
                "user-entity",
                "dev2",
            ))
            .unwrap();

        let stats = trail.get_collaboration_statistics("project1");
        assert_eq!(stats.total_events, 2);
        assert_eq!(stats.unique_developers, 2);
        assert_eq!(stats.concurrent_updates, 2);
    }
}

