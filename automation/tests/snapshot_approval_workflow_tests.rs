//! Tests for snapshot approval workflow
//!
//! Tests the approval workflow functionality including:
//! - Approval history tracking
//! - Approval record management
//! - Query interface for approval records
//! - Summary generation
//!
//! Requirements:
//! - Requirement 6: Explicit Approval Workflow
//! - Requirement 16: Approval History
//! - Requirement 22: Snapshot Review Tool

use chrono::Utc;
use tempfile::TempDir;

// Import from workspace_tools crate
use workspace_tools::testing::approval_history::{
    ApprovalAction, ApprovalHistoryManager, ApprovalRecord,
};

#[test]
fn test_approval_record_creation() {
    let record = ApprovalRecord {
        timestamp: Utc::now(),
        snapshot_name: "test_scaffold_command".to_string(),
        action: ApprovalAction::Approved,
        user: Some("developer".to_string()),
        commit_hash: Some("abc123def456".to_string()),
        notes: Some("Approved after review".to_string()),
    };

    assert_eq!(record.snapshot_name, "test_scaffold_command");
    assert_eq!(record.action, ApprovalAction::Approved);
    assert_eq!(record.user, Some("developer".to_string()));
}

#[test]
fn test_approval_action_display() {
    assert_eq!(ApprovalAction::Approved.to_string(), "Approved");
    assert_eq!(ApprovalAction::Rejected.to_string(), "Rejected");
    assert_eq!(ApprovalAction::Skipped.to_string(), "Skipped");
}

#[test]
fn test_approval_history_manager_creation() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Should be able to load empty history
    let records = manager.load_all().expect("Failed to load history");
    assert_eq!(records.len(), 0);
}

#[test]
fn test_record_approval_action() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record an approval
    manager
        .record_approval(
            "test_scaffold_command".to_string(),
            ApprovalAction::Approved,
            Some("developer".to_string()),
            Some("Looks good".to_string()),
        )
        .expect("Failed to record approval");

    // Load and verify
    let records = manager.load_all().expect("Failed to load history");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].snapshot_name, "test_scaffold_command");
    assert_eq!(records[0].action, ApprovalAction::Approved);
    assert_eq!(records[0].user, Some("developer".to_string()));
    assert_eq!(records[0].notes, Some("Looks good".to_string()));
}

#[test]
fn test_record_rejection_action() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record a rejection
    manager
        .record_approval(
            "test_generation_command".to_string(),
            ApprovalAction::Rejected,
            Some("reviewer".to_string()),
            Some("Needs more work".to_string()),
        )
        .expect("Failed to record rejection");

    // Load and verify
    let records = manager.load_all().expect("Failed to load history");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].action, ApprovalAction::Rejected);
}

#[test]
fn test_multiple_approval_records() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record multiple approvals
    manager
        .record_approval(
            "snapshot1".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )
        .expect("Failed to record approval 1");

    manager
        .record_approval(
            "snapshot2".to_string(),
            ApprovalAction::Rejected,
            Some("user2".to_string()),
            None,
        )
        .expect("Failed to record approval 2");

    manager
        .record_approval(
            "snapshot3".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )
        .expect("Failed to record approval 3");

    // Load and verify
    let records = manager.load_all().expect("Failed to load history");
    assert_eq!(records.len(), 3);
}

#[test]
fn test_get_snapshot_history() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record multiple approvals for same snapshot
    manager
        .record_approval(
            "test_snapshot".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )
        .expect("Failed to record approval 1");

    manager
        .record_approval(
            "test_snapshot".to_string(),
            ApprovalAction::Rejected,
            Some("user2".to_string()),
            None,
        )
        .expect("Failed to record approval 2");

    manager
        .record_approval(
            "other_snapshot".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )
        .expect("Failed to record approval 3");

    // Get history for specific snapshot
    let history = manager
        .get_snapshot_history("test_snapshot")
        .expect("Failed to get snapshot history");
    assert_eq!(history.len(), 2);
    assert!(history.iter().all(|r| r.snapshot_name == "test_snapshot"));
}

#[test]
fn test_get_by_action() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record approvals with different actions
    manager
        .record_approval(
            "snapshot1".to_string(),
            ApprovalAction::Approved,
            None,
            None,
        )
        .expect("Failed to record approval 1");

    manager
        .record_approval(
            "snapshot2".to_string(),
            ApprovalAction::Rejected,
            None,
            None,
        )
        .expect("Failed to record approval 2");

    manager
        .record_approval(
            "snapshot3".to_string(),
            ApprovalAction::Approved,
            None,
            None,
        )
        .expect("Failed to record approval 3");

    manager
        .record_approval(
            "snapshot4".to_string(),
            ApprovalAction::Skipped,
            None,
            None,
        )
        .expect("Failed to record approval 4");

    // Get by action
    let approved = manager
        .get_by_action(ApprovalAction::Approved)
        .expect("Failed to get approved");
    assert_eq!(approved.len(), 2);

    let rejected = manager
        .get_by_action(ApprovalAction::Rejected)
        .expect("Failed to get rejected");
    assert_eq!(rejected.len(), 1);

    let skipped = manager
        .get_by_action(ApprovalAction::Skipped)
        .expect("Failed to get skipped");
    assert_eq!(skipped.len(), 1);
}

#[test]
fn test_get_by_user() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record approvals by different users
    manager
        .record_approval(
            "snapshot1".to_string(),
            ApprovalAction::Approved,
            Some("alice".to_string()),
            None,
        )
        .expect("Failed to record approval 1");

    manager
        .record_approval(
            "snapshot2".to_string(),
            ApprovalAction::Approved,
            Some("bob".to_string()),
            None,
        )
        .expect("Failed to record approval 2");

    manager
        .record_approval(
            "snapshot3".to_string(),
            ApprovalAction::Approved,
            Some("alice".to_string()),
            None,
        )
        .expect("Failed to record approval 3");

    // Get by user
    let alice_approvals = manager
        .get_by_user("alice")
        .expect("Failed to get alice approvals");
    assert_eq!(alice_approvals.len(), 2);

    let bob_approvals = manager
        .get_by_user("bob")
        .expect("Failed to get bob approvals");
    assert_eq!(bob_approvals.len(), 1);
}

#[test]
fn test_get_latest_approval() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record multiple approvals for same snapshot
    manager
        .record_approval(
            "test_snapshot".to_string(),
            ApprovalAction::Rejected,
            Some("user1".to_string()),
            None,
        )
        .expect("Failed to record approval 1");

    manager
        .record_approval(
            "test_snapshot".to_string(),
            ApprovalAction::Approved,
            Some("user2".to_string()),
            None,
        )
        .expect("Failed to record approval 2");

    // Get latest
    let latest = manager
        .get_latest("test_snapshot")
        .expect("Failed to get latest");
    assert!(latest.is_some());
    assert_eq!(latest.unwrap().action, ApprovalAction::Approved);
}

#[test]
fn test_generate_summary() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record various approvals
    manager
        .record_approval(
            "snapshot1".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )
        .expect("Failed to record approval 1");

    manager
        .record_approval(
            "snapshot2".to_string(),
            ApprovalAction::Rejected,
            Some("user2".to_string()),
            None,
        )
        .expect("Failed to record approval 2");

    manager
        .record_approval(
            "snapshot3".to_string(),
            ApprovalAction::Approved,
            Some("user1".to_string()),
            None,
        )
        .expect("Failed to record approval 3");

    manager
        .record_approval(
            "snapshot4".to_string(),
            ApprovalAction::Skipped,
            Some("user3".to_string()),
            None,
        )
        .expect("Failed to record approval 4");

    // Generate summary
    let summary = manager
        .generate_summary()
        .expect("Failed to generate summary");

    assert_eq!(summary.total_records, 4);
    assert_eq!(summary.approved_count, 2);
    assert_eq!(summary.rejected_count, 1);
    assert_eq!(summary.skipped_count, 1);
    assert_eq!(summary.unique_snapshots, 4);
    assert_eq!(summary.unique_users, 3);
}

#[test]
fn test_approval_history_persistence() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");

    // Create manager and record approval
    {
        let manager = ApprovalHistoryManager::new(&history_file);
        manager
            .record_approval(
                "test_snapshot".to_string(),
                ApprovalAction::Approved,
                Some("user1".to_string()),
                None,
            )
            .expect("Failed to record approval");
    }

    // Create new manager and verify data persisted
    {
        let manager = ApprovalHistoryManager::new(&history_file);
        let records = manager.load_all().expect("Failed to load history");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].snapshot_name, "test_snapshot");
    }
}

#[test]
fn test_approval_history_with_date_range() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Record approvals
    manager
        .record_approval(
            "snapshot1".to_string(),
            ApprovalAction::Approved,
            None,
            None,
        )
        .expect("Failed to record approval 1");

    manager
        .record_approval(
            "snapshot2".to_string(),
            ApprovalAction::Approved,
            None,
            None,
        )
        .expect("Failed to record approval 2");

    // Get by date range
    let now = Utc::now();
    let start = now - chrono::Duration::hours(1);
    let end = now + chrono::Duration::hours(1);

    let records = manager
        .get_by_date_range(start, end)
        .expect("Failed to get by date range");
    assert_eq!(records.len(), 2);
}

#[test]
fn test_approval_history_empty_queries() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let history_file = temp_dir.path().join("approval-history.json");
    let manager = ApprovalHistoryManager::new(&history_file);

    // Query empty history
    let records = manager
        .get_snapshot_history("nonexistent")
        .expect("Failed to get snapshot history");
    assert_eq!(records.len(), 0);

    let latest = manager
        .get_latest("nonexistent")
        .expect("Failed to get latest");
    assert!(latest.is_none());
}

#[test]
fn test_approval_history_default_manager() {
    // Test that default manager can be created
    let manager = ApprovalHistoryManager::default();
    let records = manager.load_all().expect("Failed to load history");
    // Should not fail even if file doesn't exist
    assert!(records.is_empty() || !records.is_empty()); // Always true, just testing it doesn't panic
}
