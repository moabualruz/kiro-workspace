#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::FileMetadataStore;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_atomic_transaction_manager_creation() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let tx = manager.begin_transaction().unwrap();
        assert_eq!(tx.id, 1);
    }

    #[test]
    fn test_transaction_commit() {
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
    fn test_version_mismatch() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        // Create first transaction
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

        // Create second transaction with stale version
        let mut tx2 = manager.begin_transaction().unwrap();
        tx2.versions.insert("project1".to_string(), 0); // Stale version

        let result = manager.write_in_transaction(&mut tx2, "project1", metadata);
        assert!(result.is_err());
    }
}

