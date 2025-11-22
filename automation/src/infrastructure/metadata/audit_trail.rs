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
    pub fn new(path: impl AsRef<Path>) -> crate::infrastructure::metadata::MetadataResult<Self> {
        let path = path.as_ref().to_path_buf();

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(crate::infrastructure::metadata::error::MetadataError::Io)?;
        }

        // Load existing entries
        let mut entries = Vec::new();
        let mut next_id = 1u64;

        if path.exists() {
            let file = std::fs::File::open(&path)
                .map_err(crate::infrastructure::metadata::error::MetadataError::Io)?;

            let reader = BufReader::new(file);
            for line in reader.lines() {
                let line =
                    line.map_err(crate::infrastructure::metadata::error::MetadataError::Io)?;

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
    pub fn record(
        &mut self,
        mut entry: AuditEntry,
    ) -> crate::infrastructure::metadata::MetadataResult<()> {
        entry.id = self.next_id;
        self.next_id += 1;

        // Append to file
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(crate::infrastructure::metadata::error::MetadataError::Io)?;

        let line = serde_json::to_string(&entry).map_err(|e| {
            crate::infrastructure::metadata::error::MetadataError::serialization(format!(
                "Failed to serialize audit entry: {}",
                e
            ))
        })?;

        writeln!(file, "{}", line)
            .map_err(crate::infrastructure::metadata::error::MetadataError::Io)?;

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
    pub fn entries_in_range(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<&AuditEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.timestamp >= start && entry.timestamp <= end)
            .collect()
    }

    /// Clear audit trail (for testing)
    pub fn clear(&mut self) -> crate::infrastructure::metadata::MetadataResult<()> {
        self.entries.clear();
        self.next_id = 1;

        // Truncate file
        std::fs::File::create(&self.path)
            .map_err(crate::infrastructure::metadata::error::MetadataError::Io)?;

        Ok(())
    }
}
