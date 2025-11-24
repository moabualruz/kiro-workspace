//! Snapshot Storage and Management
//!
//! Implements persistent snapshot storage with versioning, retention policies, and archival.
//! Snapshots are stored in date-based directories for easy organization and archival.
//!
//! Implements Requirements:
//! - Requirement 60: Historical Snapshots and Rollback
//! - Requirement 84: Backup, Restore, and Disaster Recovery

use crate::infrastructure::workflow::{WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::recovery::Snapshot;

/// Snapshot storage metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMetadata {
    /// Snapshot ID
    pub snapshot_id: String,
    /// Timestamp when snapshot was created
    pub timestamp: DateTime<Utc>,
    /// Project name
    pub project: String,
    /// Workflow phase
    pub phase: String,
    /// File path where snapshot is stored
    pub file_path: String,
    /// Snapshot size in bytes
    pub size_bytes: usize,
    /// Content hash for deduplication
    pub content_hash: String,
    /// Parent snapshot ID (for chains)
    pub parent_snapshot_id: Option<String>,
    /// Retention policy
    pub retention_policy: RetentionPolicy,
    /// Whether snapshot is archived
    pub is_archived: bool,
}

/// Retention policy for snapshots
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum RetentionPolicy {
    /// Keep snapshot indefinitely
    Permanent,
    /// Keep snapshot for N days
    Days(u32),
    /// Keep snapshot for N weeks
    Weeks(u32),
    /// Keep snapshot for N months
    Months(u32),
}

impl RetentionPolicy {
    /// Check if snapshot should be retained
    pub fn should_retain(&self, created_at: DateTime<Utc>) -> bool {
        let now = Utc::now();
        let duration = now.signed_duration_since(created_at);

        match self {
            RetentionPolicy::Permanent => true,
            RetentionPolicy::Days(days) => duration.num_days() < *days as i64,
            RetentionPolicy::Weeks(weeks) => duration.num_weeks() < *weeks as i64,
            RetentionPolicy::Months(months) => {
                // Approximate: 30 days per month
                duration.num_days() < (*months as i64 * 30)
            }
        }
    }
}

/// Snapshot storage index
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotIndex {
    /// Index entries
    pub entries: Vec<SnapshotMetadata>,
    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
}

impl Default for SnapshotIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl SnapshotIndex {
    /// Create a new snapshot index
    pub fn new() -> Self {
        SnapshotIndex {
            entries: Vec::new(),
            last_updated: Utc::now(),
        }
    }

    /// Add an entry to the index
    pub fn add_entry(&mut self, entry: SnapshotMetadata) {
        self.entries.push(entry);
        self.last_updated = Utc::now();
    }

    /// Find entries by project
    pub fn find_by_project(&self, project: &str) -> Vec<&SnapshotMetadata> {
        self.entries
            .iter()
            .filter(|e| e.project == project)
            .collect()
    }

    /// Find entries by snapshot ID
    pub fn find_by_id(&self, snapshot_id: &str) -> Option<&SnapshotMetadata> {
        self.entries.iter().find(|e| e.snapshot_id == snapshot_id)
    }

    /// Find entries within date range
    pub fn find_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<&SnapshotMetadata> {
        self.entries
            .iter()
            .filter(|e| e.timestamp >= start && e.timestamp <= end)
            .collect()
    }

    /// Get snapshots for a project in reverse chronological order
    pub fn get_project_snapshots_ordered(&self, project: &str) -> Vec<&SnapshotMetadata> {
        let mut snapshots = self.find_by_project(project);
        snapshots.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        snapshots
    }

    /// Get total number of entries
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if index is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Remove entry by snapshot ID
    pub fn remove_entry(&mut self, snapshot_id: &str) -> Option<SnapshotMetadata> {
        if let Some(pos) = self
            .entries
            .iter()
            .position(|e| e.snapshot_id == snapshot_id)
        {
            Some(self.entries.remove(pos))
        } else {
            None
        }
    }
}

/// Snapshot storage manager
pub struct SnapshotStorageManager {
    /// Base path for snapshots
    base_path: PathBuf,
    /// In-memory index
    index: SnapshotIndex,
}

impl SnapshotStorageManager {
    /// Create a new snapshot storage manager
    pub fn new(base_path: &Path) -> WorkflowResult<Self> {
        // Create base directory if it doesn't exist
        fs::create_dir_all(base_path).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to create snapshot directory: {}", e))
        })?;

        let mut manager = SnapshotStorageManager {
            base_path: base_path.to_path_buf(),
            index: SnapshotIndex::new(),
        };

        // Load existing index
        manager.load_index()?;

        Ok(manager)
    }

    /// Get the path for a specific date
    fn get_date_path(&self, date: DateTime<Utc>) -> PathBuf {
        let date_str = date.format("%Y-%m-%d").to_string();
        self.base_path.join(date_str)
    }

    /// Get the file path for a snapshot
    fn get_snapshot_file_path(&self, snapshot: &Snapshot) -> PathBuf {
        let date_path = self.get_date_path(snapshot.timestamp);
        let file_name = format!("{}.json", snapshot.id);
        date_path.join(file_name)
    }

    /// Save a snapshot to storage
    pub fn save_snapshot(
        &mut self,
        snapshot: &Snapshot,
        retention_policy: RetentionPolicy,
    ) -> WorkflowResult<String> {
        let file_path = self.get_snapshot_file_path(snapshot);

        // Create date directory if it doesn't exist
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                WorkflowError::PersistenceError(format!(
                    "Failed to create snapshot directory: {}",
                    e
                ))
            })?;
        }

        // Serialize snapshot to JSON
        let json = serde_json::to_string_pretty(snapshot).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to serialize snapshot: {}", e))
        })?;

        // Calculate content hash
        let content_hash = format!("{:x}", md5::compute(json.as_bytes()));

        // Write to file
        fs::write(&file_path, &json).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to write snapshot: {}", e))
        })?;

        // Get file size
        let size_bytes = json.len();

        // Add to index
        let snapshot_id = snapshot.id.clone();
        let metadata = SnapshotMetadata {
            snapshot_id: snapshot_id.clone(),
            timestamp: snapshot.timestamp,
            project: snapshot.project.clone(),
            phase: format!("{:?}", snapshot.phase),
            file_path: file_path.to_string_lossy().to_string(),
            size_bytes,
            content_hash,
            parent_snapshot_id: None,
            retention_policy,
            is_archived: false,
        };

        self.index.add_entry(metadata);

        // Save updated index
        self.save_index()?;

        Ok(snapshot_id)
    }

    /// Load a snapshot from storage
    pub fn load_snapshot(&self, snapshot_id: &str) -> WorkflowResult<Snapshot> {
        // Find entry in index
        let entry = self.index.find_by_id(snapshot_id).ok_or_else(|| {
            WorkflowError::PersistenceError(format!("Snapshot not found in index: {}", snapshot_id))
        })?;

        // Read file
        let json = fs::read_to_string(&entry.file_path).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to read snapshot file: {}", e))
        })?;

        // Deserialize snapshot
        serde_json::from_str(&json).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to deserialize snapshot: {}", e))
        })
    }

    /// Get all snapshots for a project
    pub fn get_project_snapshots(&self, project: &str) -> Vec<SnapshotMetadata> {
        self.index
            .get_project_snapshots_ordered(project)
            .into_iter()
            .cloned()
            .collect()
    }

    /// Get the most recent snapshot for a project
    pub fn get_latest_snapshot(&self, project: &str) -> Option<SnapshotMetadata> {
        self.index
            .get_project_snapshots_ordered(project)
            .first()
            .cloned()
    }

    /// Get snapshot count
    pub fn get_snapshot_count(&self) -> usize {
        self.index.len()
    }

    /// Get snapshot count for a project
    pub fn get_project_snapshot_count(&self, project: &str) -> usize {
        self.index.find_by_project(project).len()
    }

    /// Delete a snapshot
    pub fn delete_snapshot(&mut self, snapshot_id: &str) -> WorkflowResult<()> {
        // Find entry in index
        let entry = self
            .index
            .find_by_id(snapshot_id)
            .ok_or_else(|| {
                WorkflowError::PersistenceError(format!(
                    "Snapshot not found in index: {}",
                    snapshot_id
                ))
            })?
            .clone();

        // Delete file
        fs::remove_file(&entry.file_path).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to delete snapshot file: {}", e))
        })?;

        // Remove from index
        self.index.remove_entry(snapshot_id);

        // Save updated index
        self.save_index()?;

        Ok(())
    }

    /// Archive old snapshots based on retention policy
    pub fn archive_expired_snapshots(&mut self) -> WorkflowResult<usize> {
        let mut archived_count = 0;
        let mut snapshots_to_archive = Vec::new();

        // Find snapshots that should be archived
        snapshots_to_archive.extend(
            self.index.entries
                .iter()
                .filter(|entry| !entry.is_archived && !entry.retention_policy.should_retain(entry.timestamp))
                .map(|entry| &entry.snapshot_id)
                .cloned()
        );

        // Archive snapshots
        for snapshot_id in snapshots_to_archive {
            if let Some(entry) = self.index.find_by_id(&snapshot_id) {
                let archive_path = self.base_path.join("archive");
                fs::create_dir_all(&archive_path).map_err(|e| {
                    WorkflowError::PersistenceError(format!(
                        "Failed to create archive directory: {}",
                        e
                    ))
                })?;

                let file_name = format!("{}.json", snapshot_id);
                let archive_file_path = archive_path.join(file_name);

                // Move file to archive
                fs::rename(&entry.file_path, &archive_file_path).map_err(|e| {
                    WorkflowError::PersistenceError(format!("Failed to archive snapshot: {}", e))
                })?;

                // Update index
                if let Some(entry) = self
                    .index
                    .entries
                    .iter_mut()
                    .find(|e| e.snapshot_id == snapshot_id)
                {
                    entry.is_archived = true;
                    entry.file_path = archive_file_path.to_string_lossy().to_string();
                }

                archived_count += 1;
            }
        }

        // Save updated index
        self.save_index()?;

        Ok(archived_count)
    }

    /// Save index to disk
    fn save_index(&self) -> WorkflowResult<()> {
        let index_path = self.base_path.join("index.json");
        let json = serde_json::to_string_pretty(&self.index).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to serialize index: {}", e))
        })?;

        fs::write(index_path, json)
            .map_err(|e| WorkflowError::PersistenceError(format!("Failed to write index: {}", e)))
    }

    /// Load index from disk
    fn load_index(&mut self) -> WorkflowResult<()> {
        let index_path = self.base_path.join("index.json");

        if !index_path.exists() {
            // Index doesn't exist yet, that's fine
            return Ok(());
        }

        let json = fs::read_to_string(index_path)
            .map_err(|e| WorkflowError::PersistenceError(format!("Failed to read index: {}", e)))?;

        self.index = serde_json::from_str(&json).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to deserialize index: {}", e))
        })?;

        Ok(())
    }

    /// Get statistics about snapshots
    pub fn get_statistics(&self) -> SnapshotStorageStatistics {
        self.index.entries.iter().fold(
            SnapshotStorageStatistics::new(),
            |mut stats, entry| {
                stats.total_snapshots += 1;
                stats.total_size_bytes += entry.size_bytes;

                if entry.is_archived {
                    stats.archived_snapshots += 1;
                } else {
                    stats.active_snapshots += 1;
                }

                // Track per-project statistics
                stats
                    .projects
                    .entry(entry.project.clone())
                    .or_default()
                    .add_snapshot(entry.size_bytes, entry.is_archived);

                stats
            },
        )
    }
}

/// Snapshot storage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotStorageStatistics {
    /// Total number of snapshots
    pub total_snapshots: usize,
    /// Number of active snapshots
    pub active_snapshots: usize,
    /// Number of archived snapshots
    pub archived_snapshots: usize,
    /// Total size in bytes
    pub total_size_bytes: usize,
    /// Statistics per project
    pub projects: HashMap<String, ProjectSnapshotStats>,
}

impl SnapshotStorageStatistics {
    /// Create new statistics
    pub fn new() -> Self {
        SnapshotStorageStatistics {
            total_snapshots: 0,
            active_snapshots: 0,
            archived_snapshots: 0,
            total_size_bytes: 0,
            projects: HashMap::new(),
        }
    }

    /// Get total size in MB
    pub fn get_total_size_mb(&self) -> f64 {
        self.total_size_bytes as f64 / (1024.0 * 1024.0)
    }
}

impl Default for SnapshotStorageStatistics {
    fn default() -> Self {
        Self::new()
    }
}

/// Per-project snapshot statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSnapshotStats {
    /// Number of snapshots
    pub snapshot_count: usize,
    /// Total size in bytes
    pub total_size_bytes: usize,
    /// Number of archived snapshots
    pub archived_count: usize,
}

impl ProjectSnapshotStats {
    /// Create new project statistics
    pub fn new() -> Self {
        ProjectSnapshotStats {
            snapshot_count: 0,
            total_size_bytes: 0,
            archived_count: 0,
        }
    }

    /// Add a snapshot to statistics
    pub fn add_snapshot(&mut self, size_bytes: usize, is_archived: bool) {
        self.snapshot_count += 1;
        self.total_size_bytes += size_bytes;
        if is_archived {
            self.archived_count += 1;
        }
    }

    /// Get total size in MB
    pub fn get_total_size_mb(&self) -> f64 {
        self.total_size_bytes as f64 / (1024.0 * 1024.0)
    }
}

impl Default for ProjectSnapshotStats {
    fn default() -> Self {
        Self::new()
    }
}
