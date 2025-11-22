#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_retention_policy_permanent() {
        let policy = RetentionPolicy::Permanent;
        let old_date = Utc::now() - chrono::Duration::days(365);
        assert!(policy.should_retain(old_date));
    }

    #[test]
    fn test_retention_policy_days() {
        let policy = RetentionPolicy::Days(7);
        let recent_date = Utc::now() - chrono::Duration::days(3);
        let old_date = Utc::now() - chrono::Duration::days(10);

        assert!(policy.should_retain(recent_date));
        assert!(!policy.should_retain(old_date));
    }

    #[test]
    fn test_snapshot_index() {
        let mut index = SnapshotIndex::new();

        let metadata = SnapshotMetadata {
            snapshot_id: "snap-001".to_string(),
            timestamp: Utc::now(),
            project: "test-project".to_string(),
            phase: "Generation".to_string(),
            file_path: "/tmp/snap-001.json".to_string(),
            size_bytes: 1024,
            content_hash: "abc123".to_string(),
            parent_snapshot_id: None,
            retention_policy: RetentionPolicy::Permanent,
            archived: false,
        };

        index.add_entry(metadata);
        assert_eq!(index.len(), 1);
    }

    #[test]
    fn test_snapshot_storage_manager() -> WorkflowResult<()> {
        let temp_dir = TempDir::new().unwrap();
        let manager = SnapshotStorageManager::new(temp_dir.path().to_path_buf())?;

        assert_eq!(manager.get_snapshot_count(), 0);
        Ok(())
    }

    #[test]
    fn test_snapshot_storage_statistics() {
        let stats = SnapshotStorageStatistics::new();
        assert_eq!(stats.total_snapshots, 0);
        assert_eq!(stats.get_total_size_mb(), 0.0);
    }
}

