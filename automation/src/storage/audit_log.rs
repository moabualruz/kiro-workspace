//! Audit log storage
//!
//! Provides append-only audit logging for compliance and traceability.
//! Logs all operations with timestamps, actors, and before/after state.

use crate::storage::{FileSystem, StorageError, StorageResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Audit entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    /// Entry ID (timestamp-based)
    pub id: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Actor (user or system component)
    pub actor: String,
    /// Operation type
    pub operation: String,
    /// Resource being operated on
    pub resource: String,
    /// Operation result (success/failure)
    pub result: String,
    /// Before state (optional)
    pub before_state: Option<String>,
    /// After state (optional)
    pub after_state: Option<String>,
    /// Additional details
    pub details: Option<String>,
}

impl AuditEntry {
    /// Create a new audit entry
    pub fn new(
        actor: impl Into<String>,
        operation: impl Into<String>,
        resource: impl Into<String>,
    ) -> Self {
        AuditEntry {
            id: format!("{}-{}", Utc::now().timestamp_millis(), uuid::Uuid::new_v4()),
            timestamp: Utc::now(),
            actor: actor.into(),
            operation: operation.into(),
            resource: resource.into(),
            result: "pending".to_string(),
            before_state: None,
            after_state: None,
            details: None,
        }
    }

    /// Mark entry as successful
    pub fn success(mut self) -> Self {
        self.result = "success".to_string();
        self
    }

    /// Mark entry as failed
    pub fn failure(mut self, reason: impl Into<String>) -> Self {
        self.result = format!("failure: {}", reason.into());
        self
    }

    /// Set before state
    pub fn with_before_state(mut self, state: impl Into<String>) -> Self {
        self.before_state = Some(state.into());
        self
    }

    /// Set after state
    pub fn with_after_state(mut self, state: impl Into<String>) -> Self {
        self.after_state = Some(state.into());
        self
    }

    /// Set details
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }
}

/// Audit log filter
#[derive(Debug, Clone)]
pub struct AuditLogFilter {
    /// Filter by actor
    pub actor: Option<String>,
    /// Filter by operation
    pub operation: Option<String>,
    /// Filter by resource
    pub resource: Option<String>,
    /// Filter by result
    pub result: Option<String>,
    /// Start time
    pub start_time: Option<DateTime<Utc>>,
    /// End time
    pub end_time: Option<DateTime<Utc>>,
}

impl Default for AuditLogFilter {
    fn default() -> Self {
        AuditLogFilter {
            actor: None,
            operation: None,
            resource: None,
            result: None,
            start_time: None,
            end_time: None,
        }
    }
}

/// Audit log storage
pub struct AuditLog {
    fs: std::sync::Arc<dyn FileSystem>,
    log_dir: PathBuf,
    log_file: PathBuf,
}

impl AuditLog {
    /// Create a new audit log
    pub fn new(fs: std::sync::Arc<dyn FileSystem>, log_dir: PathBuf) -> Self {
        let log_file = log_dir.join("audit.log");
        AuditLog {
            fs,
            log_dir,
            log_file,
        }
    }

    /// Initialize audit log
    pub async fn init(&self) -> StorageResult<()> {
        self.fs.create_dir(&self.log_dir).await?;
        Ok(())
    }

    /// Log an operation
    pub async fn log_operation(&self, entry: AuditEntry) -> StorageResult<()> {
        // Serialize entry to JSON
        let json = serde_json::to_string(&entry).map_err(|e| {
            StorageError::internal(format!("Failed to serialize audit entry: {}", e))
        })?;

        // Append to log file
        let mut content = if self.fs.exists(&self.log_file).await? {
            self.fs.read(&self.log_file).await?
        } else {
            Vec::new()
        };

        if !content.is_empty() {
            content.push(b'\n');
        }
        content.extend_from_slice(json.as_bytes());

        // Atomic write
        self.fs.atomic_write(&self.log_file, &content).await?;

        Ok(())
    }

    /// Query audit logs
    pub async fn query_logs(&self, filter: AuditLogFilter) -> StorageResult<Vec<AuditEntry>> {
        if !self.fs.exists(&self.log_file).await? {
            return Ok(Vec::new());
        }

        let content = self.fs.read(&self.log_file).await?;
        let text = String::from_utf8(content)
            .map_err(|e| StorageError::internal(format!("Invalid UTF-8 in audit log: {}", e)))?;

        let mut entries = Vec::new();

        for line in text.lines() {
            if line.is_empty() {
                continue;
            }

            let entry: AuditEntry = serde_json::from_str(line).map_err(|e| {
                StorageError::internal(format!("Failed to parse audit entry: {}", e))
            })?;

            // Apply filters
            if let Some(ref actor) = filter.actor {
                if !entry.actor.contains(actor) {
                    continue;
                }
            }

            if let Some(ref operation) = filter.operation {
                if !entry.operation.contains(operation) {
                    continue;
                }
            }

            if let Some(ref resource) = filter.resource {
                if !entry.resource.contains(resource) {
                    continue;
                }
            }

            if let Some(ref result) = filter.result {
                if !entry.result.contains(result) {
                    continue;
                }
            }

            if let Some(start_time) = filter.start_time {
                if entry.timestamp < start_time {
                    continue;
                }
            }

            if let Some(end_time) = filter.end_time {
                if entry.timestamp > end_time {
                    continue;
                }
            }

            entries.push(entry);
        }

        Ok(entries)
    }

    /// Export logs for a time range
    pub async fn export_logs(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> StorageResult<Vec<u8>> {
        let filter = AuditLogFilter {
            start_time: Some(start),
            end_time: Some(end),
            ..Default::default()
        };

        let entries = self.query_logs(filter).await?;

        // Create CSV export
        let mut csv = String::from("timestamp,actor,operation,resource,result,details\n");

        for entry in entries {
            csv.push_str(&format!(
                "\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\"\n",
                entry.timestamp,
                entry.actor,
                entry.operation,
                entry.resource,
                entry.result,
                entry.details.unwrap_or_default()
            ));
        }

        Ok(csv.into_bytes())
    }

    /// Verify audit log integrity
    pub async fn verify_integrity(&self) -> StorageResult<bool> {
        if !self.fs.exists(&self.log_file).await? {
            return Ok(true); // Empty log is valid
        }

        let content = self.fs.read(&self.log_file).await?;
        let text = String::from_utf8(content)
            .map_err(|_| StorageError::internal("Invalid UTF-8 in audit log"))?;

        // Verify each line is valid JSON
        for line in text.lines() {
            if line.is_empty() {
                continue;
            }

            if serde_json::from_str::<AuditEntry>(line).is_err() {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// Get audit log statistics
    pub async fn get_statistics(&self) -> StorageResult<AuditLogStats> {
        let filter = AuditLogFilter::default();
        let entries = self.query_logs(filter).await?;

        let mut stats = AuditLogStats {
            total_entries: entries.len(),
            success_count: 0,
            failure_count: 0,
            operations: std::collections::HashMap::new(),
            actors: std::collections::HashMap::new(),
        };

        for entry in entries {
            if entry.result.starts_with("success") {
                stats.success_count += 1;
            } else if entry.result.starts_with("failure") {
                stats.failure_count += 1;
            }

            *stats.operations.entry(entry.operation).or_insert(0) += 1;
            *stats.actors.entry(entry.actor).or_insert(0) += 1;
        }

        Ok(stats)
    }
}

/// Audit log statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogStats {
    /// Total number of entries
    pub total_entries: usize,
    /// Number of successful operations
    pub success_count: usize,
    /// Number of failed operations
    pub failure_count: usize,
    /// Operations by type
    pub operations: std::collections::HashMap<String, usize>,
    /// Operations by actor
    pub actors: std::collections::HashMap<String, usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::filesystem::LocalFileSystem;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_log_operation() {
        let temp_dir = TempDir::new().unwrap();
        let fs = std::sync::Arc::new(LocalFileSystem);
        let log = AuditLog::new(fs, temp_dir.path().to_path_buf());

        log.init().await.unwrap();

        let entry = AuditEntry::new("user1", "create", "project1")
            .success()
            .with_details("Created new project");

        log.log_operation(entry).await.unwrap();

        let entries = log.query_logs(AuditLogFilter::default()).await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "user1");
    }

    #[tokio::test]
    async fn test_query_logs() {
        let temp_dir = TempDir::new().unwrap();
        let fs = std::sync::Arc::new(LocalFileSystem);
        let log = AuditLog::new(fs, temp_dir.path().to_path_buf());

        log.init().await.unwrap();

        let entry1 = AuditEntry::new("user1", "create", "project1").success();
        let entry2 = AuditEntry::new("user2", "delete", "project2").success();

        log.log_operation(entry1).await.unwrap();
        log.log_operation(entry2).await.unwrap();

        let filter = AuditLogFilter {
            actor: Some("user1".to_string()),
            ..Default::default()
        };

        let entries = log.query_logs(filter).await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "user1");
    }

    #[tokio::test]
    async fn test_verify_integrity() {
        let temp_dir = TempDir::new().unwrap();
        let fs = std::sync::Arc::new(LocalFileSystem);
        let log = AuditLog::new(fs, temp_dir.path().to_path_buf());

        log.init().await.unwrap();

        let entry = AuditEntry::new("user1", "create", "project1").success();
        log.log_operation(entry).await.unwrap();

        let is_valid = log.verify_integrity().await.unwrap();
        assert!(is_valid);
    }
}
