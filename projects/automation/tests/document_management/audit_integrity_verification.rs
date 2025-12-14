#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::{
        audit_security::SecureAuditLogStorageImpl, AuditEvent, AuditEventType,
    };

    #[tokio::test]
    async fn test_integrity_check_result_creation() {
        let result = IntegrityCheckResult {
            project_id: "proj-1".to_string(),
            passed: true,
            detections: Vec::new(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            recovery_status: Some(RecoveryStatus::NoRecoveryNeeded),
        };

        assert_eq!(result.project_id, "proj-1");
        assert!(result.passed);
        assert_eq!(result.detections.len(), 0);
    }

    #[tokio::test]
    async fn test_verify_integrity() {
        let storage = Arc::new(SecureAuditLogStorageImpl::new());

        // Add some events
        let event1 = AuditEvent::new(AuditEventType::Upload, "doc-1", "proj-1", "user-1");
        let event2 = AuditEvent::new(AuditEventType::Access, "doc-1", "proj-1", "user-1");

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();

        let verifier = DefaultAuditIntegrityVerifier::new(storage);

        let result = verifier.verify_integrity("proj-1").await.unwrap();
        assert!(result.passed);
        assert_eq!(result.detections.len(), 0);
    }

    #[tokio::test]
    async fn test_get_last_check_result() {
        let storage = Arc::new(SecureAuditLogStorageImpl::new());

        let event = AuditEvent::new(AuditEventType::Upload, "doc-1", "proj-1", "user-1");
        storage.append(event).await.unwrap();

        let verifier = DefaultAuditIntegrityVerifier::new(storage);

        // No result yet
        let result = verifier.get_last_check_result("proj-1").await.unwrap();
        assert!(result.is_none());

        // Verify integrity
        verifier.verify_integrity("proj-1").await.unwrap();

        // Now we should have a result
        let result = verifier.get_last_check_result("proj-1").await.unwrap();
        assert!(result.is_some());
        assert!(result.unwrap().passed);
    }

    #[tokio::test]
    async fn test_attempt_recovery() {
        let storage = Arc::new(SecureAuditLogStorageImpl::new());

        let event = AuditEvent::new(AuditEventType::Upload, "doc-1", "proj-1", "user-1");
        storage.append(event).await.unwrap();

        let verifier = DefaultAuditIntegrityVerifier::new(storage);

        let recovery_status = verifier.attempt_recovery("proj-1").await.unwrap();
        match recovery_status {
            RecoveryStatus::NoRecoveryNeeded => {
                // Expected for valid logs
            }
            _ => panic!("Unexpected recovery status"),
        }
    }

    #[tokio::test]
    async fn test_get_all_check_results() {
        let storage = Arc::new(SecureAuditLogStorageImpl::new());

        let event1 = AuditEvent::new(AuditEventType::Upload, "doc-1", "proj-1", "user-1");
        let event2 = AuditEvent::new(AuditEventType::Upload, "doc-2", "proj-2", "user-1");

        storage.append(event1).await.unwrap();
        storage.append(event2).await.unwrap();

        let verifier = DefaultAuditIntegrityVerifier::new(storage);

        verifier.verify_integrity("proj-1").await.unwrap();
        verifier.verify_integrity("proj-2").await.unwrap();

        let results = verifier.get_all_check_results().await.unwrap();
        assert_eq!(results.len(), 2);
    }

    #[tokio::test]
    async fn test_scheduled_checks_running_flag() {
        let storage = Arc::new(SecureAuditLogStorageImpl::new());
        let verifier = DefaultAuditIntegrityVerifier::new(storage);

        // Should not be running initially
        let running = verifier.checks_running.lock().await;
        assert!(!*running);
        drop(running);

        // Start checks
        verifier.start_scheduled_checks(60).await.unwrap();

        let running = verifier.checks_running.lock().await;
        assert!(*running);
        drop(running);

        // Stop checks
        verifier.stop_scheduled_checks().await.unwrap();

        let running = verifier.checks_running.lock().await;
        assert!(!*running);
    }

    #[tokio::test]
    async fn test_cannot_start_checks_twice() {
        let storage = Arc::new(SecureAuditLogStorageImpl::new());
        let verifier = DefaultAuditIntegrityVerifier::new(storage);

        verifier.start_scheduled_checks(60).await.unwrap();

        // Should fail to start again
        let result = verifier.start_scheduled_checks(60).await;
        assert!(result.is_err());

        verifier.stop_scheduled_checks().await.unwrap();
    }
}

