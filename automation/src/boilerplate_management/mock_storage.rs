//! Mock storage backends for testing

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Mock document storage for testing
pub struct MockDocumentStorage {
    documents: Arc<Mutex<HashMap<String, Vec<u8>>>>,
}

impl MockDocumentStorage {
    /// Create new mock storage
    pub fn new() -> Self {
        Self {
            documents: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Store a document
    pub async fn store(&self, id: &str, content: Vec<u8>) -> Result<(), String> {
        let mut docs = self.documents.lock().await;
        docs.insert(id.to_string(), content);
        Ok(())
    }

    /// Retrieve a document
    pub async fn retrieve(&self, id: &str) -> Result<Vec<u8>, String> {
        let docs = self.documents.lock().await;
        docs.get(id)
            .cloned()
            .ok_or_else(|| format!("Document {} not found", id))
    }

    /// Delete a document
    pub async fn delete(&self, id: &str) -> Result<(), String> {
        let mut docs = self.documents.lock().await;
        docs.remove(id);
        Ok(())
    }

    /// Check if document exists
    pub async fn exists(&self, id: &str) -> bool {
        let docs = self.documents.lock().await;
        docs.contains_key(id)
    }

    /// Get all document IDs
    pub async fn list_ids(&self) -> Vec<String> {
        let docs = self.documents.lock().await;
        docs.keys().cloned().collect()
    }

    /// Clear all documents
    pub async fn clear(&self) {
        let mut docs = self.documents.lock().await;
        docs.clear();
    }
}

impl Default for MockDocumentStorage {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock metadata database for testing
pub struct MockMetadataDatabase {
    metadata: Arc<Mutex<HashMap<String, String>>>,
}

impl MockMetadataDatabase {
    /// Create new mock database
    pub fn new() -> Self {
        Self {
            metadata: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Store metadata
    pub async fn store(&self, key: &str, value: String) -> Result<(), String> {
        let mut meta = self.metadata.lock().await;
        meta.insert(key.to_string(), value);
        Ok(())
    }

    /// Retrieve metadata
    pub async fn retrieve(&self, key: &str) -> Result<String, String> {
        let meta = self.metadata.lock().await;
        meta.get(key)
            .cloned()
            .ok_or_else(|| format!("Metadata {} not found", key))
    }

    /// Delete metadata
    pub async fn delete(&self, key: &str) -> Result<(), String> {
        let mut meta = self.metadata.lock().await;
        meta.remove(key);
        Ok(())
    }

    /// Check if metadata exists
    pub async fn exists(&self, key: &str) -> bool {
        let meta = self.metadata.lock().await;
        meta.contains_key(key)
    }

    /// Clear all metadata
    pub async fn clear(&self) {
        let mut meta = self.metadata.lock().await;
        meta.clear();
    }
}

impl Default for MockMetadataDatabase {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock audit log storage for testing
pub struct MockAuditLogStorage {
    logs: Arc<Mutex<Vec<String>>>,
}

impl MockAuditLogStorage {
    /// Create new mock audit log storage
    pub fn new() -> Self {
        Self {
            logs: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Log an event
    pub async fn log(&self, event: String) -> Result<(), String> {
        let mut logs = self.logs.lock().await;
        logs.push(event);
        Ok(())
    }

    /// Get all logs
    pub async fn get_logs(&self) -> Vec<String> {
        let logs = self.logs.lock().await;
        logs.clone()
    }

    /// Get logs for a project
    pub async fn get_project_logs(&self, project_id: &str) -> Vec<String> {
        let logs = self.logs.lock().await;
        logs.iter()
            .filter(|log| log.contains(project_id))
            .cloned()
            .collect()
    }

    /// Clear all logs
    pub async fn clear(&self) {
        let mut logs = self.logs.lock().await;
        logs.clear();
    }

    /// Get log count
    pub async fn count(&self) -> usize {
        let logs = self.logs.lock().await;
        logs.len()
    }
}

impl Default for MockAuditLogStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_document_storage() {
        let storage = MockDocumentStorage::new();
        let content = b"test content".to_vec();

        storage.store("doc-1", content.clone()).await.unwrap();
        assert!(storage.exists("doc-1").await);

        let retrieved = storage.retrieve("doc-1").await.unwrap();
        assert_eq!(retrieved, content);

        storage.delete("doc-1").await.unwrap();
        assert!(!storage.exists("doc-1").await);
    }

    #[tokio::test]
    async fn test_mock_metadata_database() {
        let db = MockMetadataDatabase::new();

        db.store("key-1", "value-1".to_string()).await.unwrap();
        assert!(db.exists("key-1").await);

        let value = db.retrieve("key-1").await.unwrap();
        assert_eq!(value, "value-1");

        db.delete("key-1").await.unwrap();
        assert!(!db.exists("key-1").await);
    }

    #[tokio::test]
    async fn test_mock_audit_log_storage() {
        let storage = MockAuditLogStorage::new();

        storage.log("event-1".to_string()).await.unwrap();
        storage.log("event-2".to_string()).await.unwrap();

        let logs = storage.get_logs().await;
        assert_eq!(logs.len(), 2);

        assert_eq!(storage.count().await, 2);

        storage.clear().await;
        assert_eq!(storage.count().await, 0);
    }
}
