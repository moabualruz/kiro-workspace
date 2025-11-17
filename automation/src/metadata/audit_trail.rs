//! Audit trail for metadata changes
//!
//! Provides immutable audit trail for all metadata operations with querying support.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

/// Audit entry for a metadata change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    /// Unique entry ID
    pub id: u64,

    /// Timestamp of the change
    pub timestamp: DateTime<Utc>,

    /// Actor who made the change
    pub actor: Option<String>,

    /// Action performed
    pub action: String,

    /// Resource being modified
    pub resource: String,

    /// Before value (for updates/deletes)
    pub before: Option<Value>,

    /// After value (for creates/updates)
    pub after: Option<Value>,

    /// Reason for the change
    pub reason: Option<String>,

    /// Additional metadata
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

impl AuditEntry {
    /// Create a new audit entry
    pub fn new(id: u64, action: impl Into<String>, resource: impl Into<String>) -> Self {
        AuditEntry {
            id,
            timestamp: Utc::now(),
            actor: None,
            action: action.into(),
            resource: resource.into(),
            before: None,
            after: None,
            reason: None,
            metadata: HashMap::new(),
        }
    }

    /// Set the actor
    pub fn with_actor(mut self, actor: impl Into<String>) -> Self {
        self.actor = Some(actor.into());
        self
    }

    /// Set the before value
    pub fn with_before(mut self, before: Value) -> Self {
        self.before = Some(before);
        self
    }

    /// Set the after value
    pub fn with_after(mut self, after: Value) -> Self {
        self.after = Some(after);
        self
    }

    /// Set the reason
    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// Audit trail filter for querying
#[derive(Debug, Clone, Default)]
pub struct AuditFilter {
    /// Filter by actor
    pub actor: Option<String>,

    /// Filter by action
    pub action: Option<String>,

    /// Filter by resource
    pub resource: Option<String>,

    /// Filter by start time
    pub start_time: Option<DateTime<Utc>>,

    /// Filter by end time
    pub end_time: Option<DateTime<Utc>>,

    /// Limit number of results
    pub limit: Option<usize>,

    /// Offset for pagination
    pub offset: Option<usize>,
}

impl AuditFilter {
    /// Create a new filter
    pub fn new() -> Self {
        AuditFilter::default()
    }

    /// Filter by actor
    pub fn with_actor(mut self, actor: impl Into<String>) -> Self {
        self.actor = Some(actor.into());
        self
    }

    /// Filter by action
    pub fn with_action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    /// Filter by resource
    pub fn with_resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    /// Filter by time range
    pub fn with_time_range(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.start_time = Some(start);
        self.end_time = Some(end);
        self
    }

    /// Set limit
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set offset
    pub fn with_offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Check if entry matches filter
    pub fn matches(&self, entry: &AuditEntry) -> bool {
        if let Some(ref actor) = self.actor {
            if entry.actor.as_ref() != Some(actor) {
                return false;
            }
        }

        if let Some(ref action) = self.action {
            if entry.action != *action {
                return false;
            }
        }

        if let Some(ref resource) = self.resource {
            if entry.resource != *resource {
                return false;
            }
        }

        if let Some(start_time) = self.start_time {
            if entry.timestamp < start_time {
                return false;
            }
        }

        if let Some(end_time) = self.end_time {
            if entry.timestamp > end_time {
                return false;
            }
        }

        true
    }
}

/// Audit trail for metadata changes
pub struct AuditTrail {
    /// Path to audit trail file
    path: std::path::PathBuf,

    /// In-memory cache of entries
    entries: Vec<AuditEntry>,

    /// Next entry ID
    next_id: u64,
}

impl AuditTrail {
    /// Create a new audit trail
    pub fn new(path: impl AsRef<Path>) -> crate::metadata::MetadataResult<Self> {
        let path = path.as_ref().to_path_buf();

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                crate::metadata::error::MetadataError::Io(e)
            })?;
        }

        // Load existing entries
        let mut entries = Vec::new();
        let mut next_id = 1u64;

        if path.exists() {
            let file = std::fs::File::open(&path).map_err(|e| {
                crate::metadata::error::MetadataError::Io(e)
            })?;

            let reader = BufReader::new(file);
            for line in reader.lines() {
                let line = line.map_err(|e| {
                    crate::metadata::error::MetadataError::Io(e)
                })?;

                if let Ok(entry) = serde_json::from_str::<AuditEntry>(&line) {
                    next_id = next_id.max(entry.id + 1);
                    entries.push(entry);
                }
            }
        }

        Ok(AuditTrail {
            path,
            entries,
            next_id,
        })
    }

    /// Record an audit entry
    pub fn record(&mut self, mut entry: AuditEntry) -> crate::metadata::MetadataResult<()> {
        entry.id = self.next_id;
        self.next_id += 1;

        // Append to file
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| crate::metadata::error::MetadataError::Io(e))?;

        let line = serde_json::to_string(&entry).map_err(|e| {
            crate::metadata::error::MetadataError::serialization(
                format!("Failed to serialize audit entry: {}", e),
            )
        })?;

        writeln!(file, "{}", line).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })?;

        // Add to in-memory cache
        self.entries.push(entry);

        Ok(())
    }

    /// Query audit trail
    pub fn query(&self, filter: &AuditFilter) -> Vec<&AuditEntry> {
        let mut results: Vec<&AuditEntry> = self
            .entries
            .iter()
            .filter(|entry| filter.matches(entry))
            .collect();

        // Apply offset
        if let Some(offset) = filter.offset {
            results = results.into_iter().skip(offset).collect();
        }

        // Apply limit
        if let Some(limit) = filter.limit {
            results.truncate(limit);
        }

        results
    }

    /// Get all entries
    pub fn all_entries(&self) -> &[AuditEntry] {
        &self.entries
    }

    /// Get entries for a specific resource
    pub fn entries_for_resource(&self, resource: &str) -> Vec<&AuditEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.resource == resource)
            .collect()
    }

    /// Get entries by actor
    pub fn entries_by_actor(&self, actor: &str) -> Vec<&AuditEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.actor.as_deref() == Some(actor))
            .collect()
    }

    /// Get entries in time range
    pub fn entries_in_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<&AuditEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.timestamp >= start && entry.timestamp <= end)
            .collect()
    }

    /// Clear audit trail (for testing)
    pub fn clear(&mut self) -> crate::metadata::MetadataResult<()> {
        self.entries.clear();
        self.next_id = 1;

        // Truncate file
        std::fs::File::create(&self.path).map_err(|e| {
            crate::metadata::error::MetadataError::Io(e)
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_audit_entry_creation() {
        let entry = AuditEntry::new(1, "create", "project1");
        assert_eq!(entry.id, 1);
        assert_eq!(entry.action, "create");
        assert_eq!(entry.resource, "project1");
    }

    #[test]
    fn test_audit_entry_builder() {
        let entry = AuditEntry::new(1, "update", "project1")
            .with_actor("user1")
            .with_reason("Updated metadata");

        assert_eq!(entry.actor, Some("user1".to_string()));
        assert_eq!(entry.reason, Some("Updated metadata".to_string()));
    }

    #[test]
    fn test_audit_trail_creation() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");
        let trail = AuditTrail::new(&trail_path).unwrap();

        assert!(trail.all_entries().is_empty());
    }

    #[test]
    fn test_audit_trail_record() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");
        let mut trail = AuditTrail::new(&trail_path).unwrap();

        let entry = AuditEntry::new(0, "create", "project1").with_actor("user1");
        trail.record(entry).unwrap();

        assert_eq!(trail.all_entries().len(), 1);
        assert_eq!(trail.all_entries()[0].id, 1);
    }

    #[test]
    fn test_audit_trail_query() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");
        let mut trail = AuditTrail::new(&trail_path).unwrap();

        trail
            .record(AuditEntry::new(0, "create", "project1").with_actor("user1"))
            .unwrap();
        trail
            .record(AuditEntry::new(0, "update", "project1").with_actor("user2"))
            .unwrap();
        trail
            .record(AuditEntry::new(0, "create", "project2").with_actor("user1"))
            .unwrap();

        let filter = AuditFilter::new().with_actor("user1");
        let results = trail.query(&filter);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_audit_trail_persistence() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");

        {
            let mut trail = AuditTrail::new(&trail_path).unwrap();
            trail
                .record(AuditEntry::new(0, "create", "project1"))
                .unwrap();
        }

        let trail = AuditTrail::new(&trail_path).unwrap();
        assert_eq!(trail.all_entries().len(), 1);
    }
}
