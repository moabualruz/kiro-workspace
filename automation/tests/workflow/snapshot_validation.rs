#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::WorkflowPhase;

    #[test]
    fn test_snapshot_validation_valid() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "abc123".to_string());

        let snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let result = SnapshotValidator::validate(&snapshot);
        assert!(result.is_valid);
    }

    #[test]
    fn test_snapshot_validation_empty_id() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "abc123".to_string());

        let mut snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        snapshot.id = String::new();

        let result = SnapshotValidator::validate(&snapshot);
        assert!(!result.is_valid);
        assert!(!result.issues.is_empty());
    }

    #[test]
    fn test_snapshot_validation_invalid_hash() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "not-hex-hash".to_string());

        let snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let result = SnapshotValidator::validate(&snapshot);
        assert!(!result.is_valid);
        assert!(!result.issues.is_empty());
    }

    #[test]
    fn test_snapshot_comparison_identical() {
        let mut files = HashMap::new();
        files.insert("file1.txt".to_string(), "abc123".to_string());

        let snapshot1 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files.clone(),
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let snapshot2 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Validation,
            files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let comparison = SnapshotValidator::compare_snapshots(&snapshot1, &snapshot2);
        assert!(comparison.are_identical());
    }

    #[test]
    fn test_snapshot_comparison_different() {
        let mut files1 = HashMap::new();
        files1.insert("file1.txt".to_string(), "abc123".to_string());

        let mut files2 = HashMap::new();
        files2.insert("file1.txt".to_string(), "def456".to_string());
        files2.insert("file2.txt".to_string(), "ghi789".to_string());

        let snapshot1 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files1,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let snapshot2 = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Validation,
            files2,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let comparison = SnapshotValidator::compare_snapshots(&snapshot1, &snapshot2);
        assert!(!comparison.are_identical());
        assert_eq!(comparison.modified_files.len(), 1);
        assert_eq!(comparison.added_files.len(), 1);
    }
}

