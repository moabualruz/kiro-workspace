#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::FileMetadataStore;

    use tempfile::TempDir;

    #[test]
    fn test_sync_engine_creation() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let _engine = MetadataSyncEngine::new(store, audit_trail);
        // Engine created successfully
    }

    #[test]
    fn test_sync_metadata_no_conflicts() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        let mut content = std::collections::HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        engine
            .sync_metadata("project1", metadata, "user1", "Initial sync")
            .unwrap();

        let entries = engine.get_audit_entries("project1").unwrap();
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn test_sync_metadata_consistency_validation() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        // Metadata with missing reference
        let mut content = std::collections::HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        let mut entity = std::collections::HashMap::new();
        entity.insert(
            "name".to_string(),
            serde_json::Value::String("User".to_string()),
        );
        let mut rel = std::collections::HashMap::new();
        rel.insert(
            "target".to_string(),
            serde_json::Value::String("NonExistent".to_string()),
        );
        entity.insert(
            "relationships".to_string(),
            serde_json::Value::Array(vec![serde_json::Value::Object(serde_json::Map::from_iter(
                rel,
            ))]),
        );
        content.insert(
            "entities".to_string(),
            serde_json::Value::Array(vec![serde_json::Value::Object(serde_json::Map::from_iter(
                entity,
            ))]),
        );
        let metadata = VersionedMetadata::new(content);

        let result =
            engine.sync_metadata("project1", metadata, "user1", "Sync with invalid reference");
        assert!(result.is_err());
    }

    #[test]
    fn test_detect_conflicts() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        // First, write initial metadata
        let mut initial_content = std::collections::HashMap::new();
        initial_content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        initial_content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let initial_metadata = VersionedMetadata::new(initial_content);
        engine.sync_metadata("project1", initial_metadata, "user1", "Initial").unwrap();

        // Now test conflict detection with new metadata
        let mut new_content = std::collections::HashMap::new();
        new_content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        new_content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let new_metadata = VersionedMetadata::new(new_content);

        let conflicts = engine.detect_conflicts("project1", &new_metadata).unwrap();
        // No conflicts because versions match
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_validate_consistency() {
        let temp_dir = TempDir::new().unwrap();
        let store: Box<dyn MetadataStore> =
            Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let engine = MetadataSyncEngine::new(store, audit_trail);

        let mut content = std::collections::HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        let issues = engine.validate_consistency(&metadata).unwrap();
        assert!(issues.is_empty());
    }
}

