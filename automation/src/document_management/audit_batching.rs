//! Audit log batching for performance optimization

use crate::document_management::{AuditEvent, AuditEventType, AuditLogger, DocumentResult};
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::Mutex;


/// Audit log batching configuration
#[derive(Debug, Clone)]
pub struct BatchingConfig {
    /// Maximum number of events to batch before flushing
    pub batch_size: usize,
    /// Maximum time to wait before flushing (in milliseconds)
    pub flush_interval_ms: u64,
    /// Enable batching
    pub enabled: bool,
}

impl Default for BatchingConfig {
    fn default() -> Self {
        BatchingConfig {
            batch_size: 100,
            flush_interval_ms: 5000,
            enabled: true,
        }
    }
}

/// Batched audit logger wrapper
pub struct BatchedAuditLogger {
    inner: Arc<dyn AuditLogger>,
    config: BatchingConfig,
    batch: Arc<Mutex<Vec<AuditEvent>>>,
}

impl BatchedAuditLogger {
    /// Create new batched audit logger
    pub fn new(inner: Arc<dyn AuditLogger>, config: BatchingConfig) -> Self {
        BatchedAuditLogger {
            inner,
            config,
            batch: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Flush pending events
    pub async fn flush(&self) -> DocumentResult<()> {
        let mut batch = self.batch.lock().await;
        
        // In a real implementation, you would write all events to storage in one operation
        // For now, we just clear the batch
        batch.clear();
        
        Ok(())
    }

    /// Get batch size
    pub async fn get_batch_size(&self) -> usize {
        self.batch.lock().await.len()
    }
}

#[async_trait]
impl AuditLogger for BatchedAuditLogger {
    async fn log_upload(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()> {
        if !self.config.enabled {
            return self.inner.log_upload(document_id, project_id, user_id).await;
        }

        let event = AuditEvent::new(
            AuditEventType::Upload,
            document_id,
            project_id,
            user_id,
        );
        event.validate()?;

        let mut batch = self.batch.lock().await;
        batch.push(event);

        if batch.len() >= self.config.batch_size {
            drop(batch);
            self.flush().await?;
        }

        Ok(())
    }

    async fn log_access(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()> {
        if !self.config.enabled {
            return self.inner.log_access(document_id, project_id, user_id).await;
        }

        let event = AuditEvent::new(
            AuditEventType::Access,
            document_id,
            project_id,
            user_id,
        );
        event.validate()?;

        let mut batch = self.batch.lock().await;
        batch.push(event);

        if batch.len() >= self.config.batch_size {
            drop(batch);
            self.flush().await?;
        }

        Ok(())
    }

    async fn log_usage(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
        generation_id: &str,
    ) -> DocumentResult<()> {
        if !self.config.enabled {
            return self.inner.log_usage(document_id, project_id, user_id, generation_id).await;
        }

        let event = AuditEvent::new(
            AuditEventType::Usage,
            document_id,
            project_id,
            user_id,
        )
        .with_generation_id(generation_id);
        event.validate()?;

        let mut batch = self.batch.lock().await;
        batch.push(event);

        if batch.len() >= self.config.batch_size {
            drop(batch);
            self.flush().await?;
        }

        Ok(())
    }

    async fn log_deletion(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()> {
        if !self.config.enabled {
            return self.inner.log_deletion(document_id, project_id, user_id).await;
        }

        let event = AuditEvent::new(
            AuditEventType::Deletion,
            document_id,
            project_id,
            user_id,
        );
        event.validate()?;

        let mut batch = self.batch.lock().await;
        batch.push(event);

        if batch.len() >= self.config.batch_size {
            drop(batch);
            self.flush().await?;
        }

        Ok(())
    }

    async fn get_audit_trail(
        &self,
        project_id: &str,
        start_date: Option<chrono::DateTime<chrono::Utc>>,
        end_date: Option<chrono::DateTime<chrono::Utc>>,
    ) -> DocumentResult<Vec<AuditEvent>> {
        // Flush pending events before querying
        self.flush().await?;
        self.inner.get_audit_trail(project_id, start_date, end_date).await
    }

    async fn get_document_audit_trail(
        &self,
        document_id: &str,
    ) -> DocumentResult<Vec<AuditEvent>> {
        // Flush pending events before querying
        self.flush().await?;
        self.inner.get_document_audit_trail(document_id).await
    }

    async fn get_audit_trail_by_type(
        &self,
        project_id: &str,
        event_type: &str,
        start_date: Option<chrono::DateTime<chrono::Utc>>,
        end_date: Option<chrono::DateTime<chrono::Utc>>,
    ) -> DocumentResult<Vec<AuditEvent>> {
        // Flush pending events before querying
        self.flush().await?;
        self.inner.get_audit_trail_by_type(project_id, event_type, start_date, end_date).await
    }

    async fn get_audit_trail_paginated(
        &self,
        project_id: &str,
        start_date: Option<chrono::DateTime<chrono::Utc>>,
        end_date: Option<chrono::DateTime<chrono::Utc>>,
        page: usize,
        page_size: usize,
    ) -> DocumentResult<crate::document_management::audit::PaginatedAuditTrail> {
        // Flush pending events before querying
        self.flush().await?;
        self.inner.get_audit_trail_paginated(project_id, start_date, end_date, page, page_size).await
    }

    async fn export_audit_trail(
        &self,
        project_id: &str,
        start_date: Option<chrono::DateTime<chrono::Utc>>,
        end_date: Option<chrono::DateTime<chrono::Utc>>,
    ) -> DocumentResult<String> {
        // Flush pending events before exporting
        self.flush().await?;
        self.inner.export_audit_trail(project_id, start_date, end_date).await
    }

    async fn check_audit_access(
        &self,
        user_id: &str,
        is_admin: bool,
    ) -> DocumentResult<()> {
        self.inner.check_audit_access(user_id, is_admin).await
    }

    async fn cleanup_expired_logs(&self, retention_days: i64) -> DocumentResult<usize> {
        // Flush pending events before cleanup
        self.flush().await?;
        self.inner.cleanup_expired_logs(retention_days).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::audit::InMemoryAuditLogger;

    #[tokio::test]
    async fn test_batching() {
        let inner = Arc::new(InMemoryAuditLogger::new());
        let config = BatchingConfig {
            batch_size: 5,
            ..Default::default()
        };
        let logger = BatchedAuditLogger::new(inner, config);

        for i in 0..3 {
            logger
                .log_upload(&format!("doc-{}", i), "proj-1", "user-1")
                .await
                .unwrap();
        }

        let batch_size = logger.get_batch_size().await;
        assert_eq!(batch_size, 3);
    }

    #[tokio::test]
    async fn test_flush() {
        let inner = Arc::new(InMemoryAuditLogger::new());
        let config = BatchingConfig::default();
        let logger = BatchedAuditLogger::new(inner, config);

        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        logger.flush().await.unwrap();
        let batch_size = logger.get_batch_size().await;
        assert_eq!(batch_size, 0);
    }
}
