#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::{AuditEventType, DefaultEncryptionService};

    #[test]
    fn test_secure_audit_log_entry_creation() {
        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        let entry = SecureAuditLogEntry::new(event.clone(), "genesis".to_string());
        assert_eq!(entry.previous_hash, "genesis");
        assert!(entry.is_sealed);
        assert_eq!(entry.event.document_id, "doc-1");
    }

    #[test]
    fn test_secure_audit_log_entry_integrity() {
        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        let entry = SecureAuditLogEntry::new(event, "genesis".to_string());
        assert!(entry.verify_integrity().is_ok());
    }

    #[test]
    fn test_secure_audit_log_entry_chain_integrity() {
        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let entry1 = SecureAuditLogEntry::new(event1, "genesis".to_string());

        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let entry2 = SecureAuditLogEntry::new(event2, entry1.event_hash.clone());

        assert!(entry2.verify_chain_integrity(&entry1).is_ok());
    }

    #[test]
    fn test_secure_audit_log_entry_chain_integrity_failure() {
        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let entry1 = SecureAuditLogEntry::new(event1, "genesis".to_string());

        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let entry2 = SecureAuditLogEntry::new(event2, "wrong_hash".to_string());

        assert!(entry2.verify_chain_integrity(&entry1).is_err());
    }

    #[tokio::test]
    async fn test_secure_audit_log_storage_append() {
        let storage = SecureAuditLogStorageImpl::new();

        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        assert!(storage.append(event).await.is_ok());
    }

    #[tokio::test]
    async fn test_secure_audit_log_storage_get_events() {
        let storage = SecureAuditLogStorageImpl::new();

        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();

        let events = storage.get_events("proj-1").await.unwrap();
        assert_eq!(events.len(), 2);
    }

    #[tokio::test]
    async fn test_secure_audit_log_storage_verify_integrity() {
        let storage = SecureAuditLogStorageImpl::new();

        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();

        assert!(storage.verify_log_integrity("proj-1").await.is_ok());
    }

    #[tokio::test]
    async fn test_secure_audit_log_storage_get_statistics() {
        let storage = SecureAuditLogStorageImpl::new();

        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let event3 = AuditEvent::new(
            AuditEventType::Deletion,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();
        storage.append(event3).await.unwrap();

        let stats = storage.get_statistics("proj-1").await.unwrap();
        assert_eq!(stats.total_events, 3);
        assert_eq!(stats.upload_events, 1);
        assert_eq!(stats.access_events, 1);
        assert_eq!(stats.deletion_events, 1);
    }

    #[tokio::test]
    async fn test_secure_audit_log_storage_detect_tampering() {
        let storage = SecureAuditLogStorageImpl::new();

        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();

        let detections = storage.detect_tampering("proj-1").await.unwrap();
        assert_eq!(detections.len(), 0);
    }

    #[tokio::test]
    async fn test_secure_audit_log_storage_with_encryption() {
        let encryption_service = Arc::new(DefaultEncryptionService::new());
        let storage = SecureAuditLogStorageImpl::with_encryption(encryption_service);

        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        assert!(storage.append(event).await.is_ok());

        let events = storage.get_events("proj-1").await.unwrap();
        assert_eq!(events.len(), 1);
    }

    #[tokio::test]
    async fn test_secure_audit_log_storage_get_events_verified() {
        let storage = SecureAuditLogStorageImpl::new();

        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();

        let events = storage.get_events_verified("proj-1").await.unwrap();
        assert_eq!(events.len(), 2);
    }
}

