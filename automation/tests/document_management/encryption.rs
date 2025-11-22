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

