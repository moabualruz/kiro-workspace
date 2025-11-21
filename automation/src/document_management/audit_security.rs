//! Audit Log Security - Immutability, Encryption, and Integrity Verification

use crate::document_management::{AuditEvent, DocumentError, DocumentResult, EncryptionService};
use async_trait::async_trait;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Audit log entry with integrity verification
#[derive(Debug, Clone)]
pub struct SecureAuditLogEntry {
    /// The audit event
    pub event: AuditEvent,
    /// SHA-256 hash of the event for integrity verification
    pub event_hash: String,
    /// Hash of the previous entry (for chain integrity)
    pub previous_hash: String,
    /// Encrypted event data (optional)
    pub encrypted_data: Option<Vec<u8>>,
    /// Is this entry sealed (immutable)
    pub is_sealed: bool,
}

impl SecureAuditLogEntry {
    /// Create new secure audit log entry
    pub fn new(event: AuditEvent, previous_hash: String) -> Self {
        let event_hash = Self::calculate_hash(&event);

        SecureAuditLogEntry {
            event,
            event_hash,
            previous_hash,
            encrypted_data: None,
            is_sealed: true,
        }
    }

    /// Calculate SHA-256 hash of an event
    fn calculate_hash(event: &AuditEvent) -> String {
        let event_json = serde_json::to_string(event).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(event_json.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Verify integrity of this entry
    pub fn verify_integrity(&self) -> DocumentResult<()> {
        let calculated_hash = Self::calculate_hash(&self.event);
        if calculated_hash != self.event_hash {
            return Err(DocumentError::audit_tampering_detected(
                "Event hash mismatch - audit log may have been tampered with",
            ));
        }
        Ok(())
    }

    /// Verify chain integrity with previous entry
    pub fn verify_chain_integrity(&self, previous_entry: &SecureAuditLogEntry) -> DocumentResult<()> {
        if self.previous_hash != previous_entry.event_hash {
            return Err(DocumentError::audit_tampering_detected(
                "Chain hash mismatch - audit log chain is broken",
            ));
        }
        Ok(())
    }
}

/// Secure audit log storage trait
#[async_trait]
pub trait SecureAuditLogStorage: Send + Sync {
    /// Append an audit event (append-only)
    async fn append(&self, event: AuditEvent) -> DocumentResult<()>;

    /// Get all audit events for a project
    async fn get_events(&self, project_id: &str) -> DocumentResult<Vec<AuditEvent>>;

    /// Get audit events with integrity verification
    async fn get_events_verified(&self, project_id: &str) -> DocumentResult<Vec<AuditEvent>>;

    /// Verify entire audit log integrity
    async fn verify_log_integrity(&self, project_id: &str) -> DocumentResult<()>;

    /// Get audit log statistics
    async fn get_statistics(&self, project_id: &str) -> DocumentResult<AuditLogStatistics>;

    /// Detect tampering attempts
    async fn detect_tampering(&self, project_id: &str) -> DocumentResult<Vec<TamperingDetection>>;
}

/// Audit log statistics
#[derive(Debug, Clone)]
pub struct AuditLogStatistics {
    /// Total number of events
    pub total_events: usize,
    /// Number of upload events
    pub upload_events: usize,
    /// Number of access events
    pub access_events: usize,
    /// Number of usage events
    pub usage_events: usize,
    /// Number of deletion events
    pub deletion_events: usize,
    /// Number of update events
    pub update_events: usize,
    /// First event timestamp
    pub first_event_timestamp: Option<String>,
    /// Last event timestamp
    pub last_event_timestamp: Option<String>,
}

/// Tampering detection result
#[derive(Debug, Clone)]
pub struct TamperingDetection {
    /// Index of the tampered entry
    pub entry_index: usize,
    /// Type of tampering detected
    pub tampering_type: String,
    /// Description of the tampering
    pub description: String,
}

/// Secure audit log storage implementation
pub struct SecureAuditLogStorageImpl {
    /// Audit log entries by project
    entries: Arc<Mutex<HashMap<String, Vec<SecureAuditLogEntry>>>>,
    /// Encryption service for optional encryption
    encryption_service: Option<Arc<dyn EncryptionService>>,
}

impl SecureAuditLogStorageImpl {
    /// Create new secure audit log storage
    pub fn new() -> Self {
        SecureAuditLogStorageImpl {
            entries: Arc::new(Mutex::new(HashMap::new())),
            encryption_service: None,
        }
    }

    /// Create with encryption service
    pub fn with_encryption(encryption_service: Arc<dyn EncryptionService>) -> Self {
        SecureAuditLogStorageImpl {
            entries: Arc::new(Mutex::new(HashMap::new())),
            encryption_service: Some(encryption_service),
        }
    }

    /// Get the hash of the last entry for a project
    async fn get_last_hash(&self, project_id: &str) -> String {
        let entries = self.entries.lock().await;
        entries
            .get(project_id)
            .and_then(|list| list.last())
            .map(|entry| entry.event_hash.clone())
            .unwrap_or_else(|| "genesis".to_string())
    }

    /// Get all entries for a project (for testing)
    pub async fn get_entries(&self, project_id: &str) -> Option<Vec<SecureAuditLogEntry>> {
        let entries = self.entries.lock().await;
        entries.get(project_id).cloned()
    }
}

impl Default for SecureAuditLogStorageImpl {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SecureAuditLogStorage for SecureAuditLogStorageImpl {
    async fn append(&self, event: AuditEvent) -> DocumentResult<()> {
        event.validate()?;

        let project_id = event.project_id.clone();
        let previous_hash = self.get_last_hash(&project_id).await;

        let mut entry = SecureAuditLogEntry::new(event, previous_hash);

        // Encrypt if encryption service is available
        if let Some(encryption_service) = &self.encryption_service {
            let event_json = serde_json::to_string(&entry.event)
                .map_err(|_| DocumentError::serialization_error("Failed to serialize audit event"))?;
            let encrypted = encryption_service
                .encrypt(event_json.as_bytes())
                .await?;
            entry.encrypted_data = Some(encrypted.to_bytes());
        }

        let mut entries = self.entries.lock().await;
        entries
            .entry(project_id)
            .or_insert_with(Vec::new)
            .push(entry);

        Ok(())
    }

    async fn get_events(&self, project_id: &str) -> DocumentResult<Vec<AuditEvent>> {
        let entries = self.entries.lock().await;
        let events = entries
            .get(project_id)
            .map(|list| list.iter().map(|entry| entry.event.clone()).collect())
            .unwrap_or_default();
        Ok(events)
    }

    async fn get_events_verified(&self, project_id: &str) -> DocumentResult<Vec<AuditEvent>> {
        let entries = self.entries.lock().await;
        let log_entries = entries.get(project_id).ok_or_else(|| {
            DocumentError::not_found(format!("Audit log for project {} not found", project_id))
        })?;

        // Verify each entry
        for entry in log_entries {
            entry.verify_integrity()?;
        }

        // Verify chain integrity
        for i in 1..log_entries.len() {
            log_entries[i].verify_chain_integrity(&log_entries[i - 1])?;
        }

        let events = log_entries.iter().map(|entry| entry.event.clone()).collect();
        Ok(events)
    }

    async fn verify_log_integrity(&self, project_id: &str) -> DocumentResult<()> {
        let entries = self.entries.lock().await;
        let log_entries = entries.get(project_id).ok_or_else(|| {
            DocumentError::not_found(format!("Audit log for project {} not found", project_id))
        })?;

        // Verify each entry
        for entry in log_entries {
            entry.verify_integrity()?;
        }

        // Verify chain integrity
        for i in 1..log_entries.len() {
            log_entries[i].verify_chain_integrity(&log_entries[i - 1])?;
        }

        Ok(())
    }

    async fn get_statistics(&self, project_id: &str) -> DocumentResult<AuditLogStatistics> {
        let entries = self.entries.lock().await;
        let log_entries = entries.get(project_id).ok_or_else(|| {
            DocumentError::not_found(format!("Audit log for project {} not found", project_id))
        })?;

        let mut stats = AuditLogStatistics {
            total_events: log_entries.len(),
            upload_events: 0,
            access_events: 0,
            usage_events: 0,
            deletion_events: 0,
            update_events: 0,
            first_event_timestamp: None,
            last_event_timestamp: None,
        };

        for entry in log_entries {
            match entry.event.event_type.as_str() {
                "upload" => stats.upload_events += 1,
                "access" => stats.access_events += 1,
                "usage" => stats.usage_events += 1,
                "deletion" => stats.deletion_events += 1,
                "update" => stats.update_events += 1,
                _ => {}
            }
        }

        if let Some(first) = log_entries.first() {
            stats.first_event_timestamp = Some(first.event.timestamp.clone());
        }

        if let Some(last) = log_entries.last() {
            stats.last_event_timestamp = Some(last.event.timestamp.clone());
        }

        Ok(stats)
    }

    async fn detect_tampering(&self, project_id: &str) -> DocumentResult<Vec<TamperingDetection>> {
        let entries = self.entries.lock().await;
        let log_entries = entries.get(project_id).ok_or_else(|| {
            DocumentError::not_found(format!("Audit log for project {} not found", project_id))
        })?;

        let mut detections = Vec::new();

        // Check each entry for integrity
        for (i, entry) in log_entries.iter().enumerate() {
            if let Err(_) = entry.verify_integrity() {
                detections.push(TamperingDetection {
                    entry_index: i,
                    tampering_type: "hash_mismatch".to_string(),
                    description: format!("Entry {} has invalid hash", i),
                });
            }
        }

        // Check chain integrity
        for i in 1..log_entries.len() {
            if let Err(_) = log_entries[i].verify_chain_integrity(&log_entries[i - 1]) {
                detections.push(TamperingDetection {
                    entry_index: i,
                    tampering_type: "chain_break".to_string(),
                    description: format!("Chain integrity broken at entry {}", i),
                });
            }
        }

        Ok(detections)
    }
}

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
