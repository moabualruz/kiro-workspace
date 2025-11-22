#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upload_progress() {
        let mut progress = UploadProgress::new(1000);
        assert_eq!(progress.percentage(), 0.0);

        progress.update(500);
        assert_eq!(progress.percentage(), 50.0);

        progress.update(500);
        assert_eq!(progress.percentage(), 100.0);
        assert!(progress.is_complete);
    }

    #[test]
    fn test_upload_session() {
        let session = UploadSession::new("doc-1", 1000);
        assert!(!session.is_expired());
        assert!(!session.is_complete());
        assert_eq!(session.remaining_bytes(), 1000);
    }

    #[tokio::test]
    async fn test_large_file_handler_create_session() {
        let handler = LargeFileHandler::new();
        let session = handler.create_session("doc-1", 1000).await.unwrap();

        assert_eq!(session.document_id, "doc-1");
        assert_eq!(session.total_size, 1000);
    }

    #[tokio::test]
    async fn test_large_file_handler_validate_size() {
        let handler = LargeFileHandler::new();

        assert!(handler.validate_file_size(1000).is_ok());
        assert!(handler.validate_file_size(0).is_err());
        assert!(handler.validate_file_size(2 * 1024 * 1024 * 1024).is_err()); // 2GB
    }

    #[tokio::test]
    async fn test_large_file_handler_add_chunk() {
        let handler = LargeFileHandler::new();
        let session = handler.create_session("doc-1", 1000).await.unwrap();

        handler
            .add_chunk(&session.session_id, 0, "checksum1".to_string(), 500)
            .await
            .unwrap();

        let updated_session = handler.get_session(&session.session_id).await.unwrap();
        assert_eq!(updated_session.bytes_uploaded, 500);
    }

    #[tokio::test]
    async fn test_large_file_handler_complete_session() {
        let handler = LargeFileHandler::new();
        let session = handler.create_session("doc-1", 1000).await.unwrap();

        handler
            .add_chunk(&session.session_id, 0, "checksum1".to_string(), 1000)
            .await
            .unwrap();

        let completed = handler.complete_session(&session.session_id).await.unwrap();
        assert!(completed.is_complete());
    }

    #[tokio::test]
    async fn test_large_file_handler_cancel_session() {
        let handler = LargeFileHandler::new();
        let session = handler.create_session("doc-1", 1000).await.unwrap();

        handler.cancel_session(&session.session_id).await.unwrap();

        let result = handler.get_session(&session.session_id).await;
        assert!(result.is_err());
    }
}

