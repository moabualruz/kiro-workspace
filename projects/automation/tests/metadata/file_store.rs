#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_file_store_creation() {
        let temp_dir = TempDir::new().unwrap();
        let _store = FileMetadataStore::new(temp_dir.path()).unwrap();
        assert!(temp_dir.path().join("projects").exists());
    }

    #[test]
    fn test_write_and_read() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert("name".to_string(), Value::String("test".to_string()));

        let metadata = VersionedMetadata::new(content);
        store.write("project1", metadata.clone()).unwrap();

        let read_metadata = store.read("project1").unwrap();
        assert_eq!(read_metadata.version, metadata.version);
    }

    #[test]
    fn test_list_projects() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert("name".to_string(), Value::String("test".to_string()));

        let metadata = VersionedMetadata::new(content);
        store.write("project1", metadata.clone()).unwrap();
        store.write("project2", metadata.clone()).unwrap();

        let projects = store.list_projects().unwrap();
        assert_eq!(projects.len(), 2);
        assert!(projects.contains(&"project1".to_string()));
        assert!(projects.contains(&"project2".to_string()));
    }

    #[test]
    fn test_backup_and_restore() {
        let temp_dir = TempDir::new().unwrap();
        let mut store = FileMetadataStore::new(temp_dir.path()).unwrap();

        let mut content = HashMap::new();
        content.insert("name".to_string(), Value::String("test".to_string()));

        let metadata = VersionedMetadata::new(content);
        store.write("project1", metadata.clone()).unwrap();

        let backup = store.backup("project1").unwrap();
        store.delete("project1").unwrap();
        assert!(!store.exists("project1").unwrap());

        store.restore("project1", &backup).unwrap();
        assert!(store.exists("project1").unwrap());
    }
}

