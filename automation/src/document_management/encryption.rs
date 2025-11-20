//! Document Encryption and Key Management

use crate::document_management::{DocumentError, DocumentResult};
use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use async_trait::async_trait;
use rand::Rng;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Encryption key
#[derive(Clone)]
pub struct EncryptionKey {
    /// Key ID for rotation tracking
    pub key_id: String,
    /// The actual key material (256 bits for AES-256)
    key_material: [u8; 32],
    /// Creation timestamp
    pub created_at: String,
    /// Is this key active for encryption
    pub is_active: bool,
}

impl EncryptionKey {
    /// Create new encryption key
    pub fn new(key_id: impl Into<String>) -> Self {
        let mut rng = rand::thread_rng();
        let mut key_material = [0u8; 32];
        rng.fill(&mut key_material);

        EncryptionKey {
            key_id: key_id.into(),
            key_material,
            created_at: chrono::Utc::now().to_rfc3339(),
            is_active: true,
        }
    }

    /// Create from raw key material (for testing/import)
    pub fn from_material(key_id: impl Into<String>, material: [u8; 32]) -> Self {
        EncryptionKey {
            key_id: key_id.into(),
            key_material: material,
            created_at: chrono::Utc::now().to_rfc3339(),
            is_active: true,
        }
    }

    /// Get the key material
    pub fn material(&self) -> &[u8; 32] {
        &self.key_material
    }
}

/// Encrypted document
#[derive(Debug, Clone)]
pub struct EncryptedDocument {
    /// Key ID used for encryption
    pub key_id: String,
    /// Nonce (IV) for AES-GCM
    pub nonce: Vec<u8>,
    /// Encrypted content
    pub ciphertext: Vec<u8>,
    /// Authentication tag
    pub tag: Vec<u8>,
}

impl EncryptedDocument {
    /// Serialize to bytes for storage
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut result = Vec::new();

        // Store key_id length and value
        let key_id_bytes = self.key_id.as_bytes();
        result.extend_from_slice(&(key_id_bytes.len() as u32).to_le_bytes());
        result.extend_from_slice(key_id_bytes);

        // Store nonce length and value
        result.extend_from_slice(&(self.nonce.len() as u32).to_le_bytes());
        result.extend_from_slice(&self.nonce);

        // Store tag length and value
        result.extend_from_slice(&(self.tag.len() as u32).to_le_bytes());
        result.extend_from_slice(&self.tag);

        // Store ciphertext
        result.extend_from_slice(&(self.ciphertext.len() as u32).to_le_bytes());
        result.extend_from_slice(&self.ciphertext);

        result
    }

    /// Deserialize from bytes
    pub fn from_bytes(data: &[u8]) -> DocumentResult<Self> {
        let mut offset = 0;

        // Read key_id
        if offset + 4 > data.len() {
            return Err(DocumentError::corrupted_document("Invalid encrypted document format"));
        }
        let key_id_len = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        if offset + key_id_len > data.len() {
            return Err(DocumentError::corrupted_document("Invalid key_id in encrypted document"));
        }
        let key_id = String::from_utf8(data[offset..offset + key_id_len].to_vec())
            .map_err(|_| DocumentError::corrupted_document("Invalid key_id encoding"))?;
        offset += key_id_len;

        // Read nonce
        if offset + 4 > data.len() {
            return Err(DocumentError::corrupted_document("Invalid nonce length in encrypted document"));
        }
        let nonce_len = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        if offset + nonce_len > data.len() {
            return Err(DocumentError::corrupted_document("Invalid nonce in encrypted document"));
        }
        let nonce = data[offset..offset + nonce_len].to_vec();
        offset += nonce_len;

        // Read tag
        if offset + 4 > data.len() {
            return Err(DocumentError::corrupted_document("Invalid tag length in encrypted document"));
        }
        let tag_len = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        if offset + tag_len > data.len() {
            return Err(DocumentError::corrupted_document("Invalid tag in encrypted document"));
        }
        let tag = data[offset..offset + tag_len].to_vec();
        offset += tag_len;

        // Read ciphertext
        if offset + 4 > data.len() {
            return Err(DocumentError::corrupted_document("Invalid ciphertext length in encrypted document"));
        }
        let ciphertext_len = u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;
        offset += 4;

        if offset + ciphertext_len > data.len() {
            return Err(DocumentError::corrupted_document("Invalid ciphertext in encrypted document"));
        }
        let ciphertext = data[offset..offset + ciphertext_len].to_vec();

        Ok(EncryptedDocument {
            key_id,
            nonce,
            ciphertext,
            tag,
        })
    }
}

/// Encryption service trait
#[async_trait]
pub trait EncryptionService: Send + Sync {
    /// Encrypt document content
    async fn encrypt(&self, content: &[u8]) -> DocumentResult<EncryptedDocument>;

    /// Decrypt document content
    async fn decrypt(&self, encrypted: &EncryptedDocument) -> DocumentResult<Vec<u8>>;

    /// Rotate encryption key
    async fn rotate_key(&self) -> DocumentResult<String>;

    /// Get active key ID
    async fn get_active_key_id(&self) -> DocumentResult<String>;

    /// Add key (for key import/recovery)
    async fn add_key(&self, key: EncryptionKey) -> DocumentResult<()>;

    /// Deactivate key (for key rotation)
    async fn deactivate_key(&self, key_id: &str) -> DocumentResult<()>;
}

/// Default encryption service implementation
pub struct DefaultEncryptionService {
    /// Active encryption key
    active_key: Arc<Mutex<EncryptionKey>>,
    /// Key history for decryption of old documents
    key_history: Arc<Mutex<HashMap<String, EncryptionKey>>>,
}

impl DefaultEncryptionService {
    /// Create new encryption service with a generated key
    pub fn new() -> Self {
        let key = EncryptionKey::new("key-1");
        let mut history = HashMap::new();
        history.insert(key.key_id.clone(), key.clone());

        DefaultEncryptionService {
            active_key: Arc::new(Mutex::new(key)),
            key_history: Arc::new(Mutex::new(history)),
        }
    }

    /// Create with a specific key
    pub fn with_key(key: EncryptionKey) -> Self {
        let mut history = HashMap::new();
        history.insert(key.key_id.clone(), key.clone());

        DefaultEncryptionService {
            active_key: Arc::new(Mutex::new(key)),
            key_history: Arc::new(Mutex::new(history)),
        }
    }
}

impl Default for DefaultEncryptionService {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl EncryptionService for DefaultEncryptionService {
    async fn encrypt(&self, content: &[u8]) -> DocumentResult<EncryptedDocument> {
        let active_key = self.active_key.lock().await;

        // Generate random nonce (96 bits for AES-GCM)
        let mut rng = rand::thread_rng();
        let mut nonce_bytes = [0u8; 12];
        rng.fill(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Create cipher
        let cipher = Aes256Gcm::new_from_slice(active_key.material())
            .map_err(|_| DocumentError::encryption_error("Failed to create cipher"))?;

        // Encrypt
        let ciphertext = cipher
            .encrypt(nonce, content)
            .map_err(|_| DocumentError::encryption_error("Encryption failed"))?;

        // Extract tag and actual ciphertext
        // AES-GCM appends the 16-byte tag to the ciphertext
        if ciphertext.len() < 16 {
            return Err(DocumentError::encryption_error("Invalid ciphertext length"));
        }

        let (ct, tag) = ciphertext.split_at(ciphertext.len() - 16);

        Ok(EncryptedDocument {
            key_id: active_key.key_id.clone(),
            nonce: nonce_bytes.to_vec(),
            ciphertext: ct.to_vec(),
            tag: tag.to_vec(),
        })
    }

    async fn decrypt(&self, encrypted: &EncryptedDocument) -> DocumentResult<Vec<u8>> {
        let history = self.key_history.lock().await;

        let key = history
            .get(&encrypted.key_id)
            .ok_or_else(|| {
                DocumentError::encryption_error(format!(
                    "Key {} not found for decryption",
                    encrypted.key_id
                ))
            })?;

        // Reconstruct nonce
        if encrypted.nonce.len() != 12 {
            return Err(DocumentError::encryption_error("Invalid nonce length"));
        }
        let mut nonce_bytes = [0u8; 12];
        nonce_bytes.copy_from_slice(&encrypted.nonce);
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Create cipher
        let cipher = Aes256Gcm::new_from_slice(key.material())
            .map_err(|_| DocumentError::encryption_error("Failed to create cipher"))?;

        // Reconstruct ciphertext with tag
        let mut full_ciphertext = encrypted.ciphertext.clone();
        full_ciphertext.extend_from_slice(&encrypted.tag);

        // Decrypt
        let plaintext = cipher
            .decrypt(nonce, full_ciphertext.as_ref())
            .map_err(|_| DocumentError::encryption_error("Decryption failed"))?;

        Ok(plaintext)
    }

    async fn rotate_key(&self) -> DocumentResult<String> {
        // Create new key
        let new_key = EncryptionKey::new(format!("key-{}", uuid::Uuid::new_v4()));
        let new_key_id = new_key.key_id.clone();

        // Add to history
        let mut history = self.key_history.lock().await;
        history.insert(new_key.key_id.clone(), new_key.clone());

        // Update active key
        let mut active = self.active_key.lock().await;
        *active = new_key;

        Ok(new_key_id)
    }

    async fn get_active_key_id(&self) -> DocumentResult<String> {
        let active = self.active_key.lock().await;
        Ok(active.key_id.clone())
    }

    async fn add_key(&self, key: EncryptionKey) -> DocumentResult<()> {
        let mut history = self.key_history.lock().await;
        history.insert(key.key_id.clone(), key);
        Ok(())
    }

    async fn deactivate_key(&self, key_id: &str) -> DocumentResult<()> {
        let mut history = self.key_history.lock().await;
        if let Some(key) = history.get_mut(key_id) {
            key.is_active = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encryption_key_creation() {
        let key = EncryptionKey::new("key-1");
        assert_eq!(key.key_id, "key-1");
        assert!(key.is_active);
        assert_eq!(key.material().len(), 32);
    }

    #[test]
    fn test_encrypted_document_serialization() {
        let encrypted = EncryptedDocument {
            key_id: "key-1".to_string(),
            nonce: vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            ciphertext: vec![10, 20, 30, 40, 50],
            tag: vec![100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115],
        };

        let bytes = encrypted.to_bytes();
        let deserialized = EncryptedDocument::from_bytes(&bytes).unwrap();

        assert_eq!(deserialized.key_id, encrypted.key_id);
        assert_eq!(deserialized.nonce, encrypted.nonce);
        assert_eq!(deserialized.ciphertext, encrypted.ciphertext);
        assert_eq!(deserialized.tag, encrypted.tag);
    }

    #[tokio::test]
    async fn test_encrypt_decrypt() {
        let service = DefaultEncryptionService::new();
        let content = b"This is a secret document";

        let encrypted = service.encrypt(content).await.unwrap();
        assert!(!encrypted.ciphertext.is_empty());
        assert_eq!(encrypted.nonce.len(), 12);
        assert_eq!(encrypted.tag.len(), 16);

        let decrypted = service.decrypt(&encrypted).await.unwrap();
        assert_eq!(decrypted, content);
    }

    #[tokio::test]
    async fn test_key_rotation() {
        let service = DefaultEncryptionService::new();

        let content = b"Secret content";
        let encrypted_v1 = service.encrypt(content).await.unwrap();
        let key_id_v1 = encrypted_v1.key_id.clone();

        // Rotate key
        let new_key_id = service.rotate_key().await.unwrap();
        assert_ne!(new_key_id, key_id_v1);

        // Encrypt with new key
        let encrypted_v2 = service.encrypt(content).await.unwrap();
        assert_eq!(encrypted_v2.key_id, new_key_id);

        // Both should decrypt correctly
        let decrypted_v1 = service.decrypt(&encrypted_v1).await.unwrap();
        let decrypted_v2 = service.decrypt(&encrypted_v2).await.unwrap();

        assert_eq!(decrypted_v1, content);
        assert_eq!(decrypted_v2, content);
    }

    #[tokio::test]
    async fn test_get_active_key_id() {
        let service = DefaultEncryptionService::new();
        let key_id = service.get_active_key_id().await.unwrap();
        assert_eq!(key_id, "key-1");

        service.rotate_key().await.unwrap();
        let new_key_id = service.get_active_key_id().await.unwrap();
        assert_ne!(new_key_id, "key-1");
    }

    #[tokio::test]
    async fn test_add_key() {
        let service = DefaultEncryptionService::new();
        let key = EncryptionKey::new("imported-key");

        service.add_key(key).await.unwrap();

        // Should be able to use the key for decryption
        let history = service.key_history.lock().await;
        assert!(history.contains_key("imported-key"));
    }

    #[tokio::test]
    async fn test_deactivate_key() {
        let service = DefaultEncryptionService::new();
        let key_id = service.get_active_key_id().await.unwrap();

        service.deactivate_key(&key_id).await.unwrap();

        let history = service.key_history.lock().await;
        let key = history.get(&key_id).unwrap();
        assert!(!key.is_active);
    }

    #[tokio::test]
    async fn test_encrypt_large_document() {
        let service = DefaultEncryptionService::new();
        let large_content = vec![42u8; 1024 * 1024]; // 1MB

        let encrypted = service.encrypt(&large_content).await.unwrap();
        let decrypted = service.decrypt(&encrypted).await.unwrap();

        assert_eq!(decrypted, large_content);
    }

    #[tokio::test]
    async fn test_decrypt_with_wrong_key_fails() {
        let service1 = DefaultEncryptionService::new();
        let service2 = DefaultEncryptionService::new();

        let content = b"Secret";
        let encrypted = service1.encrypt(content).await.unwrap();

        // Try to decrypt with different service (different key)
        let result = service2.decrypt(&encrypted).await;
        assert!(result.is_err());
    }
}
