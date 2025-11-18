//! Unit tests for metadata operations
//!
//! Tests cover:
//! - Metadata CRUD operations
//! - Atomic transactions
//! - Conflict resolution
//! - Metadata validation

#[cfg(test)]
mod metadata_crud_tests {
    use crate::metadata::prelude::*;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_metadata_create() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test-project".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        assert!(store.write("project1", metadata).is_ok());
        assert!(store.exists("project1").unwrap());
    }

    #[test]
    fn test_metadata_read() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test-project".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        store.write("project1", metadata.clone()).unwrap();
        let read_metadata = store.read("project1").unwrap();

        assert_eq!(
            read_metadata.content.get("name"),
            metadata.content.get("name")
        );
    }

    #[test]
    fn test_metadata_update() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content1 = HashMap::new();
        content1.insert(
            "name".to_string(),
            serde_json::Value::String("test-project".to_string()),
        );
        let metadata1 = VersionedMetadata::new(content1);

        store.write("project1", metadata1).unwrap();

        let mut content2 = HashMap::new();
        content2.insert(
            "name".to_string(),
            serde_json::Value::String("updated-project".to_string()),
        );
        let metadata2 = VersionedMetadata::new(content2);

        store.write("project1", metadata2).unwrap();

        let read_metadata = store.read("project1").unwrap();
        let name_val = read_metadata.content.get("name").and_then(|v| v.as_str());
        assert_eq!(name_val, Some("updated-project"));
    }

    #[test]
    fn test_metadata_delete() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test-project".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        store.write("project1", metadata).unwrap();
        assert!(store.exists("project1").unwrap());

        store.delete("project1").unwrap();
        assert!(!store.exists("project1").unwrap());
    }

    #[test]
    fn test_metadata_list_projects() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("project1".to_string()),
        );
        let metadata = VersionedMetadata::new(content.clone());

        store.write("project1", metadata.clone()).unwrap();
        store.write("project2", metadata.clone()).unwrap();
        store.write("project3", metadata).unwrap();

        let projects = store.list_projects().unwrap();
        assert_eq!(projects.len(), 3);
        assert!(projects.contains(&"project1".to_string()));
        assert!(projects.contains(&"project2".to_string()));
        assert!(projects.contains(&"project3".to_string()));
    }

    #[test]
    fn test_metadata_get_field() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test-project".to_string()),
        );
        content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0.0".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        store.write("project1", metadata).unwrap();

        let name = store.get("project1", "name").unwrap();
        let name_str = name.as_ref().and_then(|v| v.as_str());
        assert_eq!(name_str, Some("test-project"));

        let version = store.get("project1", "version").unwrap();
        let version_str = version.as_ref().and_then(|v| v.as_str());
        assert_eq!(version_str, Some("1.0.0"));
    }

    #[test]
    fn test_metadata_set_field() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test-project".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        store.write("project1", metadata).unwrap();

        store
            .set(
                "project1",
                "version",
                serde_json::Value::String("2.0.0".to_string()),
            )
            .unwrap();

        let version = store.get("project1", "version").unwrap();
        let version_str = version.as_ref().and_then(|v| v.as_str());
        assert_eq!(version_str, Some("2.0.0"));
    }

    #[test]
    fn test_metadata_backup_restore() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test-project".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        store.write("project1", metadata.clone()).unwrap();

        let backup = store.backup("project1").unwrap();
        assert!(!backup.is_empty());

        // Modify the metadata
        let mut new_content = HashMap::new();
        new_content.insert(
            "name".to_string(),
            serde_json::Value::String("modified".to_string()),
        );
        let new_metadata = VersionedMetadata::new(new_content);
        store.write("project1", new_metadata).unwrap();

        // Restore from backup
        store.restore("project1", &backup).unwrap();

        let restored = store.read("project1").unwrap();
        let name_val = restored.content.get("name").and_then(|v| v.as_str());
        assert_eq!(name_val, Some("test-project"));
    }
}

#[cfg(test)]
mod atomic_transaction_tests {
    use crate::metadata::prelude::*;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_transaction_begin() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let tx = manager.begin_transaction().unwrap();
        assert_eq!(tx.id, 1);
        assert_eq!(tx.state, crate::metadata::TransactionState::Active);
    }

    #[test]
    fn test_transaction_sequential_ids() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let tx1 = manager.begin_transaction().unwrap();
        let tx2 = manager.begin_transaction().unwrap();
        let tx3 = manager.begin_transaction().unwrap();

        assert_eq!(tx1.id, 1);
        assert_eq!(tx2.id, 2);
        assert_eq!(tx3.id, 3);
    }

    #[test]
    fn test_transaction_write_and_commit() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let mut tx = manager.begin_transaction().unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        manager
            .write_in_transaction(&mut tx, "project1", metadata)
            .unwrap();
        manager.commit(tx).unwrap();

        let version = manager.get_version("project1").unwrap();
        assert_eq!(version, 1);
    }

    #[test]
    fn test_transaction_multiple_writes() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let mut tx = manager.begin_transaction().unwrap();

        let mut content1 = HashMap::new();
        content1.insert(
            "name".to_string(),
            serde_json::Value::String("project1".to_string()),
        );
        let metadata1 = VersionedMetadata::new(content1);

        let mut content2 = HashMap::new();
        content2.insert(
            "name".to_string(),
            serde_json::Value::String("project2".to_string()),
        );
        let metadata2 = VersionedMetadata::new(content2);

        manager
            .write_in_transaction(&mut tx, "project1", metadata1)
            .unwrap();
        manager
            .write_in_transaction(&mut tx, "project2", metadata2)
            .unwrap();

        manager.commit(tx).unwrap();

        assert_eq!(manager.get_version("project1").unwrap(), 1);
        assert_eq!(manager.get_version("project2").unwrap(), 1);
    }

    #[test]
    fn test_transaction_rollback() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let tx = manager.begin_transaction().unwrap();
        manager.rollback(tx).unwrap();

        let version = manager.get_version("project1").unwrap();
        assert_eq!(version, 0);
    }

    #[test]
    fn test_transaction_version_mismatch() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        // First transaction: create and commit
        let mut tx1 = manager.begin_transaction().unwrap();
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        let metadata = VersionedMetadata::new(content);
        manager
            .write_in_transaction(&mut tx1, "project1", metadata.clone())
            .unwrap();
        manager.commit(tx1).unwrap();

        // Second transaction: try to write with stale version
        let mut tx2 = manager.begin_transaction().unwrap();
        tx2.versions.insert("project1".to_string(), 0); // Stale version

        let result = manager.write_in_transaction(&mut tx2, "project1", metadata);
        assert!(result.is_err());
    }

    #[test]
    fn test_transaction_log_recording() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let mut tx = manager.begin_transaction().unwrap();
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        let metadata = VersionedMetadata::new(content);
        manager
            .write_in_transaction(&mut tx, "project1", metadata)
            .unwrap();
        manager.commit(tx).unwrap();

        let log = manager.transaction_log().unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].id, 1);
        assert_eq!(log[0].state, crate::metadata::TransactionState::Committed);
    }

    #[test]
    fn test_transaction_atomicity() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let mut tx = manager.begin_transaction().unwrap();

        let mut content1 = HashMap::new();
        content1.insert(
            "name".to_string(),
            serde_json::Value::String("project1".to_string()),
        );
        let metadata1 = VersionedMetadata::new(content1);

        let mut content2 = HashMap::new();
        content2.insert(
            "name".to_string(),
            serde_json::Value::String("project2".to_string()),
        );
        let metadata2 = VersionedMetadata::new(content2);

        manager
            .write_in_transaction(&mut tx, "project1", metadata1)
            .unwrap();
        manager
            .write_in_transaction(&mut tx, "project2", metadata2)
            .unwrap();

        manager.commit(tx).unwrap();

        // Both should be committed atomically
        assert_eq!(manager.get_version("project1").unwrap(), 1);
        assert_eq!(manager.get_version("project2").unwrap(), 1);
    }
}

#[cfg(test)]
mod conflict_resolution_tests {
    use crate::metadata::prelude::*;
    use crate::metadata::sync::{ConflictDetector, ConflictType, ConsistencyValidator};
    use std::collections::HashMap;

    fn create_metadata(name: &str) -> VersionedMetadata {
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String(name.to_string()),
        );
        VersionedMetadata::new(content)
    }

    #[test]
    fn test_no_conflict_detection() {
        let base = create_metadata("base");
        let local = create_metadata("base");
        let remote = create_metadata("base");

        let conflicts = ConflictDetector::detect_conflicts(&base, &local, &remote).unwrap();
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_field_conflict_detection() {
        let base = create_metadata("base");
        let local = create_metadata("local");
        let remote = create_metadata("remote");

        let conflicts = ConflictDetector::detect_conflicts(&base, &local, &remote).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].conflict_type, ConflictType::FieldConflict);
    }

    #[test]
    fn test_non_conflicting_changes() {
        let mut base_content = HashMap::new();
        base_content.insert(
            "name".to_string(),
            serde_json::Value::String("base".to_string()),
        );
        base_content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        let base = VersionedMetadata::new(base_content);

        let mut local_content = HashMap::new();
        local_content.insert(
            "name".to_string(),
            serde_json::Value::String("base".to_string()),
        );
        local_content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        local_content.insert(
            "description".to_string(),
            serde_json::Value::String("local".to_string()),
        );
        let local = VersionedMetadata::new(local_content);

        let mut remote_content = HashMap::new();
        remote_content.insert(
            "name".to_string(),
            serde_json::Value::String("base".to_string()),
        );
        remote_content.insert(
            "version".to_string(),
            serde_json::Value::String("1.0".to_string()),
        );
        remote_content.insert(
            "author".to_string(),
            serde_json::Value::String("remote".to_string()),
        );
        let remote = VersionedMetadata::new(remote_content);

        let conflicts = ConflictDetector::detect_conflicts(&base, &local, &remote).unwrap();
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_dependency_conflict_detection() {
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );

        // Create entities array manually
        let mut entity = HashMap::new();
        entity.insert(
            "name".to_string(),
            serde_json::Value::String("User".to_string()),
        );
        let mut rel = HashMap::new();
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

        let conflicts = ConflictDetector::detect_dependency_conflicts(&metadata).unwrap();
        assert!(!conflicts.is_empty());
        assert_eq!(conflicts[0].conflict_type, ConflictType::ReferenceConflict);
    }

    #[test]
    fn test_consistency_validation_valid() {
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );

        // Create entities manually
        let mut user_entity = HashMap::new();
        user_entity.insert(
            "name".to_string(),
            serde_json::Value::String("User".to_string()),
        );
        let mut rel = HashMap::new();
        rel.insert(
            "target".to_string(),
            serde_json::Value::String("Order".to_string()),
        );
        user_entity.insert(
            "relationships".to_string(),
            serde_json::Value::Array(vec![serde_json::Value::Object(serde_json::Map::from_iter(
                rel,
            ))]),
        );

        let mut order_entity = HashMap::new();
        order_entity.insert(
            "name".to_string(),
            serde_json::Value::String("Order".to_string()),
        );

        content.insert(
            "entities".to_string(),
            serde_json::Value::Array(vec![
                serde_json::Value::Object(serde_json::Map::from_iter(user_entity)),
                serde_json::Value::Object(serde_json::Map::from_iter(order_entity)),
            ]),
        );

        let metadata = VersionedMetadata::new(content);

        let issues = ConsistencyValidator::validate(&metadata).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_consistency_validation_missing_reference() {
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );

        let mut entity = HashMap::new();
        entity.insert(
            "name".to_string(),
            serde_json::Value::String("User".to_string()),
        );
        let mut rel = HashMap::new();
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

        let issues = ConsistencyValidator::validate(&metadata).unwrap();
        assert!(!issues.is_empty());
    }

    #[test]
    fn test_consistency_validation_duplicate_entity() {
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );

        let mut entity1 = HashMap::new();
        entity1.insert(
            "name".to_string(),
            serde_json::Value::String("User".to_string()),
        );

        let mut entity2 = HashMap::new();
        entity2.insert(
            "name".to_string(),
            serde_json::Value::String("User".to_string()),
        );

        content.insert(
            "entities".to_string(),
            serde_json::Value::Array(vec![
                serde_json::Value::Object(serde_json::Map::from_iter(entity1)),
                serde_json::Value::Object(serde_json::Map::from_iter(entity2)),
            ]),
        );

        let metadata = VersionedMetadata::new(content);

        let issues = ConsistencyValidator::validate(&metadata).unwrap();
        assert!(!issues.is_empty());
    }
}

#[cfg(test)]
mod metadata_validation_tests {
    use crate::core::workspace::WorkspaceIdentity;
    use crate::metadata::prelude::*;
    use crate::metadata::schema::{
        ApiMetadata, EntityMetadata, EventMetadata, FieldMetadata, IntegrationMetadata,
        IpBoundaryConfig, LearningConfig, LicensingConfig, NamespaceConfig, ProjectMetadataSchema,
        RelationshipMetadata, WorkspaceMetadataSchema,
    };

    #[test]
    fn test_workspace_metadata_schema_validation() {
        let identity = WorkspaceIdentity::personal("test-workspace");
        let schema = WorkspaceMetadataSchema::new(identity);
        assert!(schema.validate().is_ok());
    }

    #[test]
    fn test_project_metadata_schema_validation() {
        let schema = ProjectMetadataSchema::new("test-project");
        assert!(schema.validate().is_ok());
    }

    #[test]
    fn test_project_metadata_invalid_name() {
        let schema = ProjectMetadataSchema {
            name: String::new(),
            description: None,
            technology_stack: None,
            architecture: None,
            entities: Vec::new(),
            events: Vec::new(),
            apis: Vec::new(),
            integrations: Vec::new(),
            compliance_requirements: Vec::new(),
            non_functional_requirements: std::collections::HashMap::new(),
            metadata: std::collections::HashMap::new(),
        };
        assert!(schema.validate().is_err());
    }

    #[test]
    fn test_entity_metadata_validation() {
        let entity = EntityMetadata {
            name: "User".to_string(),
            description: None,
            fields: vec![FieldMetadata {
                name: "id".to_string(),
                field_type: "string".to_string(),
                required: true,
                description: None,
            }],
            relationships: Vec::new(),
        };
        assert!(entity.validate().is_ok());
    }

    #[test]
    fn test_entity_metadata_invalid_name() {
        let entity = EntityMetadata {
            name: String::new(),
            description: None,
            fields: Vec::new(),
            relationships: Vec::new(),
        };
        assert!(entity.validate().is_err());
    }

    #[test]
    fn test_field_metadata_validation() {
        let field = FieldMetadata {
            name: "id".to_string(),
            field_type: "string".to_string(),
            required: true,
            description: None,
        };
        assert!(field.validate().is_ok());
    }

    #[test]
    fn test_field_metadata_invalid_name() {
        let field = FieldMetadata {
            name: String::new(),
            field_type: "string".to_string(),
            required: true,
            description: None,
        };
        assert!(field.validate().is_err());
    }

    #[test]
    fn test_field_metadata_invalid_type() {
        let field = FieldMetadata {
            name: "id".to_string(),
            field_type: String::new(),
            required: true,
            description: None,
        };
        assert!(field.validate().is_err());
    }

    #[test]
    fn test_relationship_metadata_validation() {
        let rel = RelationshipMetadata {
            name: "orders".to_string(),
            target_entity: "Order".to_string(),
            relationship_type: "one-to-many".to_string(),
        };
        assert!(rel.validate().is_ok());
    }

    #[test]
    fn test_relationship_metadata_invalid_name() {
        let rel = RelationshipMetadata {
            name: String::new(),
            target_entity: "Order".to_string(),
            relationship_type: "one-to-many".to_string(),
        };
        assert!(rel.validate().is_err());
    }

    #[test]
    fn test_relationship_metadata_invalid_target() {
        let rel = RelationshipMetadata {
            name: "orders".to_string(),
            target_entity: String::new(),
            relationship_type: "one-to-many".to_string(),
        };
        assert!(rel.validate().is_err());
    }

    #[test]
    fn test_event_metadata_validation() {
        let event = EventMetadata {
            name: "UserCreated".to_string(),
            description: None,
            schema: std::collections::HashMap::new(),
            aggregate_id: None,
        };
        assert!(event.validate().is_ok());
    }

    #[test]
    fn test_event_metadata_invalid_name() {
        let event = EventMetadata {
            name: String::new(),
            description: None,
            schema: std::collections::HashMap::new(),
            aggregate_id: None,
        };
        assert!(event.validate().is_err());
    }

    #[test]
    fn test_api_metadata_validation() {
        let api = ApiMetadata {
            name: "UserAPI".to_string(),
            api_type: "REST".to_string(),
            version: "1.0.0".to_string(),
            endpoints: vec!["/users".to_string()],
            security: None,
        };
        assert!(api.validate().is_ok());
    }

    #[test]
    fn test_api_metadata_invalid_name() {
        let api = ApiMetadata {
            name: String::new(),
            api_type: "REST".to_string(),
            version: "1.0.0".to_string(),
            endpoints: vec![],
            security: None,
        };
        assert!(api.validate().is_err());
    }

    #[test]
    fn test_api_metadata_invalid_type() {
        let api = ApiMetadata {
            name: "UserAPI".to_string(),
            api_type: String::new(),
            version: "1.0.0".to_string(),
            endpoints: vec![],
            security: None,
        };
        assert!(api.validate().is_err());
    }

    #[test]
    fn test_integration_metadata_validation() {
        let integration = IntegrationMetadata {
            name: "PaymentGateway".to_string(),
            integration_type: "API".to_string(),
            target: "https://api.payment.com".to_string(),
            authentication: None,
            retry_policy: None,
        };
        assert!(integration.validate().is_ok());
    }

    #[test]
    fn test_integration_metadata_invalid_name() {
        let integration = IntegrationMetadata {
            name: String::new(),
            integration_type: "API".to_string(),
            target: "https://api.payment.com".to_string(),
            authentication: None,
            retry_policy: None,
        };
        assert!(integration.validate().is_err());
    }

    #[test]
    fn test_integration_metadata_invalid_type() {
        let integration = IntegrationMetadata {
            name: "PaymentGateway".to_string(),
            integration_type: String::new(),
            target: "https://api.payment.com".to_string(),
            authentication: None,
            retry_policy: None,
        };
        assert!(integration.validate().is_err());
    }

    #[test]
    fn test_learning_config_validation() {
        let config = LearningConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_learning_config_invalid_empty_boundaries() {
        let config = LearningConfig {
            enabled: true,
            includes_proprietary: false,
            includes_private: false,
            boundaries: Vec::new(),
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_licensing_config_validation() {
        let config = LicensingConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_licensing_config_invalid_empty_license() {
        let config = LicensingConfig {
            default_license: String::new(),
            enforce_compatibility: true,
            allowed_licenses: vec!["MIT".to_string()],
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_namespace_config_validation() {
        let config = NamespaceConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_namespace_config_invalid_empty_root() {
        let config = NamespaceConfig {
            strategy: "organizational".to_string(),
            root: String::new(),
            reserved: Vec::new(),
            collision_detection: true,
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_ip_boundary_config_validation() {
        let config = IpBoundaryConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_ip_boundary_config_overlapping_projects() {
        let config = IpBoundaryConfig {
            enforce: true,
            private_projects: vec!["project1".to_string()],
            commercial_projects: vec!["project1".to_string()],
            open_source_projects: Vec::new(),
        };
        assert!(config.validate().is_err());
    }
}
