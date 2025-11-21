//! Audit Logger Interface

use crate::governance::enterprise_models::{AuditEvent, AuditEventType};
use async_trait::async_trait;
use chrono::Utc;

/// Result type for audit operations
pub type AuditResult<T> = Result<T, AuditError>;

/// Audit logger error
#[derive(Debug, Clone)]
pub enum AuditError {
    /// Storage error
    StorageError(String),
    /// Query error
    QueryError(String),
    /// Serialization error
    SerializationError(String),
}

impl std::fmt::Display for AuditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            AuditError::QueryError(msg) => write!(f, "Query error: {}", msg),
            AuditError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
        }
    }
}

impl std::error::Error for AuditError {}

/// Audit logger trait
#[async_trait]
pub trait AuditLoggerTrait: Send + Sync {
    /// Log document upload event
    async fn log_document_upload(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> AuditResult<()>;

    /// Log document usage event
    async fn log_document_usage(
        &self,
        document_id: &str,
        project_id: &str,
        generation_id: &str,
        user_id: &str,
    ) -> AuditResult<()>;

    /// Log project generation event
    async fn log_project_generation(
        &self,
        project_id: &str,
        boilerplate_id: &str,
        user_id: &str,
    ) -> AuditResult<()>;

    /// Log standards violation event
    async fn log_standards_violation(
        &self,
        project_id: &str,
        violation_description: &str,
        user_id: &str,
    ) -> AuditResult<()>;

    /// Get audit trail for project
    async fn get_audit_trail(
        &self,
        project_id: &str,
        start_date: &str,
        end_date: &str,
    ) -> AuditResult<Vec<AuditEvent>>;
}

/// Default audit logger implementation
pub struct DefaultAuditLogger {
    events: std::sync::Arc<tokio::sync::Mutex<Vec<AuditEvent>>>,
}

impl DefaultAuditLogger {
    /// Create new audit logger
    pub fn new() -> Self {
        Self {
            events: std::sync::Arc::new(tokio::sync::Mutex::new(Vec::new())),
        }
    }
}

impl Default for DefaultAuditLogger {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AuditLoggerTrait for DefaultAuditLogger {
    async fn log_document_upload(
        &self,
        document_id: &str,
        project_id: &str,
        user_id: &str,
    ) -> AuditResult<()> {
        let mut details = std::collections::HashMap::new();
        details.insert("document_id".to_string(), document_id.to_string());

        let event = AuditEvent {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            event_type: AuditEventType::DocumentUpload,
            project_id: project_id.to_string(),
            user_id: user_id.to_string(),
            details,
            ip_address: None,
        };

        let mut events = self.events.lock().await;
        events.push(event);
        Ok(())
    }

    async fn log_document_usage(
        &self,
        document_id: &str,
        project_id: &str,
        generation_id: &str,
        user_id: &str,
    ) -> AuditResult<()> {
        let mut details = std::collections::HashMap::new();
        details.insert("document_id".to_string(), document_id.to_string());
        details.insert("generation_id".to_string(), generation_id.to_string());

        let event = AuditEvent {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            event_type: AuditEventType::DocumentUsage,
            project_id: project_id.to_string(),
            user_id: user_id.to_string(),
            details,
            ip_address: None,
        };

        let mut events = self.events.lock().await;
        events.push(event);
        Ok(())
    }

    async fn log_project_generation(
        &self,
        project_id: &str,
        boilerplate_id: &str,
        user_id: &str,
    ) -> AuditResult<()> {
        let mut details = std::collections::HashMap::new();
        details.insert("boilerplate_id".to_string(), boilerplate_id.to_string());

        let event = AuditEvent {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            event_type: AuditEventType::ProjectGeneration,
            project_id: project_id.to_string(),
            user_id: user_id.to_string(),
            details,
            ip_address: None,
        };

        let mut events = self.events.lock().await;
        events.push(event);
        Ok(())
    }

    async fn log_standards_violation(
        &self,
        project_id: &str,
        violation_description: &str,
        user_id: &str,
    ) -> AuditResult<()> {
        let mut details = std::collections::HashMap::new();
        details.insert("violation".to_string(), violation_description.to_string());

        let event = AuditEvent {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            event_type: AuditEventType::StandardsViolation,
            project_id: project_id.to_string(),
            user_id: user_id.to_string(),
            details,
            ip_address: None,
        };

        let mut events = self.events.lock().await;
        events.push(event);
        Ok(())
    }

    async fn get_audit_trail(
        &self,
        project_id: &str,
        _start_date: &str,
        _end_date: &str,
    ) -> AuditResult<Vec<AuditEvent>> {
        let events = self.events.lock().await;
        Ok(events
            .iter()
            .filter(|e| e.project_id == project_id)
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_log_document_upload() {
        let logger = DefaultAuditLogger::new();
        assert!(logger
            .log_document_upload("doc-1", "project-1", "user-1")
            .await
            .is_ok());

        let trail = logger
            .get_audit_trail("project-1", "2024-01-01", "2024-12-31")
            .await
            .unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].event_type, AuditEventType::DocumentUpload);
    }

    #[tokio::test]
    async fn test_log_project_generation() {
        let logger = DefaultAuditLogger::new();
        assert!(logger
            .log_project_generation("project-1", "boilerplate-1", "user-1")
            .await
            .is_ok());

        let trail = logger
            .get_audit_trail("project-1", "2024-01-01", "2024-12-31")
            .await
            .unwrap();
        assert_eq!(trail.len(), 1);
        assert_eq!(trail[0].event_type, AuditEventType::ProjectGeneration);
    }

    #[tokio::test]
    async fn test_get_audit_trail() {
        let logger = DefaultAuditLogger::new();
        logger
            .log_document_upload("doc-1", "project-1", "user-1")
            .await
            .unwrap();
        logger
            .log_project_generation("project-1", "boilerplate-1", "user-1")
            .await
            .unwrap();

        let trail = logger
            .get_audit_trail("project-1", "2024-01-01", "2024-12-31")
            .await
            .unwrap();
        assert_eq!(trail.len(), 2);
    }
}
