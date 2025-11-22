#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_in_memory_storage_save_and_retrieve() {
        let storage = InMemoryComplianceStorage::new();
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

        ComplianceReportRepository::save(&storage, &report)
            .await
            .unwrap();
        let retrieved = ComplianceReportRepository::get_by_id(&storage, "report-1")
            .await
            .unwrap();

        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, "report-1");
    }

    #[tokio::test]
    async fn test_in_memory_storage_delete() {
        let storage = InMemoryComplianceStorage::new();
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

        ComplianceReportRepository::save(&storage, &report)
            .await
            .unwrap();
        ComplianceReportRepository::delete(&storage, "report-1")
            .await
            .unwrap();
        let retrieved = ComplianceReportRepository::get_by_id(&storage, "report-1")
            .await
            .unwrap();

        assert!(retrieved.is_none());
    }

    #[tokio::test]
    async fn test_in_memory_storage_count() {
        let storage = InMemoryComplianceStorage::new();
        let report1 = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        let report2 = ComplianceReport::new("report-2".to_string(), "admin".to_string());

        ComplianceReportRepository::save(&storage, &report1)
            .await
            .unwrap();
        ComplianceReportRepository::save(&storage, &report2)
            .await
            .unwrap();

        let count = ComplianceReportRepository::count(&storage, &ReportFilters::default())
            .await
            .unwrap();
        assert_eq!(count, 2);
    }

    #[tokio::test]
    async fn test_snapshot_storage_by_project() {
        let storage = InMemoryComplianceStorage::new();
        let snapshot1 = ComplianceSnapshot::new("project-1".to_string());
        let snapshot2 = ComplianceSnapshot::new("project-2".to_string());

        ComplianceSnapshotRepository::save(&storage, &snapshot1)
            .await
            .unwrap();
        ComplianceSnapshotRepository::save(&storage, &snapshot2)
            .await
            .unwrap();

        let count = ComplianceSnapshotRepository::count_for_project(&storage, "project-1")
            .await
            .unwrap();
        assert_eq!(count, 1);
    }

    #[tokio::test]
    async fn test_audit_event_storage() {
        let storage = InMemoryComplianceStorage::new();
        let details = serde_json::json!({ "project": "test" });
        let event = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);

        AuditEventRepository::save(&storage, &event)
            .await
            .unwrap();
        let retrieved = AuditEventRepository::get_by_id(&storage, &event.id)
            .await
            .unwrap();

        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().user, "user1");
    }
}

