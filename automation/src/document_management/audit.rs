//! Audit Logging for Document Operations

use crate::document_management::{AuditEvent, AuditEventType, DocumentResult, DocumentError};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Audit logger trait
#[async_trait]
pub trait AuditLogger: Send + Sync {
    /// Log document upload
    async fn log_upload(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()>;

    /// Log document access
    async fn log_access(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()>;

    /// Log document usage in generation
    async fn log_usage(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
        generation_id: &str,
    ) -> DocumentResult<()>;

    /// Log document deletion
    async fn log_deletion(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()>;

    /// Get audit trail for a project
    async fn get_audit_trail(
        &self,
        project_id: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
    ) -> DocumentResult<Vec<AuditEvent>>;

    /// Get audit trail for a document
    async fn get_document_audit_trail(
        &self,
        document_id: &str,
    ) -> DocumentResult<Vec<AuditEvent>>;

    /// Get audit trail filtered by event type
    async fn get_audit_trail_by_type(
        &self,
        project_id: &str,
        event_type: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
    ) -> DocumentResult<Vec<AuditEvent>>;

    /// Get paginated audit trail
    async fn get_audit_trail_paginated(
        &self,
        project_id: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
        page: usize,
        page_size: usize,
    ) -> DocumentResult<PaginatedAuditTrail>;

    /// Export audit trail to CSV format
    async fn export_audit_trail(
        &self,
        project_id: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
    ) -> DocumentResult<String>;

    /// Check if user can access audit logs
    async fn check_audit_access(
        &self,
        user_id: &str,
        is_admin: bool,
    ) -> DocumentResult<()>;

    /// Cleanup expired audit logs (retention policy)
    async fn cleanup_expired_logs(&self, retention_days: i64) -> DocumentResult<usize>;
}

/// Paginated audit trail result
#[derive(Debug, Clone)]
pub struct PaginatedAuditTrail {
    /// Events in this page
    pub events: Vec<AuditEvent>,
    /// Current page number
    pub page: usize,
    /// Page size
    pub page_size: usize,
    /// Total number of events
    pub total: usize,
    /// Total number of pages
    pub total_pages: usize,
}

/// In-memory audit logger with retention policy
pub struct InMemoryAuditLogger {
    events: Arc<Mutex<Vec<AuditEvent>>>,
    /// Retention period in days (default: 90)
    retention_days: i64,
}

impl InMemoryAuditLogger {
    /// Create new in-memory audit logger
    pub fn new() -> Self {
        InMemoryAuditLogger {
            events: Arc::new(Mutex::new(Vec::new())),
            retention_days: 90,
        }
    }

    /// Create with custom retention period
    pub fn with_retention(retention_days: i64) -> Self {
        InMemoryAuditLogger {
            events: Arc::new(Mutex::new(Vec::new())),
            retention_days,
        }
    }

    /// Get all events (for testing)
    pub async fn get_all_events(&self) -> Vec<AuditEvent> {
        self.events.lock().await.clone()
    }

    /// Clear all events (for testing)
    pub async fn clear(&self) {
        self.events.lock().await.clear();
    }

    /// Get retention period in days
    pub fn retention_days(&self) -> i64 {
        self.retention_days
    }
}

impl Default for InMemoryAuditLogger {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AuditLogger for InMemoryAuditLogger {
    async fn log_upload(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()> {
        let event = AuditEvent::new(
            AuditEventType::Upload,
            document_id,
            project_id,
            user_id,
        );
        event.validate()?;
        self.events.lock().await.push(event);
        Ok(())
    }

    async fn log_access(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()> {
        let event = AuditEvent::new(
            AuditEventType::Access,
            document_id,
            project_id,
            user_id,
        );
        event.validate()?;
        self.events.lock().await.push(event);
        Ok(())
    }

    async fn log_usage(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
        generation_id: &str,
    ) -> DocumentResult<()> {
        let event = AuditEvent::new(
            AuditEventType::Usage,
            document_id,
            project_id,
            user_id,
        )
        .with_generation_id(generation_id);
        event.validate()?;
        self.events.lock().await.push(event);
        Ok(())
    }

    async fn log_deletion(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> DocumentResult<()> {
        let event = AuditEvent::new(
            AuditEventType::Deletion,
            document_id,
            project_id,
            user_id,
        );
        event.validate()?;
        self.events.lock().await.push(event);
        Ok(())
    }

    async fn get_audit_trail(
        &self,
        project_id: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
    ) -> DocumentResult<Vec<AuditEvent>> {
        let events = self.events.lock().await;
        let mut filtered: Vec<AuditEvent> = events
            .iter()
            .filter(|e| e.project_id == project_id)
            .cloned()
            .collect();

        if let Some(start) = start_date {
            let start_str = start.to_rfc3339();
            filtered.retain(|e| e.timestamp >= start_str);
        }

        if let Some(end) = end_date {
            let end_str = end.to_rfc3339();
            filtered.retain(|e| e.timestamp <= end_str);
        }

        Ok(filtered)
    }

    async fn get_document_audit_trail(
        &self,
        document_id: &str,
    ) -> DocumentResult<Vec<AuditEvent>> {
        let events = self.events.lock().await;
        let filtered: Vec<AuditEvent> = events
            .iter()
            .filter(|e| e.document_id == document_id)
            .cloned()
            .collect();
        Ok(filtered)
    }

    async fn get_audit_trail_by_type(
        &self,
        project_id: &str,
        event_type: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
    ) -> DocumentResult<Vec<AuditEvent>> {
        let events = self.events.lock().await;
        let mut filtered: Vec<AuditEvent> = events
            .iter()
            .filter(|e| e.project_id == project_id && e.event_type == event_type)
            .cloned()
            .collect();

        if let Some(start) = start_date {
            let start_str = start.to_rfc3339();
            filtered.retain(|e| e.timestamp >= start_str);
        }

        if let Some(end) = end_date {
            let end_str = end.to_rfc3339();
            filtered.retain(|e| e.timestamp <= end_str);
        }

        Ok(filtered)
    }

    async fn get_audit_trail_paginated(
        &self,
        project_id: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
        page: usize,
        page_size: usize,
    ) -> DocumentResult<PaginatedAuditTrail> {
        if page == 0 || page_size == 0 {
            return Err(DocumentError::validation_error(
                "Page and page_size must be greater than 0",
            ));
        }

        let events = self.events.lock().await;
        let mut filtered: Vec<AuditEvent> = events
            .iter()
            .filter(|e| e.project_id == project_id)
            .cloned()
            .collect();

        if let Some(start) = start_date {
            let start_str = start.to_rfc3339();
            filtered.retain(|e| e.timestamp >= start_str);
        }

        if let Some(end) = end_date {
            let end_str = end.to_rfc3339();
            filtered.retain(|e| e.timestamp <= end_str);
        }

        let total = filtered.len();
        let total_pages = (total + page_size - 1) / page_size;

        if page > total_pages && total > 0 {
            return Err(DocumentError::validation_error(
                format!("Page {} exceeds total pages {}", page, total_pages),
            ));
        }

        let start_idx = (page - 1) * page_size;
        let end_idx = std::cmp::min(start_idx + page_size, total);

        let page_events = filtered[start_idx..end_idx].to_vec();

        Ok(PaginatedAuditTrail {
            events: page_events,
            page,
            page_size,
            total,
            total_pages,
        })
    }

    async fn export_audit_trail(
        &self,
        project_id: &str,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
    ) -> DocumentResult<String> {
        let trail = self.get_audit_trail(project_id, start_date, end_date).await?;

        let mut csv = String::from("id,timestamp,event_type,document_id,project_id,user_id,generation_id\n");

        for event in trail {
            let gen_id = event.generation_id.unwrap_or_default();
            csv.push_str(&format!(
                "{},{},{},{},{},{},{}\n",
                event.id, event.timestamp, event.event_type, event.document_id, event.project_id, event.user_id, gen_id
            ));
        }

        Ok(csv)
    }

    async fn check_audit_access(
        &self,
        _user_id: &str,
        is_admin: bool,
    ) -> DocumentResult<()> {
        if !is_admin {
            return Err(DocumentError::unauthorized(
                "Only administrators can access audit logs",
            ));
        }
        Ok(())
    }

    async fn cleanup_expired_logs(&self, retention_days: i64) -> DocumentResult<usize> {
        let cutoff = Utc::now() - Duration::days(retention_days);
        let cutoff_str = cutoff.to_rfc3339();

        let mut events = self.events.lock().await;
        let original_len = events.len();

        events.retain(|e| e.timestamp > cutoff_str);

        Ok(original_len - events.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_log_upload() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let events = logger.get_all_events().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "upload");
    }

    #[tokio::test]
    async fn test_get_audit_trail() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_upload("doc-2", "proj-2", "user-1")
            .await
            .unwrap();

        let trail = logger.get_audit_trail("proj-1", None, None).await.unwrap();
        assert_eq!(trail.len(), 2);
        assert!(trail.iter().all(|e| e.project_id == "proj-1"));
    }

    #[tokio::test]
    async fn test_get_document_audit_trail() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_upload("doc-2", "proj-1", "user-1")
            .await
            .unwrap();

        let trail = logger.get_document_audit_trail("doc-1").await.unwrap();
        assert_eq!(trail.len(), 2);
        assert!(trail.iter().all(|e| e.document_id == "doc-1"));
    }

    #[tokio::test]
    async fn test_log_usage() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_usage("doc-1", "proj-1", "user-1", "gen-1")
            .await
            .unwrap();

        let events = logger.get_all_events().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "usage");
        assert_eq!(events[0].generation_id, Some("gen-1".to_string()));
    }

    #[tokio::test]
    async fn test_get_audit_trail_by_type() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_upload("doc-2", "proj-1", "user-1")
            .await
            .unwrap();

        let uploads = logger
            .get_audit_trail_by_type("proj-1", "upload", None, None)
            .await
            .unwrap();
        assert_eq!(uploads.len(), 2);
        assert!(uploads.iter().all(|e| e.event_type == "upload"));

        let accesses = logger
            .get_audit_trail_by_type("proj-1", "access", None, None)
            .await
            .unwrap();
        assert_eq!(accesses.len(), 1);
    }

    #[tokio::test]
    async fn test_get_audit_trail_paginated() {
        let logger = InMemoryAuditLogger::new();
        for i in 0..25 {
            logger
                .log_upload(&format!("doc-{}", i), "proj-1", "user-1")
                .await
                .unwrap();
        }

        let page1 = logger
            .get_audit_trail_paginated("proj-1", None, None, 1, 10)
            .await
            .unwrap();
        assert_eq!(page1.events.len(), 10);
        assert_eq!(page1.page, 1);
        assert_eq!(page1.total, 25);
        assert_eq!(page1.total_pages, 3);

        let page2 = logger
            .get_audit_trail_paginated("proj-1", None, None, 2, 10)
            .await
            .unwrap();
        assert_eq!(page2.events.len(), 10);
        assert_eq!(page2.page, 2);

        let page3 = logger
            .get_audit_trail_paginated("proj-1", None, None, 3, 10)
            .await
            .unwrap();
        assert_eq!(page3.events.len(), 5);
        assert_eq!(page3.page, 3);
    }

    #[tokio::test]
    async fn test_export_audit_trail() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let csv = logger
            .export_audit_trail("proj-1", None, None)
            .await
            .unwrap();
        assert!(csv.contains("id,timestamp,event_type"));
        assert!(csv.contains("upload"));
        assert!(csv.contains("access"));
    }

    #[tokio::test]
    async fn test_check_audit_access() {
        let logger = InMemoryAuditLogger::new();

        // Non-admin should be denied
        let result = logger.check_audit_access("user-1", false).await;
        assert!(result.is_err());

        // Admin should be allowed
        let result = logger.check_audit_access("user-1", true).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_cleanup_expired_logs() {
        let logger = InMemoryAuditLogger::with_retention(90);
        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();
        logger
            .log_access("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let all_events = logger.get_all_events().await;
        assert_eq!(all_events.len(), 2);

        // Cleanup with 0 days retention should remove all
        let removed = logger.cleanup_expired_logs(0).await.unwrap();
        assert_eq!(removed, 2);

        let remaining = logger.get_all_events().await;
        assert_eq!(remaining.len(), 0);
    }

    #[tokio::test]
    async fn test_log_deletion() {
        let logger = InMemoryAuditLogger::new();
        logger
            .log_deletion("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        let events = logger.get_all_events().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "deletion");
    }

    #[tokio::test]
    async fn test_audit_trail_with_date_range() {
        let logger = InMemoryAuditLogger::new();
        let now = Utc::now();
        let yesterday = now - Duration::days(1);
        let tomorrow = now + Duration::days(1);

        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        // Query with date range that includes now
        let trail = logger
            .get_audit_trail("proj-1", Some(yesterday), Some(tomorrow))
            .await
            .unwrap();
        assert_eq!(trail.len(), 1);

        // Query with date range that excludes now
        let trail = logger
            .get_audit_trail("proj-1", Some(tomorrow), None)
            .await
            .unwrap();
        assert_eq!(trail.len(), 0);
    }
}
