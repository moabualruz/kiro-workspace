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

