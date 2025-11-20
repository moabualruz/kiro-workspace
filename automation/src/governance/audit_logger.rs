//! Audit logging system for compliance enforcement
//!
//! This module provides audit logging functionality for maintaining immutable,
//! tamper-proof audit trails of all compliance enforcement actions and report generation events.

use crate::governance::compliance_reporting::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};

/// Error type for audit logging operations
#[derive(Debug, Clone)]
pub enum AuditLoggingError {
    /// Storage error
    StorageError(String),
    /// Hash chain verification failed
    HashChainVerificationFailed(String),
    /// Invalid filter parameters
    InvalidFilters(String),
    /// Retention policy error
    RetentionPolicyError(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for AuditLoggingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditLoggingError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            AuditLoggingError::HashChainVerificationFailed(msg) => {
                write!(f, "Hash chain verification failed: {}", msg)
            }
            AuditLoggingError::InvalidFilters(msg) => write!(f, "Invalid filters: {}", msg),
            AuditLoggingError::RetentionPolicyError(msg) => {
                write!(f, "Retention policy error: {}", msg)
            }
            AuditLoggingError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for AuditLoggingError {}

pub type AuditLoggingResult<T> = Result<T, AuditLoggingError>;

/// Trait for audit logging operations
#[async_trait]
pub trait ComplianceAuditLogger: Send + Sync {
    /// Log an enforcement action
    async fn log_enforcement(
        &self,
        event: EnforcementAuditEvent,
    ) -> AuditLoggingResult<String>;

    /// Log a report generation event
    async fn log_report_generation(
        &self,
        event: ReportGenerationEvent,
    ) -> AuditLoggingResult<String>;

    /// Query audit logs with filters
    async fn query_logs(&self, filters: &AuditFilters) -> AuditLoggingResult<Vec<AuditEvent>>;

    /// Verify the integrity of the audit trail
    async fn verify_integrity(&self) -> AuditLoggingResult<bool>;

    /// Enforce retention policies
    async fn enforce_retention_policy(
        &self,
        policy: &RetentionPolicy,
    ) -> AuditLoggingResult<usize>;

    /// Get audit logs for a specific project
    async fn get_project_logs(&self, project_id: &str) -> AuditLoggingResult<Vec<AuditEvent>>;

    /// Get audit logs for a specific user
    async fn get_user_logs(&self, user: &str) -> AuditLoggingResult<Vec<AuditEvent>>;

    /// Get audit logs for a specific standard
    async fn get_standard_logs(&self, standard_id: &str) -> AuditLoggingResult<Vec<AuditEvent>>;

    /// Count audit logs matching filters
    async fn count_logs(&self, filters: &AuditFilters) -> AuditLoggingResult<usize>;

    /// Verify hash chain integrity for all audit logs
    async fn verify_hash_chain(&self) -> AuditLoggingResult<bool>;

    /// Get the hash chain for a specific event
    async fn get_hash_chain(&self, event_id: &str) -> AuditLoggingResult<Vec<String>>;

    /// Archive audit logs older than a date
    async fn archive_logs(&self, before_date: DateTime<Utc>) -> AuditLoggingResult<usize>;
}

/// Default implementation of audit logger
pub struct DefaultAuditLogger {
    storage: std::sync::Arc<dyn crate::governance::compliance_storage::AuditEventRepository>,
    enforcement_storage:
        std::sync::Arc<dyn crate::governance::compliance_storage::EnforcementAuditEventRepository>,
    report_gen_storage:
        std::sync::Arc<dyn crate::governance::compliance_storage::ReportGenerationEventRepository>,
    last_hash: parking_lot::RwLock<Option<String>>,
}

impl DefaultAuditLogger {
    /// Create a new audit logger
    pub fn new(
        storage: std::sync::Arc<dyn crate::governance::compliance_storage::AuditEventRepository>,
        enforcement_storage: std::sync::Arc<
            dyn crate::governance::compliance_storage::EnforcementAuditEventRepository,
        >,
        report_gen_storage: std::sync::Arc<
            dyn crate::governance::compliance_storage::ReportGenerationEventRepository,
        >,
    ) -> Self {
        DefaultAuditLogger {
            storage,
            enforcement_storage,
            report_gen_storage,
            last_hash: parking_lot::RwLock::new(None),
        }
    }

    /// Calculate hash for an audit event
    fn calculate_event_hash(
        &self,
        id: &str,
        timestamp: DateTime<Utc>,
        user: &str,
        action: &str,
        details: &serde_json::Value,
        previous_hash: Option<&str>,
    ) -> String {
        let mut hasher = Sha256::new();
        hasher.update(id.as_bytes());
        hasher.update(timestamp.to_rfc3339().as_bytes());
        hasher.update(user.as_bytes());
        hasher.update(action.as_bytes());
        hasher.update(details.to_string().as_bytes());

        if let Some(prev_hash) = previous_hash {
            hasher.update(prev_hash.as_bytes());
        }

        format!("{:x}", hasher.finalize())
    }

    /// Create an audit event from enforcement action
    fn create_enforcement_audit_event(
        &self,
        enforcement_event: &EnforcementAuditEvent,
    ) -> AuditEvent {
        let details = serde_json::json!({
            "event_type": "enforcement",
            "project": enforcement_event.project,
            "standard_id": enforcement_event.standard_id,
            "violations_count": enforcement_event.violations.len(),
            "action_taken": format!("{:?}", enforcement_event.action_taken),
            "result": format!("{:?}", enforcement_event.result),
        });

        let mut event = AuditEvent::new(
            enforcement_event.user.clone(),
            "enforcement".to_string(),
            details,
        );

        let last_hash = self.last_hash.read().clone();
        event.previous_hash = last_hash;
        event.calculate_hash();

        event
    }

    /// Create an audit event from report generation
    fn create_report_generation_audit_event(
        &self,
        report_event: &ReportGenerationEvent,
    ) -> AuditEvent {
        let details = serde_json::json!({
            "event_type": "report_generation",
            "report_id": report_event.report_id,
            "projects_included": report_event.projects_included,
            "violations_found": report_event.violations_found,
        });

        let mut event = AuditEvent::new(
            report_event.user.clone(),
            "report_generation".to_string(),
            details,
        );

        let last_hash = self.last_hash.read().clone();
        event.previous_hash = last_hash;
        event.calculate_hash();

        event
    }
}

#[async_trait]
impl ComplianceAuditLogger for DefaultAuditLogger {
    async fn log_enforcement(
        &self,
        event: EnforcementAuditEvent,
    ) -> AuditLoggingResult<String> {
        // Create audit event from enforcement action
        let audit_event = self.create_enforcement_audit_event(&event);
        let event_id = audit_event.id.clone();

        // Save to storage
        self.storage
            .save(&audit_event)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?;

        // Save enforcement event
        self.enforcement_storage
            .save(&event)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?;

        // Update last hash
        *self.last_hash.write() = Some(audit_event.hash);

        Ok(event_id)
    }

    async fn log_report_generation(
        &self,
        event: ReportGenerationEvent,
    ) -> AuditLoggingResult<String> {
        // Create audit event from report generation
        let audit_event = self.create_report_generation_audit_event(&event);
        let event_id = audit_event.id.clone();

        // Save to storage
        self.storage
            .save(&audit_event)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?;

        // Save report generation event
        self.report_gen_storage
            .save(&event)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?;

        // Update last hash
        *self.last_hash.write() = Some(audit_event.hash);

        Ok(event_id)
    }

    async fn query_logs(&self, filters: &AuditFilters) -> AuditLoggingResult<Vec<AuditEvent>> {
        self.storage
            .query(filters)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))
    }

    async fn verify_integrity(&self) -> AuditLoggingResult<bool> {
        self.storage
            .verify_integrity()
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))
    }

    async fn enforce_retention_policy(
        &self,
        policy: &RetentionPolicy,
    ) -> AuditLoggingResult<usize> {
        let cutoff = Utc::now() - chrono::Duration::days(policy.retention_days as i64);

        let deleted = self
            .storage
            .delete_older_than(cutoff)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?;

        Ok(deleted)
    }

    async fn get_project_logs(&self, project_id: &str) -> AuditLoggingResult<Vec<AuditEvent>> {
        self.storage
            .get_by_project(project_id)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))
    }

    async fn get_user_logs(&self, user: &str) -> AuditLoggingResult<Vec<AuditEvent>> {
        let mut filters = AuditFilters::default();
        filters.users = Some(vec![user.to_string()]);

        self.query_logs(&filters).await
    }

    async fn get_standard_logs(&self, standard_id: &str) -> AuditLoggingResult<Vec<AuditEvent>> {
        let mut filters = AuditFilters::default();
        filters.standards = Some(vec![standard_id.to_string()]);

        self.query_logs(&filters).await
    }

    async fn count_logs(&self, filters: &AuditFilters) -> AuditLoggingResult<usize> {
        self.storage
            .count(filters)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))
    }

    async fn verify_hash_chain(&self) -> AuditLoggingResult<bool> {
        // Get all audit events
        let filters = AuditFilters::default();
        let mut events = self
            .storage
            .query(&filters)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?;

        // Sort by timestamp to verify chain
        events.sort_by_key(|e| e.timestamp);

        // Verify each event's hash
        let mut previous_hash: Option<String> = None;

        for event in events {
            // Verify the hash matches the event data
            let expected_hash = self.calculate_event_hash(
                &event.id,
                event.timestamp,
                &event.user,
                &event.action,
                &event.details,
                previous_hash.as_deref(),
            );

            if event.hash != expected_hash {
                return Err(AuditLoggingError::HashChainVerificationFailed(format!(
                    "Hash mismatch for event {}: expected {}, got {}",
                    event.id, expected_hash, event.hash
                )));
            }

            // Verify the previous hash matches
            if let Some(ref prev_hash) = event.previous_hash {
                if let Some(ref expected_prev) = previous_hash {
                    if prev_hash != expected_prev {
                        return Err(AuditLoggingError::HashChainVerificationFailed(format!(
                            "Previous hash mismatch for event {}: expected {}, got {}",
                            event.id, expected_prev, prev_hash
                        )));
                    }
                }
            }

            previous_hash = Some(event.hash);
        }

        Ok(true)
    }

    async fn get_hash_chain(&self, event_id: &str) -> AuditLoggingResult<Vec<String>> {
        // Get the specific event
        let event = self
            .storage
            .get_by_id(event_id)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?
            .ok_or_else(|| {
                AuditLoggingError::Internal(format!("Event {} not found", event_id))
            })?;

        // Build the chain by following previous hashes
        let mut chain = vec![event.hash.clone()];
        let mut current_hash = event.previous_hash.clone();

        // Get all events to find the chain
        let filters = AuditFilters::default();
        let all_events = self
            .storage
            .query(&filters)
            .await
            .map_err(|e| AuditLoggingError::StorageError(e.to_string()))?;

        // Create a map of hash -> event for quick lookup
        let hash_map: std::collections::HashMap<String, &AuditEvent> =
            all_events.iter().map(|e| (e.hash.clone(), e)).collect();

        // Follow the chain backwards
        while let Some(hash) = current_hash {
            chain.push(hash.clone());

            // Find the event with this hash
            if let Some(evt) = hash_map.get(&hash) {
                current_hash = evt.previous_hash.clone();
            } else {
                break;
            }
        }

        Ok(chain)
    }

    async fn archive_logs(&self, before_date: DateTime<Utc>) -> AuditLoggingResult<usize> {
        // In a real implementation, this would move logs to archive storage
        // For now, we'll just count how many would be archived
        let filters = AuditFilters {
            date_range: Some(DateRange {
                start: DateTime::<Utc>::from(std::time::UNIX_EPOCH),
                end: before_date,
            }),
            ..Default::default()
        };

        self.count_logs(&filters).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_logging_error_display() {
        let error = AuditLoggingError::StorageError("test error".to_string());
        assert_eq!(error.to_string(), "Storage error: test error");
    }

    #[test]
    fn test_hash_calculation() {
        let logger = DefaultAuditLogger::new(
            std::sync::Arc::new(MockAuditEventRepository),
            std::sync::Arc::new(MockEnforcementAuditEventRepository),
            std::sync::Arc::new(MockReportGenerationEventRepository),
        );

        let timestamp = Utc::now();

        let hash1 = logger.calculate_event_hash(
            "event-1",
            timestamp,
            "user1",
            "enforcement",
            &serde_json::json!({"test": "data"}),
            None,
        );

        let hash2 = logger.calculate_event_hash(
            "event-1",
            timestamp,
            "user1",
            "enforcement",
            &serde_json::json!({"test": "data"}),
            None,
        );

        // Same inputs should produce same hash
        assert_eq!(hash1, hash2);
        assert_eq!(hash1.len(), 64); // SHA256 hex is 64 chars
    }

    // Mock implementations for testing
    struct MockAuditEventRepository;

    #[async_trait]
    impl crate::governance::compliance_storage::AuditEventRepository for MockAuditEventRepository {
        async fn save(&self, _event: &AuditEvent) -> crate::governance::compliance_storage::StorageResult<()> {
            Ok(())
        }

        async fn get_by_id(
            &self,
            _id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Option<AuditEvent>> {
            Ok(None)
        }

        async fn query(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<AuditEvent>> {
            Ok(Vec::new())
        }

        async fn verify_integrity(
            &self,
        ) -> crate::governance::compliance_storage::StorageResult<bool> {
            Ok(true)
        }

        async fn delete_older_than(
            &self,
            _date: DateTime<Utc>,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }

        async fn count(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }

        async fn get_by_project(
            &self,
            _project_id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<AuditEvent>> {
            Ok(Vec::new())
        }
    }

    struct MockEnforcementAuditEventRepository;

    #[async_trait]
    impl crate::governance::compliance_storage::EnforcementAuditEventRepository
        for MockEnforcementAuditEventRepository
    {
        async fn save(
            &self,
            _event: &EnforcementAuditEvent,
        ) -> crate::governance::compliance_storage::StorageResult<()> {
            Ok(())
        }

        async fn query(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<EnforcementAuditEvent>> {
            Ok(Vec::new())
        }

        async fn get_by_project(
            &self,
            _project_id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<EnforcementAuditEvent>> {
            Ok(Vec::new())
        }

        async fn get_by_standard(
            &self,
            _standard_id: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<EnforcementAuditEvent>> {
            Ok(Vec::new())
        }

        async fn count(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }
    }

    struct MockReportGenerationEventRepository;

    #[async_trait]
    impl crate::governance::compliance_storage::ReportGenerationEventRepository
        for MockReportGenerationEventRepository
    {
        async fn save(
            &self,
            _event: &ReportGenerationEvent,
        ) -> crate::governance::compliance_storage::StorageResult<()> {
            Ok(())
        }

        async fn query(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<ReportGenerationEvent>> {
            Ok(Vec::new())
        }

        async fn get_by_user(
            &self,
            _user: &str,
        ) -> crate::governance::compliance_storage::StorageResult<Vec<ReportGenerationEvent>> {
            Ok(Vec::new())
        }

        async fn count(
            &self,
            _filters: &AuditFilters,
        ) -> crate::governance::compliance_storage::StorageResult<usize> {
            Ok(0)
        }
    }
}
