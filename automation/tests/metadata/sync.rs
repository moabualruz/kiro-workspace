#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;

    fn create_metadata_from_json(json_val: serde_json::Value) -> VersionedMetadata {
        let map = json_val.as_object().unwrap();
        let mut content = HashMap::new();
        for (k, v) in map {
            content.insert(k.clone(), v.clone());
        }
        VersionedMetadata::new(content)
    }

    #[test]
    fn test_conflict_detection_no_conflict() {
        let base = create_metadata_from_json(json!({"name": "test", "version": "1.0"}));
        let local = create_metadata_from_json(
            json!({"name": "test", "version": "1.0", "description": "local"}),
        );
        let remote = create_metadata_from_json(
            json!({"name": "test", "version": "1.0", "author": "remote"}),
        );

        let conflicts = ConflictDetector::detect_conflicts(&base, &local, &remote).unwrap();
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_conflict_detection_field_conflict() {
        let base = create_metadata_from_json(json!({"name": "test", "version": "1.0"}));
        let local = create_metadata_from_json(json!({"name": "test-local", "version": "1.0"}));
        let remote = create_metadata_from_json(json!({"name": "test-remote", "version": "1.0"}));

        let conflicts = ConflictDetector::detect_conflicts(&base, &local, &remote).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].conflict_type, ConflictType::FieldConflict);
    }

    #[test]
    fn test_consistency_validator() {
        let metadata = create_metadata_from_json(json!({
            "name": "test",
            "entities": [
                {"name": "User", "relationships": [{"target": "Order"}]},
                {"name": "Order"}
            ]
        }));

        let issues = ConsistencyValidator::validate(&metadata).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_consistency_validator_missing_reference() {
        let metadata = create_metadata_from_json(json!({
            "name": "test",
            "entities": [
                {"name": "User", "relationships": [{"target": "NonExistent"}]}
            ]
        }));

        let issues = ConsistencyValidator::validate(&metadata).unwrap();
        assert!(!issues.is_empty());
    }
}

