#[cfg(test)]
pub struct MemoryStorage {
    documents: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>>,
}

#[cfg(test)]
impl MemoryStorage {
    /// Create new memory storage
    pub fn new() -> Self {
        MemoryStorage {
            documents: std::sync::Arc::new(std::sync::Mutex::new(
                std::collections::HashMap::new(),
            )),
        }
    }
}

#[cfg(test)]
#[async_trait]

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_filesystem_storage_store_and_retrieve() {
        let temp_dir = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(temp_dir.path());

        let content = b"test content";
        storage.store("doc-1", content).await.unwrap();

        let retrieved = storage.retrieve("doc-1").await.unwrap();
        assert_eq!(retrieved, content);
    }

    #[tokio::test]
    async fn test_filesystem_storage_delete() {
        let temp_dir = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(temp_dir.path());

        storage.store("doc-1", b"test").await.unwrap();
        assert!(storage.exists("doc-1").await.unwrap());

        storage.delete("doc-1").await.unwrap();
        assert!(!storage.exists("doc-1").await.unwrap());
    }

    #[tokio::test]
    async fn test_filesystem_storage_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(temp_dir.path());

        let result = storage.store("doc-1", b"").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_memory_storage() {
        let storage = MemoryStorage::new();

        let content = b"test content";
        storage.store("doc-1", content).await.unwrap();

        let retrieved = storage.retrieve("doc-1").await.unwrap();
        assert_eq!(retrieved, content);

        storage.delete("doc-1").await.unwrap();
        let result = storage.retrieve("doc-1").await;
        assert!(result.is_err());
    }
}

