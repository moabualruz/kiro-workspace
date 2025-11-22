#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archived_document_creation() {
        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let archived = ArchivedDocument::new(
            metadata,
            ArchiveStorageType::ColdStorage,
            "/archive/doc-1",
            "user-1",
            90,
        );

        assert_eq!(archived.retention_days, 90);
        assert!(archived.is_retrievable);
        assert!(!archived.is_expired());
    }

    #[test]
    fn test_archival_policy_creation() {
        let policy = ArchivalPolicy::new(
            "proj-1",
            30,
            90,
            ArchiveStorageType::ColdStorage,
        );

        assert_eq!(policy.inactivity_threshold_days, 30);
        assert_eq!(policy.retention_days, 90);
        assert!(policy.is_active);
    }

    #[test]
    fn test_archival_schedule_creation() {
        let schedule = ArchivalSchedule::new("proj-1", "0 0 * * *");
        assert_eq!(schedule.cron_expression, "0 0 * * *");
        assert!(schedule.is_active);
    }

    #[tokio::test]
    async fn test_archival_manager() {
        let manager = DefaultDocumentArchivalManager::new();

        let archived = manager
            .archive_document("doc-1", ArchiveStorageType::ColdStorage, "user-1", Some("Inactive"))
            .await
            .unwrap();

        assert_eq!(archived.retention_days, 90);

        let retrieved = manager
            .retrieve_archived_document(&archived.archive_id)
            .await
            .unwrap();

        assert_eq!(retrieved.archive_id, archived.archive_id);
    }

    #[tokio::test]
    async fn test_archival_policy_management() {
        let manager = DefaultDocumentArchivalManager::new();

        let policy = ArchivalPolicy::new(
            "proj-1",
            30,
            90,
            ArchiveStorageType::ColdStorage,
        );

        manager.create_archival_policy(policy).await.unwrap();

        let retrieved = manager.get_archival_policy("proj-1").await.unwrap();
        assert_eq!(retrieved.inactivity_threshold_days, 30);
    }

    #[tokio::test]
    async fn test_archival_schedule_management() {
        let manager = DefaultDocumentArchivalManager::new();

        let schedule = ArchivalSchedule::new("proj-1", "0 0 * * *");
        manager.create_archival_schedule(schedule).await.unwrap();

        let retrieved = manager.get_archival_schedule("proj-1").await.unwrap();
        assert_eq!(retrieved.cron_expression, "0 0 * * *");
    }
}

