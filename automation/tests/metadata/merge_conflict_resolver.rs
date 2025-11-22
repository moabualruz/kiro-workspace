#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create_metadata(name: &str, version: &str) -> VersionedMetadata {
        let mut content = HashMap::new();
        content.insert("name".to_string(), json!(name));
        content.insert("version".to_string(), json!(version));
        VersionedMetadata::new(content)
    }

    #[test]
    fn test_no_conflicts() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test", "1.0");
        let new = create_metadata("test", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
    }

    #[test]
    fn test_only_current_changed() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test-updated", "1.0");
        let new = create_metadata("test", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
        assert_eq!(
            result.merged.content.get("name"),
            Some(&json!("test-updated"))
        );
    }

    #[test]
    fn test_only_new_changed() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test", "1.0");
        let new = create_metadata("test", "2.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
        assert_eq!(result.merged.content.get("version"), Some(&json!("2.0")));
    }

    #[test]
    fn test_both_changed_same_way() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test-updated", "1.0");
        let new = create_metadata("test-updated", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
    }

    #[test]
    fn test_modification_conflict() {
        let base = create_metadata("test", "1.0");
        let current = create_metadata("test-v1", "1.0");
        let new = create_metadata("test-v2", "1.0");

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(!result.success);
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(
            result.conflicts[0].conflict_type,
            MergeConflictType::ModificationConflict
        );
    }

    #[test]
    fn test_add_remove_conflict() {
        let mut base_content = HashMap::new();
        base_content.insert("name".to_string(), json!("test"));
        let base = VersionedMetadata::new(base_content);

        let mut current_content = HashMap::new();
        current_content.insert("name".to_string(), json!("test"));
        current_content.insert("description".to_string(), json!("A test project"));
        let current = VersionedMetadata::new(current_content);

        let mut new_content = HashMap::new();
        new_content.insert("name".to_string(), json!("test"));
        let new = VersionedMetadata::new(new_content);

        let result = MergeConflictResolver::three_way_merge(&base, &current, &new).unwrap();
        assert!(!result.success);
        assert_eq!(result.conflicts.len(), 1);
        assert_eq!(
            result.conflicts[0].conflict_type,
            MergeConflictType::AddRemoveConflict
        );
    }
}

