//! Audit Logging for Document Operations

use crate::infrastructure::document_management::{AuditEvent, AuditEventType, DocumentResult, DocumentError};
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
    }    pub async fn clear(&self) {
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

