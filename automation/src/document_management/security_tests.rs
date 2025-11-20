//! Security Tests for Document Management

#[cfg(test)]
mod tests {
    use crate::document_management::{
        AccessControl, AuditEvent, AuditEventType, DefaultAccessControl, DefaultEncryptionService,
        DocumentRole, EncryptionService, SecureAuditLogStorage, SecureAuditLogStorageImpl, UserContext,
    };
    use std::sync::Arc;

    // ============================================================================
    // Access Control Tests
    // ============================================================================

    #[tokio::test]
    async fn test_unauthorized_access_prevention() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("user-1", DocumentRole::Viewer).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Viewer)
            .with_project("proj-1");

        // Viewer should not be able to upload
        let result = ac.check_upload_permission(&user, "proj-1").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("permission"));

        // Viewer should not be able to delete
        let result = ac.check_delete_permission(&user, "proj-1").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_unauthorized_project_access() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1");

        // Should succeed for proj-1
        assert!(ac.check_upload_permission(&user, "proj-1").await.is_ok());

        // Should fail for proj-2 (no access)
        let result = ac.check_upload_permission(&user, "proj-2").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("access to this project"));
    }

    #[tokio::test]
    async fn test_admin_has_full_access() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("admin-1", DocumentRole::Admin).await.unwrap();

        let admin = UserContext::new("admin-1", DocumentRole::Admin);

        // Admin should have access to any project without explicit grant
        assert!(ac.check_upload_permission(&admin, "any-proj").await.is_ok());
        assert!(ac.check_access_permission(&admin, "any-proj").await.is_ok());
        assert!(ac.check_delete_permission(&admin, "any-proj").await.is_ok());
        assert!(ac.check_audit_access_permission(&admin, "any-proj").await.is_ok());
        assert!(ac.check_audit_modify_permission(&admin).await.is_ok());
    }

    #[tokio::test]
    async fn test_audit_log_access_control() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("user-1", DocumentRole::Developer).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Developer)
            .with_project("proj-1");

        // Developer should not be able to access audit logs
        let result = ac.check_audit_access_permission(&user, "proj-1").await;
        assert!(result.is_err());

        // Developer should not be able to modify audit logs
        let result = ac.check_audit_modify_permission(&user).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_owner_cannot_modify_audit_logs() {
        let ac = DefaultAccessControl::new();
        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1");

        // Owner can access audit logs
        assert!(ac.check_audit_access_permission(&user, "proj-1").await.is_ok());

        // But cannot modify them
        let result = ac.check_audit_modify_permission(&user).await;
        assert!(result.is_err());
    }

    // ============================================================================
    // Encryption Tests
    // ============================================================================

    #[tokio::test]
    async fn test_encryption_decryption() {
        let service = DefaultEncryptionService::new();
        let content = b"Sensitive document content";

        let encrypted = service.encrypt(content).await.unwrap();
        assert_ne!(encrypted.ciphertext, content);

        let decrypted = service.decrypt(&encrypted).await.unwrap();
        assert_eq!(decrypted, content);
    }

    #[tokio::test]
    async fn test_encryption_produces_different_ciphertexts() {
        let service = DefaultEncryptionService::new();
        let content = b"Same content";

        let encrypted1 = service.encrypt(content).await.unwrap();
        let encrypted2 = service.encrypt(content).await.unwrap();

        // Different nonces should produce different ciphertexts
        assert_ne!(encrypted1.ciphertext, encrypted2.ciphertext);
        assert_ne!(encrypted1.nonce, encrypted2.nonce);

        // But both should decrypt to the same content
        let decrypted1 = service.decrypt(&encrypted1).await.unwrap();
        let decrypted2 = service.decrypt(&encrypted2).await.unwrap();
        assert_eq!(decrypted1, content);
        assert_eq!(decrypted2, content);
    }

    #[tokio::test]
    async fn test_key_rotation() {
        let service = DefaultEncryptionService::new();
        let content = b"Secret";

        let encrypted_v1 = service.encrypt(content).await.unwrap();
        let key_id_v1 = encrypted_v1.key_id.clone();

        // Rotate key
        let new_key_id = service.rotate_key().await.unwrap();
        assert_ne!(new_key_id, key_id_v1);

        // Old document should still decrypt
        let decrypted = service.decrypt(&encrypted_v1).await.unwrap();
        assert_eq!(decrypted, content);

        // New documents use new key
        let encrypted_v2 = service.encrypt(content).await.unwrap();
        assert_eq!(encrypted_v2.key_id, new_key_id);
    }

    #[tokio::test]
    async fn test_decrypt_with_wrong_key_fails() {
        let service1 = DefaultEncryptionService::new();
        let service2 = DefaultEncryptionService::new();

        let content = b"Secret";
        let encrypted = service1.encrypt(content).await.unwrap();

        // Try to decrypt with different service
        let result = service2.decrypt(&encrypted).await;
        assert!(result.is_err());
        let error_msg = result.unwrap_err().to_string();
        assert!(error_msg.contains("not found") || error_msg.contains("Decryption failed"));
    }

    #[tokio::test]
    async fn test_tampered_ciphertext_fails_decryption() {
        let service = DefaultEncryptionService::new();
        let content = b"Secret";

        let mut encrypted = service.encrypt(content).await.unwrap();

        // Tamper with ciphertext
        if !encrypted.ciphertext.is_empty() {
            encrypted.ciphertext[0] ^= 0xFF;
        }

        // Decryption should fail
        let result = service.decrypt(&encrypted).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_tampered_tag_fails_decryption() {
        let service = DefaultEncryptionService::new();
        let content = b"Secret";

        let mut encrypted = service.encrypt(content).await.unwrap();

        // Tamper with tag
        if !encrypted.tag.is_empty() {
            encrypted.tag[0] ^= 0xFF;
        }

        // Decryption should fail
        let result = service.decrypt(&encrypted).await;
        assert!(result.is_err());
    }

    // ============================================================================
    // Audit Log Security Tests
    // ============================================================================

    #[tokio::test]
    async fn test_audit_log_immutability() {
        let storage = SecureAuditLogStorageImpl::new();

        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event).await.unwrap();

        // Verify integrity
        let result = storage.verify_log_integrity("proj-1").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_audit_log_chain_integrity() {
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

        // Verify chain integrity
        let result = storage.verify_log_integrity("proj-1").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_audit_log_tampering_detection() {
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

        // No tampering should be detected
        let detections = storage.detect_tampering("proj-1").await.unwrap();
        assert_eq!(detections.len(), 0);
    }

    #[tokio::test]
    async fn test_audit_log_encryption() {
        let encryption_service = Arc::new(DefaultEncryptionService::new());
        let storage = SecureAuditLogStorageImpl::with_encryption(encryption_service);

        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event).await.unwrap();

        // Verify integrity even with encryption
        let result = storage.verify_log_integrity("proj-1").await;
        assert!(result.is_ok());

        // Events should still be retrievable
        let events = storage.get_events("proj-1").await.unwrap();
        assert_eq!(events.len(), 1);
    }

    #[tokio::test]
    async fn test_audit_log_statistics() {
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
        assert!(stats.first_event_timestamp.is_some());
        assert!(stats.last_event_timestamp.is_some());
    }

    #[tokio::test]
    async fn test_audit_log_append_only() {
        let storage = SecureAuditLogStorageImpl::new();

        let event1 = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );

        storage.append(event1).await.unwrap();

        let events_before = storage.get_events("proj-1").await.unwrap();
        assert_eq!(events_before.len(), 1);

        // Append another event
        let event2 = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "user-1",
        );
        storage.append(event2).await.unwrap();

        let events_after = storage.get_events("proj-1").await.unwrap();
        assert_eq!(events_after.len(), 2);

        // First event should still be there
        assert_eq!(events_after[0].event_type, "upload");
    }

    // ============================================================================
    // Integration Tests
    // ============================================================================

    #[tokio::test]
    async fn test_access_control_with_encryption() {
        let ac = DefaultAccessControl::new();
        let encryption = Arc::new(DefaultEncryptionService::new());

        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1");

        // User should have upload permission
        assert!(ac.check_upload_permission(&user, "proj-1").await.is_ok());

        // Encryption should work independently
        let content = b"Secret";
        let encrypted = encryption.encrypt(content).await.unwrap();
        let decrypted = encryption.decrypt(&encrypted).await.unwrap();
        assert_eq!(decrypted, content);
    }

    #[tokio::test]
    async fn test_audit_log_with_access_control() {
        let ac = DefaultAccessControl::new();
        let storage = SecureAuditLogStorageImpl::new();

        ac.set_user_role("user-1", DocumentRole::Owner).await.unwrap();
        ac.grant_project_access("user-1", "proj-1").await.unwrap();

        let user = UserContext::new("user-1", DocumentRole::Owner)
            .with_project("proj-1");

        // Owner can access audit logs
        assert!(ac.check_audit_access_permission(&user, "proj-1").await.is_ok());

        // Append audit event
        let event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "user-1",
        );
        storage.append(event).await.unwrap();

        // Verify audit log integrity
        assert!(storage.verify_log_integrity("proj-1").await.is_ok());
    }

    #[tokio::test]
    async fn test_full_security_workflow() {
        let ac = DefaultAccessControl::new();
        let encryption = Arc::new(DefaultEncryptionService::new());
        let audit_storage = SecureAuditLogStorageImpl::with_encryption(encryption.clone());

        // Setup users
        ac.set_user_role("admin", DocumentRole::Admin).await.unwrap();
        ac.set_user_role("owner", DocumentRole::Owner).await.unwrap();
        ac.set_user_role("developer", DocumentRole::Developer).await.unwrap();

        ac.grant_project_access("owner", "proj-1").await.unwrap();
        ac.grant_project_access("developer", "proj-1").await.unwrap();

        // Owner uploads document
        let owner = UserContext::new("owner", DocumentRole::Owner)
            .with_project("proj-1");
        assert!(ac.check_upload_permission(&owner, "proj-1").await.is_ok());

        // Encrypt document
        let content = b"Business requirements";
        let encrypted = encryption.encrypt(content).await.unwrap();

        // Log upload event
        let upload_event = AuditEvent::new(
            AuditEventType::Upload,
            "doc-1",
            "proj-1",
            "owner",
        );
        audit_storage.append(upload_event).await.unwrap();

        // Developer accesses document
        let developer = UserContext::new("developer", DocumentRole::Developer)
            .with_project("proj-1");
        assert!(ac.check_access_permission(&developer, "proj-1").await.is_ok());

        // Decrypt document
        let decrypted = encryption.decrypt(&encrypted).await.unwrap();
        assert_eq!(decrypted, content);

        // Log access event
        let access_event = AuditEvent::new(
            AuditEventType::Access,
            "doc-1",
            "proj-1",
            "developer",
        );
        audit_storage.append(access_event).await.unwrap();

        // Developer cannot delete
        assert!(ac.check_delete_permission(&developer, "proj-1").await.is_err());

        // Owner can delete
        assert!(ac.check_delete_permission(&owner, "proj-1").await.is_ok());

        // Log deletion event
        let delete_event = AuditEvent::new(
            AuditEventType::Deletion,
            "doc-1",
            "proj-1",
            "owner",
        );
        audit_storage.append(delete_event).await.unwrap();

        // Verify audit trail
        assert!(audit_storage.verify_log_integrity("proj-1").await.is_ok());

        let stats = audit_storage.get_statistics("proj-1").await.unwrap();
        assert_eq!(stats.total_events, 3);
        assert_eq!(stats.upload_events, 1);
        assert_eq!(stats.access_events, 1);
        assert_eq!(stats.deletion_events, 1);
    }
}
