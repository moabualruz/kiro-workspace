use super::hybrid_mode::MigrationLevel;
use crate::core::error::CoreError;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// Rollback snapshot for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackSnapshot {
    /// Snapshot ID
    pub id: String,
    /// Project name
    pub project_name: String,
    /// Migration level at snapshot time
    pub migration_level: MigrationLevel,
    /// Snapshot creation timestamp
    pub created_at: DateTime<Utc>,
    /// Snapshot expiration timestamp (30 days)
    pub expires_at: DateTime<Utc>,
    /// Snapshot description
    pub description: String,
    /// Snapshot data (serialized project state)
    pub snapshot_data: String,
    /// Checksum for integrity verification
    pub checksum: String,
}

impl RollbackSnapshot {
    /// Create new rollback snapshot
    pub fn new(
        project_name: String,
        migration_level: MigrationLevel,
        description: String,
        snapshot_data: String,
    ) -> Self {
        let now = Utc::now();
        let expires_at = now + Duration::days(30);
        let checksum = Self::calculate_checksum(&snapshot_data);

        RollbackSnapshot {
            id: uuid::Uuid::new_v4().to_string(),
            project_name,
            migration_level,
            created_at: now,
            expires_at,
            description,
            snapshot_data,
            checksum,
        }
    }

    /// Calculate checksum for snapshot data
    fn calculate_checksum(data: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    /// Verify snapshot integrity
    pub fn verify_integrity(&self) -> bool {
        Self::calculate_checksum(&self.snapshot_data) == self.checksum
    }

    /// Check if snapshot is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Get remaining days until expiration
    pub fn days_until_expiration(&self) -> i64 {
        (self.expires_at - Utc::now()).num_days()
    }
}

/// Rollback execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackExecutionRecord {
    /// Rollback ID
    pub id: String,
    /// Project name
    pub project_name: String,
    /// Snapshot ID used for rollback
    pub snapshot_id: String,
    /// Source migration level
    pub from_level: MigrationLevel,
    /// Target migration level
    pub to_level: MigrationLevel,
    /// Rollback status
    pub status: RollbackStatus,
    /// Executed at
    pub executed_at: DateTime<Utc>,
    /// Completed at
    pub completed_at: Option<DateTime<Utc>>,
    /// Error message if failed
    pub error_message: Option<String>,
    /// Files restored
    pub files_restored: usize,
    /// Metadata restored
    pub metadata_restored: bool,
}

/// Rollback status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RollbackStatus {
    /// Rollback in progress
    InProgress,
    /// Rollback completed successfully
    Completed,
    /// Rollback failed
    Failed,
}

impl std::fmt::Display for RollbackStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RollbackStatus::InProgress => write!(f, "In Progress"),
            RollbackStatus::Completed => write!(f, "Completed"),
            RollbackStatus::Failed => write!(f, "Failed"),
        }
    }
}

impl RollbackExecutionRecord {
    /// Create new rollback execution record
    pub fn new(
        project_name: String,
        snapshot_id: String,
        from_level: MigrationLevel,
        to_level: MigrationLevel,
    ) -> Self {
        RollbackExecutionRecord {
            id: uuid::Uuid::new_v4().to_string(),
            project_name,
            snapshot_id,
            from_level,
            to_level,
            status: RollbackStatus::InProgress,
            executed_at: Utc::now(),
            completed_at: None,
            error_message: None,
            files_restored: 0,
            metadata_restored: false,
        }
    }

    /// Mark rollback as completed
    pub fn mark_completed(&mut self) {
        self.status = RollbackStatus::Completed;
        self.completed_at = Some(Utc::now());
    }

    /// Mark rollback as failed
    pub fn mark_failed(&mut self, error: String) {
        self.status = RollbackStatus::Failed;
        self.error_message = Some(error);
        self.completed_at = Some(Utc::now());
    }

    /// Set files restored count
    pub fn set_files_restored(&mut self, count: usize) {
        self.files_restored = count;
    }

    /// Set metadata restored flag
    pub fn set_metadata_restored(&mut self, restored: bool) {
        self.metadata_restored = restored;
    }
}

/// Project rollback system
pub struct ProjectRollbackSystem {
    /// Snapshots by project
    snapshots: std::collections::HashMap<String, Vec<RollbackSnapshot>>,
    /// Rollback execution records
    execution_records: Vec<RollbackExecutionRecord>,
}

impl ProjectRollbackSystem {
    /// Create new project rollback system
    pub fn new() -> Self {
        ProjectRollbackSystem {
            snapshots: std::collections::HashMap::new(),
            execution_records: Vec::new(),
        }
    }

    /// Create and store a rollback snapshot
    pub fn create_snapshot(
        &mut self,
        project_name: String,
        migration_level: MigrationLevel,
        description: String,
        snapshot_data: String,
    ) -> Result<RollbackSnapshot, CoreError> {
        let snapshot = RollbackSnapshot::new(
            project_name.clone(),
            migration_level,
            description,
            snapshot_data,
        );

        // Verify snapshot integrity
        if !snapshot.verify_integrity() {
            return Err(CoreError::ValidationFailed(
                "Snapshot integrity check failed".to_string(),
            ));
        }

        self.snapshots
            .entry(project_name)
            .or_insert_with(Vec::new)
            .push(snapshot.clone());

        Ok(snapshot)
    }

    /// Get available snapshots for a project
    pub fn get_available_snapshots(&self, project_name: &str) -> Vec<RollbackSnapshot> {
        self.snapshots
            .get(project_name)
            .map(|snapshots| {
                snapshots
                    .iter()
                    .filter(|s| !s.is_expired())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get snapshot by ID
    pub fn get_snapshot(
        &self,
        project_name: &str,
        snapshot_id: &str,
    ) -> Result<RollbackSnapshot, CoreError> {
        self.snapshots
            .get(project_name)
            .and_then(|snapshots| snapshots.iter().find(|s| s.id == snapshot_id).cloned())
            .ok_or_else(|| CoreError::NotFound(format!("Snapshot {} not found", snapshot_id)))
    }

    /// Execute rollback
    pub fn execute_rollback(
        &mut self,
        project_name: String,
        snapshot_id: String,
        from_level: MigrationLevel,
        to_level: MigrationLevel,
    ) -> Result<RollbackExecutionRecord, CoreError> {
        // Verify snapshot exists and is valid
        let snapshot = self.get_snapshot(&project_name, &snapshot_id)?;

        if snapshot.is_expired() {
            return Err(CoreError::ValidationFailed(
                "Snapshot has expired (30-day retention period exceeded)".to_string(),
            ));
        }

        if !snapshot.verify_integrity() {
            return Err(CoreError::ValidationFailed(
                "Snapshot integrity check failed".to_string(),
            ));
        }

        let mut record =
            RollbackExecutionRecord::new(project_name, snapshot_id, from_level, to_level);
        self.execution_records.push(record.clone());

        Ok(record)
    }

    /// Complete rollback
    pub fn complete_rollback(
        &mut self,
        rollback_id: &str,
        files_restored: usize,
        metadata_restored: bool,
    ) -> Result<(), CoreError> {
        if let Some(record) = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == rollback_id)
        {
            record.set_files_restored(files_restored);
            record.set_metadata_restored(metadata_restored);
            record.mark_completed();
            Ok(())
        } else {
            Err(CoreError::NotFound(format!(
                "Rollback {} not found",
                rollback_id
            )))
        }
    }

    /// Fail rollback
    pub fn fail_rollback(&mut self, rollback_id: &str, error: String) -> Result<(), CoreError> {
        if let Some(record) = self
            .execution_records
            .iter_mut()
            .find(|r| r.id == rollback_id)
        {
            record.mark_failed(error);
            Ok(())
        } else {
            Err(CoreError::NotFound(format!(
                "Rollback {} not found",
                rollback_id
            )))
        }
    }

    /// Get rollback execution record
    pub fn get_execution_record(&self, rollback_id: &str) -> Option<RollbackExecutionRecord> {
        self.execution_records
            .iter()
            .find(|r| r.id == rollback_id)
            .cloned()
    }

    /// Get all execution records for a project
    pub fn get_project_execution_records(
        &self,
        project_name: &str,
    ) -> Vec<RollbackExecutionRecord> {
        self.execution_records
            .iter()
            .filter(|r| r.project_name == project_name)
            .cloned()
            .collect()
    }

    /// Clean up expired snapshots
    pub fn cleanup_expired_snapshots(&mut self) -> usize {
        let mut cleaned = 0;
        for snapshots in self.snapshots.values_mut() {
            let initial_len = snapshots.len();
            snapshots.retain(|s| !s.is_expired());
            cleaned += initial_len - snapshots.len();
        }
        cleaned
    }

    /// Get rollback statistics
    pub fn get_rollback_statistics(&self) -> RollbackStatistics {
        let mut stats = RollbackStatistics::default();

        for record in &self.execution_records {
            match record.status {
                RollbackStatus::InProgress => stats.in_progress += 1,
                RollbackStatus::Completed => stats.completed += 1,
                RollbackStatus::Failed => stats.failed += 1,
            }
        }

        stats.total = self.execution_records.len();
        stats.total_snapshots = self.snapshots.values().map(|s| s.len()).sum();

        stats
    }
}

impl Default for ProjectRollbackSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Rollback statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RollbackStatistics {
    pub total: usize,
    pub in_progress: usize,
    pub completed: usize,
    pub failed: usize,
    pub total_snapshots: usize,
}

impl RollbackStatistics {
    /// Get success rate
    pub fn success_rate(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            (self.completed as f64 / self.total as f64) * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rollback_snapshot_creation() {
        let snapshot = RollbackSnapshot::new(
            "project-a".to_string(),
            MigrationLevel::Metadata,
            "Before migration".to_string(),
            "snapshot data".to_string(),
        );

        assert_eq!(snapshot.project_name, "project-a");
        assert_eq!(snapshot.migration_level, MigrationLevel::Metadata);
        assert!(!snapshot.is_expired());
        assert!(snapshot.verify_integrity());
    }

    #[test]
    fn test_rollback_snapshot_expiration() {
        let mut snapshot = RollbackSnapshot::new(
            "project-a".to_string(),
            MigrationLevel::Metadata,
            "Before migration".to_string(),
            "snapshot data".to_string(),
        );

        // Manually set expiration to past
        snapshot.expires_at = Utc::now() - Duration::days(1);
        assert!(snapshot.is_expired());
    }

    #[test]
    fn test_rollback_execution_record() {
        let mut record = RollbackExecutionRecord::new(
            "project-a".to_string(),
            "snap-123".to_string(),
            MigrationLevel::Metadata,
            MigrationLevel::Unmanaged,
        );

        assert_eq!(record.status, RollbackStatus::InProgress);

        record.set_files_restored(10);
        record.set_metadata_restored(true);
        record.mark_completed();

        assert_eq!(record.status, RollbackStatus::Completed);
        assert_eq!(record.files_restored, 10);
        assert!(record.metadata_restored);
    }

    #[test]
    fn test_project_rollback_system() {
        let mut system = ProjectRollbackSystem::new();

        let snapshot = system
            .create_snapshot(
                "project-a".to_string(),
                MigrationLevel::Metadata,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        let available = system.get_available_snapshots("project-a");
        assert_eq!(available.len(), 1);

        let retrieved = system.get_snapshot("project-a", &snapshot.id).unwrap();
        assert_eq!(retrieved.id, snapshot.id);
    }

    #[test]
    fn test_project_rollback_system_execute() {
        let mut system = ProjectRollbackSystem::new();

        let snapshot = system
            .create_snapshot(
                "project-a".to_string(),
                MigrationLevel::Metadata,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        let record = system
            .execute_rollback(
                "project-a".to_string(),
                snapshot.id,
                MigrationLevel::Metadata,
                MigrationLevel::Unmanaged,
            )
            .unwrap();

        assert_eq!(record.status, RollbackStatus::InProgress);

        system.complete_rollback(&record.id, 10, true).unwrap();

        let completed = system.get_execution_record(&record.id).unwrap();
        assert_eq!(completed.status, RollbackStatus::Completed);
    }

    #[test]
    fn test_rollback_statistics() {
        let mut system = ProjectRollbackSystem::new();

        system
            .create_snapshot(
                "project-a".to_string(),
                MigrationLevel::Metadata,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        system
            .create_snapshot(
                "project-b".to_string(),
                MigrationLevel::Generation,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        let stats = system.get_rollback_statistics();
        assert_eq!(stats.total_snapshots, 2);
    }
}
