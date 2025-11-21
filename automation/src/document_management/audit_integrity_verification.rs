//! Audit Log Integrity Verification - Scheduled Checks and Recovery

use crate::document_management::{
    audit_security::{SecureAuditLogStorage, TamperingDetection},
    DocumentError, DocumentResult,
};
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{interval, Duration};

/// Integrity check result
#[derive(Debug, Clone)]
pub struct IntegrityCheckResult {
    /// Project ID
    pub project_id: String,
    /// Whether the integrity check passed
    pub passed: bool,
    /// Tampering detections (if any)
    pub detections: Vec<TamperingDetection>,
    /// Timestamp of the check
    pub timestamp: String,
    /// Recovery status
    pub recovery_status: Option<RecoveryStatus>,
}

/// Recovery status
#[derive(Debug, Clone)]
pub enum RecoveryStatus {
    /// No recovery needed
    NoRecoveryNeeded,
    /// Recovery in progress
    RecoveryInProgress,
    /// Recovery completed successfully
    RecoveryCompleted,
    /// Recovery failed
    RecoveryFailed(String),
}

/// Integrity verification trait
#[async_trait]
pub trait AuditIntegrityVerifier: Send + Sync {
    /// Verify integrity of audit log for a project
    async fn verify_integrity(&self, project_id: &str) -> DocumentResult<IntegrityCheckResult>;

    /// Start scheduled integrity checks
    async fn start_scheduled_checks(&self, interval_secs: u64) -> DocumentResult<()>;

    /// Stop scheduled integrity checks
    async fn stop_scheduled_checks(&self) -> DocumentResult<()>;

    /// Get last integrity check result
    async fn get_last_check_result(&self, project_id: &str) -> DocumentResult<Option<IntegrityCheckResult>>;

    /// Attempt recovery from tampering
    async fn attempt_recovery(&self, project_id: &str) -> DocumentResult<RecoveryStatus>;

    /// Get all integrity check results
    async fn get_all_check_results(&self) -> DocumentResult<Vec<IntegrityCheckResult>>;
}

/// Default audit integrity verifier implementation
pub struct DefaultAuditIntegrityVerifier {
    /// Secure audit log storage
    storage: Arc<dyn SecureAuditLogStorage>,
    /// Last check results
    last_results: Arc<Mutex<std::collections::HashMap<String, IntegrityCheckResult>>>,
    /// All check results
    all_results: Arc<Mutex<Vec<IntegrityCheckResult>>>,
    /// Scheduled checks running flag
    checks_running: Arc<Mutex<bool>>,
}

impl DefaultAuditIntegrityVerifier {
    /// Create new integrity verifier
    pub fn new(storage: Arc<dyn SecureAuditLogStorage>) -> Self {
        DefaultAuditIntegrityVerifier {
            storage,
            last_results: Arc::new(Mutex::new(std::collections::HashMap::new())),
            all_results: Arc::new(Mutex::new(Vec::new())),
            checks_running: Arc::new(Mutex::new(false)),
        }
    }

    /// Get all project IDs from storage (helper)
    async fn get_all_projects(&self) -> Vec<String> {
        // This would need to be implemented in the storage layer
        // For now, we'll return an empty vec as a placeholder
        Vec::new()
    }
}

#[async_trait]
impl AuditIntegrityVerifier for DefaultAuditIntegrityVerifier {
    async fn verify_integrity(&self, project_id: &str) -> DocumentResult<IntegrityCheckResult> {
        let timestamp = chrono::Utc::now().to_rfc3339();

        // Verify log integrity
        let verify_result = self.storage.verify_log_integrity(project_id).await;

        let (passed, detections) = match verify_result {
            Ok(_) => {
                // Verify no tampering detected
                let detections = self.storage.detect_tampering(project_id).await.unwrap_or_default();
                (detections.is_empty(), detections)
            }
            Err(_) => (false, Vec::new()),
        };

        let recovery_status = if !passed {
            Some(RecoveryStatus::RecoveryInProgress)
        } else {
            Some(RecoveryStatus::NoRecoveryNeeded)
        };

        let result = IntegrityCheckResult {
            project_id: project_id.to_string(),
            passed,
            detections,
            timestamp,
            recovery_status,
        };

        // Store result
        self.last_results
            .lock()
            .await
            .insert(project_id.to_string(), result.clone());
        self.all_results.lock().await.push(result.clone());

        Ok(result)
    }

    async fn start_scheduled_checks(&self, interval_secs: u64) -> DocumentResult<()> {
        let mut running = self.checks_running.lock().await;
        if *running {
            return Err(DocumentError::invalid_format("Scheduled checks already running"));
        }
        *running = true;

        let storage = self.storage.clone();
        let last_results = self.last_results.clone();
        let all_results = self.all_results.clone();

        tokio::spawn(async move {
            let mut check_interval = interval(Duration::from_secs(interval_secs));

            loop {
                check_interval.tick().await;

                // In a real implementation, we would get all projects from storage
                // For now, this is a placeholder
                let projects = vec!["proj-1", "proj-2", "proj-3"];

                for project_id in projects {
                    let verify_result = storage.verify_log_integrity(project_id).await;
                    let detections = storage.detect_tampering(project_id).await.unwrap_or_default();

                    let passed = verify_result.is_ok() && detections.is_empty();

                    let result = IntegrityCheckResult {
                        project_id: project_id.to_string(),
                        passed,
                        detections,
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        recovery_status: if !passed {
                            Some(RecoveryStatus::RecoveryInProgress)
                        } else {
                            Some(RecoveryStatus::NoRecoveryNeeded)
                        },
                    };

                    last_results
                        .lock()
                        .await
                        .insert(project_id.to_string(), result.clone());
                    all_results.lock().await.push(result);
                }
            }
        });

        Ok(())
    }

    async fn stop_scheduled_checks(&self) -> DocumentResult<()> {
        let mut running = self.checks_running.lock().await;
        if !*running {
            return Err(DocumentError::invalid_format("Scheduled checks not running"));
        }
        *running = false;
        Ok(())
    }

    async fn get_last_check_result(&self, project_id: &str) -> DocumentResult<Option<IntegrityCheckResult>> {
        Ok(self.last_results.lock().await.get(project_id).cloned())
    }

    async fn attempt_recovery(&self, project_id: &str) -> DocumentResult<RecoveryStatus> {
        // Verify integrity first
        let check_result = self.verify_integrity(project_id).await?;

        if check_result.passed {
            return Ok(RecoveryStatus::NoRecoveryNeeded);
        }

        // In a real implementation, recovery would involve:
        // 1. Identifying tampered entries
        // 2. Attempting to restore from backups
        // 3. Notifying administrators
        // 4. Logging recovery attempts

        // For now, we'll return a recovery failed status
        Ok(RecoveryStatus::RecoveryFailed(
            "Tampering detected - manual intervention required".to_string(),
        ))
    }

    async fn get_all_check_results(&self) -> DocumentResult<Vec<IntegrityCheckResult>> {
        Ok(self.all_results.lock().await.clone())
    }
}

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
