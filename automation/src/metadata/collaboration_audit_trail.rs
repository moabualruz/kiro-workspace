//! Collaboration audit trail for multi-user workspace operations
//!
//! Provides comprehensive audit logging for all collaboration activities including
//! concurrent updates, conflict resolutions, approvals, and feature reservations.

use crate::metadata::error::{MetadataError, MetadataResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

/// Type of collaboration event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CollaborationEventType {
    /// Concurrent update submitted
    UpdateSubmitted,

    /// Conflicts detected
    ConflictsDetected,

    /// Conflicts auto-resolved
    ConflictsAutoResolved,

    /// Manual conflict resolution applied
    ConflictsManuallyResolved,

    /// Update committed
    UpdateCommitted,

    /// Update rolled back
    UpdateRolledBack,

    /// Feature reserved
    FeatureReserved,

    /// Feature reservation released
    FeatureReleased,

    /// Feature reservation extended
    FeatureExtended,

    /// Collaborator added
    CollaboratorAdded,

    /// Approval granted
    ApprovalGranted,

    /// Approval rejected
    ApprovalRejected,

    /// Merge completed
    MergeCompleted,
}

impl std::fmt::Display for CollaborationEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CollaborationEventType::UpdateSubmitted => write!(f, "UpdateSubmitted"),
            CollaborationEventType::ConflictsDetected => write!(f, "ConflictsDetected"),
            CollaborationEventType::ConflictsAutoResolved => write!(f, "ConflictsAutoResolved"),
            CollaborationEventType::ConflictsManuallyResolved => {
                write!(f, "ConflictsManuallyResolved")
            }
            CollaborationEventType::UpdateCommitted => write!(f, "UpdateCommitted"),
            CollaborationEventType::UpdateRolledBack => write!(f, "UpdateRolledBack"),
            CollaborationEventType::FeatureReserved => write!(f, "FeatureReserved"),
            CollaborationEventType::FeatureReleased => write!(f, "FeatureReleased"),
            CollaborationEventType::FeatureExtended => write!(f, "FeatureExtended"),
            CollaborationEventType::CollaboratorAdded => write!(f, "CollaboratorAdded"),
            CollaborationEventType::ApprovalGranted => write!(f, "ApprovalGranted"),
            CollaborationEventType::ApprovalRejected => write!(f, "ApprovalRejected"),
            CollaborationEventType::MergeCompleted => write!(f, "MergeCompleted"),
        }
    }
}

/// Collaboration audit entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationAuditEntry {
    /// Unique entry ID
    pub entry_id: String,

    /// Timestamp of event
    pub timestamp: DateTime<Utc>,

    /// Type of event
    pub event_type: CollaborationEventType,

    /// Project ID
    pub project_id: String,

    /// Feature or resource name
    pub resource: String,

    /// Actor (developer)
    pub actor: String,

    /// Additional actors (for multi-party events)
    pub other_actors: Vec<String>,

    /// Event details
    pub details: HashMap<String, serde_json::Value>,

    /// Before state (if applicable)
    pub before_state: Option<serde_json::Value>,

    /// After state (if applicable)
    pub after_state: Option<serde_json::Value>,

    /// Reason or comment
    pub reason: Option<String>,

    /// Approval status (if applicable)
    pub approval_status: Option<String>,

    /// Conflict count (if applicable)
    pub conflict_count: Option<usize>,

    /// Resolution count (if applicable)
    pub resolution_count: Option<usize>,
}

impl CollaborationAuditEntry {
    /// Create a new collaboration audit entry
    pub fn new(
        event_type: CollaborationEventType,
        project_id: &str,
        resource: &str,
        actor: &str,
    ) -> Self {
        let now = Utc::now();
        CollaborationAuditEntry {
            entry_id: format!("collab-{}-{}", project_id, now.timestamp_millis()),
            timestamp: now,
            event_type,
            project_id: project_id.to_string(),
            resource: resource.to_string(),
            actor: actor.to_string(),
            other_actors: Vec::new(),
            details: HashMap::new(),
            before_state: None,
            after_state: None,
            reason: None,
            approval_status: None,
            conflict_count: None,
            resolution_count: None,
        }
    }

    /// Add a detail
    pub fn with_detail(mut self, key: String, value: serde_json::Value) -> Self {
        self.details.insert(key, value);
        self
    }

    /// Set before state
    pub fn with_before_state(mut self, state: serde_json::Value) -> Self {
        self.before_state = Some(state);
        self
    }

    /// Set after state
    pub fn with_after_state(mut self, state: serde_json::Value) -> Self {
        self.after_state = Some(state);
        self
    }

    /// Set reason
    pub fn with_reason(mut self, reason: String) -> Self {
        self.reason = Some(reason);
        self
    }

    /// Add other actor
    pub fn with_other_actor(mut self, actor: String) -> Self {
        self.other_actors.push(actor);
        self
    }

    /// Set approval status
    pub fn with_approval_status(mut self, status: String) -> Self {
        self.approval_status = Some(status);
        self
    }

    /// Set conflict count
    pub fn with_conflict_count(mut self, count: usize) -> Self {
        self.conflict_count = Some(count);
        self
    }

    /// Set resolution count
    pub fn with_resolution_count(mut self, count: usize) -> Self {
        self.resolution_count = Some(count);
        self
    }
}

/// Collaboration audit trail
pub struct CollaborationAuditTrail {
    /// File path for audit log
    log_path: std::path::PathBuf,

    /// In-memory entries (for querying)
    entries: Vec<CollaborationAuditEntry>,

    /// Retention policy (days)
    retention_days: i64,
}

impl CollaborationAuditTrail {
    /// Create a new collaboration audit trail
    pub fn new<P: AsRef<Path>>(log_path: P, retention_days: i64) -> MetadataResult<Self> {
        let path = log_path.as_ref().to_path_buf();

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                MetadataError::io_error(format!("Failed to create audit log directory: {}", e))
            })?;
        }

        Ok(CollaborationAuditTrail {
            log_path: path,
            entries: Vec::new(),
            retention_days,
        })
    }

    /// Record a collaboration event
    pub fn record(&mut self, entry: CollaborationAuditEntry) -> MetadataResult<()> {
        // Add to in-memory entries
        self.entries.push(entry.clone());

        // Write to file
        let json_line = serde_json::to_string(&entry).map_err(|e| {
            MetadataError::serialization_error(format!("Failed to serialize audit entry: {}", e))
        })?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
            .map_err(|e| MetadataError::io_error(format!("Failed to open audit log: {}", e)))?;

        writeln!(file, "{}", json_line)
            .map_err(|e| MetadataError::io_error(format!("Failed to write audit log: {}", e)))?;

        Ok(())
    }

    /// Get entries for a project
    pub fn entries_for_project(&self, project_id: &str) -> Vec<&CollaborationAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.project_id == project_id)
            .collect()
    }

    /// Get entries by actor
    pub fn entries_by_actor(&self, actor: &str) -> Vec<&CollaborationAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.actor == actor || e.other_actors.contains(&actor.to_string()))
            .collect()
    }

    /// Get entries by event type
    pub fn entries_by_type(
        &self,
        event_type: CollaborationEventType,
    ) -> Vec<&CollaborationAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.event_type == event_type)
            .collect()
    }

    /// Get entries for a resource
    pub fn entries_for_resource(
        &self,
        project_id: &str,
        resource: &str,
    ) -> Vec<&CollaborationAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.project_id == project_id && e.resource == resource)
            .collect()
    }

    /// Get all entries
    pub fn all_entries(&self) -> &[CollaborationAuditEntry] {
        &self.entries
    }

    /// Get entries within time range
    pub fn entries_in_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<&CollaborationAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.timestamp >= start && e.timestamp <= end)
            .collect()
    }

    /// Get conflict resolution statistics
    pub fn get_conflict_statistics(&self, project_id: &str) -> ConflictStatistics {
        let project_entries: Vec<_> = self.entries_for_project(project_id);

        let detected = project_entries
            .iter()
            .filter(|e| e.event_type == CollaborationEventType::ConflictsDetected)
            .count();

        let auto_resolved = project_entries
            .iter()
            .filter(|e| e.event_type == CollaborationEventType::ConflictsAutoResolved)
            .count();

        let manually_resolved = project_entries
            .iter()
            .filter(|e| e.event_type == CollaborationEventType::ConflictsManuallyResolved)
            .count();

        let total_conflicts: usize = project_entries
            .iter()
            .filter_map(|e| e.conflict_count)
            .sum();

        ConflictStatistics {
            conflicts_detected: detected,
            conflicts_auto_resolved: auto_resolved,
            conflicts_manually_resolved: manually_resolved,
            total_conflicts,
            auto_resolution_rate: if detected > 0 {
                (auto_resolved as f64 / detected as f64) * 100.0
            } else {
                0.0
            },
        }
    }

    /// Get collaboration statistics
    pub fn get_collaboration_statistics(&self, project_id: &str) -> CollaborationStatistics {
        let project_entries: Vec<_> = self.entries_for_project(project_id);

        let mut developers = std::collections::HashSet::new();
        let mut updates = 0;
        let mut reservations = 0;
        let mut approvals = 0;

        for entry in &project_entries {
            developers.insert(entry.actor.clone());
            developers.extend(entry.other_actors.clone());

            match entry.event_type {
                CollaborationEventType::UpdateSubmitted
                | CollaborationEventType::UpdateCommitted => updates += 1,
                CollaborationEventType::FeatureReserved => reservations += 1,
                CollaborationEventType::ApprovalGranted
                | CollaborationEventType::ApprovalRejected => approvals += 1,
                _ => {}
            }
        }

        CollaborationStatistics {
            total_events: project_entries.len(),
            unique_developers: developers.len(),
            concurrent_updates: updates,
            feature_reservations: reservations,
            approvals_processed: approvals,
        }
    }

    /// Clean up old entries
    pub fn cleanup_old_entries(&mut self) -> MetadataResult<usize> {
        let cutoff = Utc::now() - chrono::Duration::days(self.retention_days);
        let original_count = self.entries.len();

        self.entries.retain(|e| e.timestamp > cutoff);

        Ok(original_count - self.entries.len())
    }
}

/// Conflict resolution statistics
#[derive(Debug, Clone)]
pub struct ConflictStatistics {
    pub conflicts_detected: usize,
    pub conflicts_auto_resolved: usize,
    pub conflicts_manually_resolved: usize,
    pub total_conflicts: usize,
    pub auto_resolution_rate: f64,
}

/// Collaboration statistics
#[derive(Debug, Clone)]
pub struct CollaborationStatistics {
    pub total_events: usize,
    pub unique_developers: usize,
    pub concurrent_updates: usize,
    pub feature_reservations: usize,
    pub approvals_processed: usize,
}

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
