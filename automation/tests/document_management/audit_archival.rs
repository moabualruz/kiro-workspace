#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_archive_old_logs() {
        let manager = AuditLogArchivalManager::new(ArchivalConfig::default());

        let now = Utc::now();
        let old_date = (now - Duration::days(40)).to_rfc3339();

        let mut events = Vec::new();
        for i in 0..5 {
            let mut event = AuditEvent::new(
                crate::document_management::AuditEventType::Upload,
                &format!("doc-{}", i),
                "proj-1",
                "user-1",
            );
            event.timestamp = old_date.clone();
            events.push(event);
        }

        let archived = manager.archive_old_logs(&events).await.unwrap();
        assert_eq!(archived, 5);

        let stats = manager.get_statistics().await;
        assert_eq!(stats.archive_count, 1);
        assert_eq!(stats.total_events, 5);
    }

    #[tokio::test]
    async fn test_delete_old_archives() {
        let manager = AuditLogArchivalManager::new(ArchivalConfig::default());

        let now = Utc::now();
        let old_date = (now - Duration::days(40)).to_rfc3339();

        let mut events = Vec::new();
        for i in 0..5 {
            let mut event = AuditEvent::new(
                crate::document_management::AuditEventType::Upload,
                &format!("doc-{}", i),
                "proj-1",
                "user-1",
            );
            event.timestamp = old_date.clone();
            events.push(event);
        }

        manager.archive_old_logs(&events).await.unwrap();

        // Manually set archive creation date to old
        let mut archives = manager.archives.write().await;
        if let Some(archive) = archives.first_mut() {
            archive.created_at = (now - Duration::days(400)).to_rfc3339();
        }
        drop(archives);

        let deleted = manager.delete_old_archives().await.unwrap();
        assert_eq!(deleted, 1);

        let stats = manager.get_statistics().await;
        assert_eq!(stats.archive_count, 0);
    }
}

