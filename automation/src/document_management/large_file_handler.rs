//! Large File Handling with Streaming and Progress Tracking

use crate::document_management::{DocumentError, DocumentResult};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Progress tracking for uploads
#[derive(Debug, Clone)]
pub struct UploadProgress {
    /// Total bytes to upload
    pub total_bytes: u64,
    /// Bytes uploaded so far
    pub uploaded_bytes: u64,
    /// Upload start time
    pub start_time: std::time::Instant,
    /// Is upload complete
    pub is_complete: bool,
}

impl UploadProgress {
    /// Create new progress tracker
    pub fn new(total_bytes: u64) -> Self {
        UploadProgress {
            total_bytes,
            uploaded_bytes: 0,
            start_time: std::time::Instant::now(),
            is_complete: false,
        }
    }

    /// Get progress percentage
    pub fn percentage(&self) -> f64 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.uploaded_bytes as f64 / self.total_bytes as f64) * 100.0
        }
    }

    /// Get elapsed time in seconds
    pub fn elapsed_seconds(&self) -> f64 {
        self.start_time.elapsed().as_secs_f64()
    }

    /// Get upload speed in bytes per second
    pub fn speed_bps(&self) -> f64 {
        let elapsed = self.elapsed_seconds();
        if elapsed > 0.0 {
            self.uploaded_bytes as f64 / elapsed
        } else {
            0.0
        }
    }

    /// Get estimated time remaining in seconds
    pub fn eta_seconds(&self) -> f64 {
        let speed = self.speed_bps();
        if speed > 0.0 {
            let remaining = self.total_bytes.saturating_sub(self.uploaded_bytes);
            remaining as f64 / speed
        } else {
            0.0
        }
    }

    /// Update progress
    pub fn update(&mut self, bytes_uploaded: u64) {
        self.uploaded_bytes = self.uploaded_bytes.saturating_add(bytes_uploaded);
        if self.uploaded_bytes >= self.total_bytes {
            self.is_complete = true;
        }
    }
}

/// Upload session for resumable uploads
#[derive(Debug, Clone)]
pub struct UploadSession {
    /// Session ID
    pub session_id: String,
    /// Document ID
    pub document_id: String,
    /// Total file size
    pub total_size: u64,
    /// Bytes uploaded so far
    pub bytes_uploaded: u64,
    /// Session created time
    pub created_at: std::time::Instant,
    /// Session expiry time (default: 24 hours)
    pub expires_at: std::time::Instant,
    /// Chunks uploaded (chunk index -> checksum)
    pub chunks: std::collections::HashMap<u64, String>,
}

impl UploadSession {
    /// Create new upload session
    pub fn new(document_id: impl Into<String>, total_size: u64) -> Self {
        let now = std::time::Instant::now();
        let expires_at = now + std::time::Duration::from_secs(24 * 3600); // 24 hours

        UploadSession {
            session_id: uuid::Uuid::new_v4().to_string(),
            document_id: document_id.into(),
            total_size,
            bytes_uploaded: 0,
            created_at: now,
            expires_at,
            chunks: std::collections::HashMap::new(),
        }
    }

    /// Check if session is expired
    pub fn is_expired(&self) -> bool {
        std::time::Instant::now() > self.expires_at
    }

    /// Get remaining bytes to upload
    pub fn remaining_bytes(&self) -> u64 {
        self.total_size.saturating_sub(self.bytes_uploaded)
    }

    /// Check if upload is complete
    pub fn is_complete(&self) -> bool {
        self.bytes_uploaded >= self.total_size
    }

    /// Add uploaded chunk
    pub fn add_chunk(&mut self, chunk_index: u64, checksum: String, chunk_size: u64) {
        self.chunks.insert(chunk_index, checksum);
        self.bytes_uploaded = self.bytes_uploaded.saturating_add(chunk_size);
    }
}

/// Large file handler with streaming and resumable uploads
pub struct LargeFileHandler {
    /// Chunk size for streaming (default: 5MB)
    chunk_size: u64,
    /// Maximum file size (default: 1GB)
    max_file_size: u64,
    /// Upload timeout in seconds (default: 3600 = 1 hour)
    upload_timeout: u64,
    /// Active upload sessions
    sessions: Arc<Mutex<std::collections::HashMap<String, UploadSession>>>,
}

impl LargeFileHandler {
    /// Create new large file handler
    pub fn new() -> Self {
        LargeFileHandler {
            chunk_size: 5 * 1024 * 1024, // 5MB
            max_file_size: 1024 * 1024 * 1024, // 1GB
            upload_timeout: 3600, // 1 hour
            sessions: Arc::new(Mutex::new(std::collections::HashMap::new())),
        }
    }

    /// Set chunk size
    pub fn with_chunk_size(mut self, size: u64) -> Self {
        self.chunk_size = size;
        self
    }

    /// Set maximum file size
    pub fn with_max_file_size(mut self, size: u64) -> Self {
        self.max_file_size = size;
        self
    }

    /// Set upload timeout
    pub fn with_upload_timeout(mut self, seconds: u64) -> Self {
        self.upload_timeout = seconds;
        self
    }

    /// Validate file size
    pub fn validate_file_size(&self, size: u64) -> DocumentResult<()> {
        if size == 0 {
            return Err(DocumentError::empty_file());
        }

        if size > self.max_file_size {
            return Err(DocumentError::file_size_exceeded(self.max_file_size, size));
        }

        Ok(())
    }

    /// Create upload session
    pub async fn create_session(&self, document_id: impl Into<String>, total_size: u64) -> DocumentResult<UploadSession> {
        self.validate_file_size(total_size)?;

        let session = UploadSession::new(document_id, total_size);
        let session_id = session.session_id.clone();

        let mut sessions = self.sessions.lock().await;
        sessions.insert(session_id, session.clone());

        Ok(session)
    }

    /// Get upload session
    pub async fn get_session(&self, session_id: &str) -> DocumentResult<UploadSession> {
        let sessions = self.sessions.lock().await;
        sessions
            .get(session_id)
            .cloned()
            .ok_or_else(|| DocumentError::validation_error(format!("Session not found: {}", session_id)))
    }

    /// Update session with uploaded chunk
    pub async fn add_chunk(
        &self,
        session_id: &str,
        chunk_index: u64,
        checksum: String,
        chunk_size: u64,
    ) -> DocumentResult<()> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| DocumentError::validation_error(format!("Session not found: {}", session_id)))?;

        if session.is_expired() {
            return Err(DocumentError::validation_error("Upload session expired"));
        }

        session.add_chunk(chunk_index, checksum, chunk_size);
        Ok(())
    }

    /// Complete upload session
    pub async fn complete_session(&self, session_id: &str) -> DocumentResult<UploadSession> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get(session_id)
            .ok_or_else(|| DocumentError::validation_error(format!("Session not found: {}", session_id)))?;

        if !session.is_complete() {
            return Err(DocumentError::validation_error(
                format!("Upload incomplete: {} of {} bytes uploaded", session.bytes_uploaded, session.total_size)
            ));
        }

        let completed_session = session.clone();
        sessions.remove(session_id);

        Ok(completed_session)
    }

    /// Cancel upload session
    pub async fn cancel_session(&self, session_id: &str) -> DocumentResult<()> {
        let mut sessions = self.sessions.lock().await;
        sessions
            .remove(session_id)
            .ok_or_else(|| DocumentError::validation_error(format!("Session not found: {}", session_id)))?;
        Ok(())
    }

    /// Clean up expired sessions
    pub async fn cleanup_expired_sessions(&self) {
        let mut sessions = self.sessions.lock().await;
        sessions.retain(|_, session| !session.is_expired());
    }

    /// Get chunk size
    pub fn chunk_size(&self) -> u64 {
        self.chunk_size
    }

    /// Get maximum file size
    pub fn max_file_size(&self) -> u64 {
        self.max_file_size
    }
}

impl Default for LargeFileHandler {
    fn default() -> Self {
        Self::new()
    }
}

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
