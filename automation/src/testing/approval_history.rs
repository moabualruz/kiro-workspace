use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Represents a single approval action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    /// Timestamp of the approval action
    pub timestamp: DateTime<Utc>,

    /// Name of the snapshot that was approved/rejected
    pub snapshot_name: String,

    /// Action taken (Approved, Rejected, Skipped)
    pub action: ApprovalAction,

    /// User who performed the action (if available)
    pub user: Option<String>,

    /// Git commit hash if the approval was committed
    pub commit_hash: Option<String>,

    /// Additional notes about the approval
    pub notes: Option<String>,
}

/// Represents the action taken on a snapshot
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ApprovalAction {
    /// Snapshot was approved (accepted)
    Approved,

    /// Snapshot was rejected (discarded)
    Rejected,

    /// Snapshot was skipped (reviewed later)
    Skipped,
}

impl std::fmt::Display for ApprovalAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApprovalAction::Approved => write!(f, "Approved"),
            ApprovalAction::Rejected => write!(f, "Rejected"),
            ApprovalAction::Skipped => write!(f, "Skipped"),
        }
    }
}

/// Manages approval history tracking
///
/// Tracks all approval actions for audit trail and compliance purposes.
/// Stores records in a JSON file and provides query interface.
///
/// # Requirements
/// - Requirement 16: Approval History
pub struct ApprovalHistoryManager {
    history_file: PathBuf,
}

impl ApprovalHistoryManager {
    /// Create a new approval history manager
    ///
    /// # Arguments
    /// * `history_file` - Path to the approval history file
    pub fn new(history_file: impl AsRef<Path>) -> Self {
        Self {
            history_file: history_file.as_ref().to_path_buf(),
        }
    }

    /// Create a default approval history manager
    ///
    /// Uses `.kiro/approval-history.json` as the default location
    pub fn default() -> Self {
        Self::new(".kiro/approval-history.json")
    }

    /// Load all approval records from history file
    pub fn load_all(&self) -> Result<Vec<ApprovalRecord>> {
        if !self.history_file.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&self.history_file)?;
        let records: Vec<ApprovalRecord> = serde_json::from_str(&content)?;
        Ok(records)
    }

    /// Save a new approval record
    pub fn record_approval(
        &self,
        snapshot_name: String,
        action: ApprovalAction,
        user: Option<String>,
        notes: Option<String>,
    ) -> Result<()> {
        let mut records = self.load_all()?;

        let record = ApprovalRecord {
            timestamp: Utc::now(),
            snapshot_name,
            action,
            user,
            commit_hash: None,
            notes,
        };

        records.push(record);

        // Ensure directory exists
        if let Some(parent) = self.history_file.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(&records)?;
        fs::write(&self.history_file, content)?;

        Ok(())
    }

    /// Get approval records for a specific snapshot
    pub fn get_snapshot_history(&self, snapshot_name: &str) -> Result<Vec<ApprovalRecord>> {
        let records = self.load_all()?;
        Ok(records
            .into_iter()
            .filter(|r| r.snapshot_name == snapshot_name)
            .collect())
    }

    /// Get approval records for a specific action
    pub fn get_by_action(&self, action: ApprovalAction) -> Result<Vec<ApprovalRecord>> {
        let records = self.load_all()?;
        Ok(records
            .into_iter()
            .filter(|r| r.action == action)
            .collect())
    }

    /// Get approval records within a time range
    pub fn get_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<ApprovalRecord>> {
        let records = self.load_all()?;
        Ok(records
            .into_iter()
            .filter(|r| r.timestamp >= start && r.timestamp <= end)
            .collect())
    }

    /// Get approval records by user
    pub fn get_by_user(&self, user: &str) -> Result<Vec<ApprovalRecord>> {
        let records = self.load_all()?;
        Ok(records
            .into_iter()
            .filter(|r| r.user.as_deref() == Some(user))
            .collect())
    }

    /// Get the most recent approval record for a snapshot
    pub fn get_latest(&self, snapshot_name: &str) -> Result<Option<ApprovalRecord>> {
        let records = self.get_snapshot_history(snapshot_name)?;
        Ok(records.into_iter().max_by_key(|r| r.timestamp))
    }

    /// Generate a summary report of approvals
    pub fn generate_summary(&self) -> Result<ApprovalSummary> {
        let records = self.load_all()?;

        let total = records.len();
        let approved = records.iter().filter(|r| r.action == ApprovalAction::Approved).count();
        let rejected = records.iter().filter(|r| r.action == ApprovalAction::Rejected).count();
        let skipped = records.iter().filter(|r| r.action == ApprovalAction::Skipped).count();

        let unique_snapshots = records
            .iter()
            .map(|r| &r.snapshot_name)
            .collect::<std::collections::HashSet<_>>()
            .len();

        let unique_users = records
            .iter()
            .filter_map(|r| r.user.as_ref())
            .collect::<std::collections::HashSet<_>>()
            .len();

        Ok(ApprovalSummary {
            total_records: total,
            approved_count: approved,
            rejected_count: rejected,
            skipped_count: skipped,
            unique_snapshots,
            unique_users,
        })
    }
}

/// Summary statistics for approval history
#[derive(Debug, Serialize, Deserialize)]
pub struct ApprovalSummary {
    pub total_records: usize,
    pub approved_count: usize,
    pub rejected_count: usize,
    pub skipped_count: usize,
    pub unique_snapshots: usize,
    pub unique_users: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_approval_record_creation() {
        let record = ApprovalRecord {
            timestamp: Utc::now(),
            snapshot_name: "test_snapshot".to_string(),
            action: ApprovalAction::Approved,
            user: Some("test_user".to_string()),
            commit_hash: None,
            notes: None,
        };

        assert_eq!(record.snapshot_name, "test_snapshot");
        assert_eq!(record.action, ApprovalAction::Approved);
    }

    #[test]
    fn test_approval_action_display() {
        assert_eq!(ApprovalAction::Approved.to_string(), "Approved");
        assert_eq!(ApprovalAction::Rejected.to_string(), "Rejected");
        assert_eq!(ApprovalAction::Skipped.to_string(), "Skipped");
    }

    #[test]
    fn test_approval_history_manager() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let history_file = temp_dir.path().join("approval-history.json");
        let manager = ApprovalHistoryManager::new(&history_file);

        // Record an approval
        manager.record_approval(
            "test_snapshot".to_string(),
            ApprovalAction::Approved,
            Some("test_user".to_string()),
            None,
        )?;

        // Load and verify
        let records = manager.load_all()?;
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].snapshot_name, "test_snapshot");
        assert_eq!(records[0].action, ApprovalAction::Approved);

        Ok(())
    }

    #[test]
    fn test_get_snapshot_history() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let history_file = temp_dir.path().join("approval-history.json");
        let manager = ApprovalHistoryManager::new(&history_file);

        // Record multiple approvals for same snapshot
        manager.record_approval(
            "test_snapshot".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )?;

        manager.record_approval(
            "test_snapshot".to_string(),
            ApprovalAction::Rejected,
            Some("user2".to_string()),
            None,
        )?;

        manager.record_approval(
            "other_snapshot".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )?;

        // Get history for specific snapshot
        let history = manager.get_snapshot_history("test_snapshot")?;
        assert_eq!(history.len(), 2);

        Ok(())
    }

    #[test]
    fn test_get_by_action() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let history_file = temp_dir.path().join("approval-history.json");
        let manager = ApprovalHistoryManager::new(&history_file);

        manager.record_approval(
            "snapshot1".to_string(),
            ApprovalAction::Approved,
            None,
            None,
        )?;

        manager.record_approval(
            "snapshot2".to_string(),
            ApprovalAction::Rejected,
            None,
            None,
        )?;

        manager.record_approval(
            "snapshot3".to_string(),
            ApprovalAction::Approved,
            None,
            None,
        )?;

        let approved = manager.get_by_action(ApprovalAction::Approved)?;
        assert_eq!(approved.len(), 2);

        let rejected = manager.get_by_action(ApprovalAction::Rejected)?;
        assert_eq!(rejected.len(), 1);

        Ok(())
    }

    #[test]
    fn test_generate_summary() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let history_file = temp_dir.path().join("approval-history.json");
        let manager = ApprovalHistoryManager::new(&history_file);

        manager.record_approval(
            "snapshot1".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )?;

        manager.record_approval(
            "snapshot2".to_string(),
            ApprovalAction::Rejected,
            Some("user2".to_string()),
            None,
        )?;

        manager.record_approval(
            "snapshot3".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )?;

        let summary = manager.generate_summary()?;
        assert_eq!(summary.total_records, 3);
        assert_eq!(summary.approved_count, 2);
        assert_eq!(summary.rejected_count, 1);
        assert_eq!(summary.skipped_count, 0);
        assert_eq!(summary.unique_snapshots, 3);
        assert_eq!(summary.unique_users, 2);

        Ok(())
    }
}
