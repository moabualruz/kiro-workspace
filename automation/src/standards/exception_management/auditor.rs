use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::standards::enforcement_types::CodeLocation;
use super::errors::{ExceptionManagementError, ExceptionManagementResult};

/// Type of audit event
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ExceptionAuditEventType {
    /// Exception request was created
    RequestCreated,
    /// Exception request was approved
    RequestApproved,
    /// Exception request was rejected
    RequestRejected,
    /// Exception request modification was requested
    RequestModificationRequested,
    /// Exception was applied during validation
    ExceptionApplied,
    /// Exception expired
    ExceptionExpired,
    /// Exception was revoked
    ExceptionRevoked,
}

impl std::fmt::Display for ExceptionAuditEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExceptionAuditEventType::RequestCreated => write!(f, "RequestCreated"),
            ExceptionAuditEventType::RequestApproved => write!(f, "RequestApproved"),
            ExceptionAuditEventType::RequestRejected => write!(f, "RequestRejected"),
            ExceptionAuditEventType::RequestModificationRequested => {
                write!(f, "RequestModificationRequested")
            }
            ExceptionAuditEventType::ExceptionApplied => write!(f, "ExceptionApplied"),
            ExceptionAuditEventType::ExceptionExpired => write!(f, "ExceptionExpired"),
            ExceptionAuditEventType::ExceptionRevoked => write!(f, "ExceptionRevoked"),
        }
    }
}

/// An audit log entry for exception events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: ExceptionAuditEventType,
    pub exception_id: Option<String>,
    pub request_id: Option<String>,
    pub actor_id: String,
    pub actor_role: String,
    pub workspace_id: String,
    pub details: serde_json::Value,
    pub correlation_id: String,
}

impl AuditLogEntry {
    /// Create a new audit log entry
    pub fn new(
        event_type: ExceptionAuditEventType,
        actor_id: String,
        actor_role: String,
        workspace_id: String,
        correlation_id: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            event_type,
            exception_id: None,
            request_id: None,
            actor_id,
            actor_role,
            workspace_id,
            details: serde_json::json!({}),
            correlation_id,
        }
    }

    /// Set the exception ID
    pub fn with_exception_id(mut self, exception_id: String) -> Self {
        self.exception_id = Some(exception_id);
        self
    }

    /// Set the request ID
    pub fn with_request_id(mut self, request_id: String) -> Self {
        self.request_id = Some(request_id);
        self
    }

    /// Set the details
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = details;
        self
    }
}

/// Query for audit logs
#[derive(Debug, Clone)]
pub struct AuditLogQuery {
    pub event_type: Option<ExceptionAuditEventType>,
    pub actor_id: Option<String>,
    pub workspace_id: Option<String>,
    pub date_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    pub exception_id: Option<String>,
    pub request_id: Option<String>,
}

impl AuditLogQuery {
    /// Create a new audit log query
    pub fn new() -> Self {
        Self {
            event_type: None,
            actor_id: None,
            workspace_id: None,
            date_range: None,
            exception_id: None,
            request_id: None,
        }
    }

    /// Filter by event type
    pub fn with_event_type(mut self, event_type: ExceptionAuditEventType) -> Self {
        self.event_type = Some(event_type);
        self
    }

    /// Filter by actor ID
    pub fn with_actor_id(mut self, actor_id: String) -> Self {
        self.actor_id = Some(actor_id);
        self
    }

    /// Filter by workspace ID
    pub fn with_workspace_id(mut self, workspace_id: String) -> Self {
        self.workspace_id = Some(workspace_id);
        self
    }

    /// Filter by date range
    pub fn with_date_range(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.date_range = Some((start, end));
        self
    }

    /// Filter by exception ID
    pub fn with_exception_id(mut self, exception_id: String) -> Self {
        self.exception_id = Some(exception_id);
        self
    }

    /// Filter by request ID
    pub fn with_request_id(mut self, request_id: String) -> Self {
        self.request_id = Some(request_id);
        self
    }

    /// Check if an audit log entry matches this query
    pub fn matches(&self, entry: &AuditLogEntry) -> bool {
        if let Some(ref event_type) = self.event_type {
            if entry.event_type != *event_type {
                return false;
            }
        }

        if let Some(ref actor_id) = self.actor_id {
            if entry.actor_id != *actor_id {
                return false;
            }
        }

        if let Some(ref workspace_id) = self.workspace_id {
            if entry.workspace_id != *workspace_id {
                return false;
            }
        }

        if let Some((start, end)) = self.date_range {
            if entry.timestamp < start || entry.timestamp > end {
                return false;
            }
        }

        if let Some(ref exception_id) = self.exception_id {
            if entry.exception_id.as_ref() != Some(exception_id) {
                return false;
            }
        }

        if let Some(ref request_id) = self.request_id {
            if entry.request_id.as_ref() != Some(request_id) {
                return false;
            }
        }

        true
    }
}

/// Trait for auditing exception events
#[async_trait::async_trait]
pub trait ExceptionAuditor: Send + Sync {
    /// Log that an exception request was created
    async fn log_request_created(
        &self,
        request_id: &str,
        developer_id: &str,
        workspace_id: &str,
        standard_id: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()>;

    /// Log that an exception request was approved
    async fn log_request_approved(
        &self,
        request_id: &str,
        exception_id: &str,
        approver_id: &str,
        workspace_id: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()>;

    /// Log that an exception request was rejected
    async fn log_request_rejected(
        &self,
        request_id: &str,
        approver_id: &str,
        workspace_id: &str,
        reason: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()>;

    /// Log that an exception was applied during validation
    async fn log_exception_applied(
        &self,
        exception_id: &str,
        developer_id: &str,
        workspace_id: &str,
        standard_id: &str,
        violation_location: &CodeLocation,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()>;

    /// Log that an exception expired
    async fn log_exception_expired(
        &self,
        exception_id: &str,
        workspace_id: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()>;

    /// Query audit logs
    async fn query_audit_log(&self, query: AuditLogQuery) -> ExceptionManagementResult<Vec<AuditLogEntry>>;
}

/// In-memory implementation of ExceptionAuditor for testing
pub struct InMemoryExceptionAuditor {
    logs: Arc<RwLock<Vec<AuditLogEntry>>>,
}

impl InMemoryExceptionAuditor {
    /// Create a new in-memory auditor
    pub fn new() -> Self {
        Self {
            logs: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Get all audit logs (for testing)
    pub async fn get_all_logs(&self) -> Vec<AuditLogEntry> {
        self.logs.read().await.clone()
    }

    /// Clear all audit logs (for testing)
    pub async fn clear_logs(&self) {
        self.logs.write().await.clear();
    }
}

impl Default for InMemoryExceptionAuditor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl ExceptionAuditor for InMemoryExceptionAuditor {
    async fn log_request_created(
        &self,
        request_id: &str,
        developer_id: &str,
        workspace_id: &str,
        standard_id: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()> {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            developer_id.to_string(),
            "developer".to_string(),
            workspace_id.to_string(),
            correlation_id.to_string(),
        )
        .with_request_id(request_id.to_string())
        .with_details(serde_json::json!({
            "standard_id": standard_id,
        }));

        self.logs.write().await.push(entry);
        Ok(())
    }

    async fn log_request_approved(
        &self,
        request_id: &str,
        exception_id: &str,
        approver_id: &str,
        workspace_id: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()> {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestApproved,
            approver_id.to_string(),
            "administrator".to_string(),
            workspace_id.to_string(),
            correlation_id.to_string(),
        )
        .with_request_id(request_id.to_string())
        .with_exception_id(exception_id.to_string());

        self.logs.write().await.push(entry);
        Ok(())
    }

    async fn log_request_rejected(
        &self,
        request_id: &str,
        approver_id: &str,
        workspace_id: &str,
        reason: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()> {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestRejected,
            approver_id.to_string(),
            "administrator".to_string(),
            workspace_id.to_string(),
            correlation_id.to_string(),
        )
        .with_request_id(request_id.to_string())
        .with_details(serde_json::json!({
            "reason": reason,
        }));

        self.logs.write().await.push(entry);
        Ok(())
    }

    async fn log_exception_applied(
        &self,
        exception_id: &str,
        developer_id: &str,
        workspace_id: &str,
        standard_id: &str,
        violation_location: &CodeLocation,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()> {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::ExceptionApplied,
            developer_id.to_string(),
            "system".to_string(),
            workspace_id.to_string(),
            correlation_id.to_string(),
        )
        .with_exception_id(exception_id.to_string())
        .with_details(serde_json::json!({
            "standard_id": standard_id,
            "violation_file": violation_location.file,
            "violation_line": violation_location.line,
            "violation_column": violation_location.column,
        }));

        self.logs.write().await.push(entry);
        Ok(())
    }

    async fn log_exception_expired(
        &self,
        exception_id: &str,
        workspace_id: &str,
        correlation_id: &str,
    ) -> ExceptionManagementResult<()> {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::ExceptionExpired,
            "system".to_string(),
            "system".to_string(),
            workspace_id.to_string(),
            correlation_id.to_string(),
        )
        .with_exception_id(exception_id.to_string());

        self.logs.write().await.push(entry);
        Ok(())
    }

    async fn query_audit_log(&self, query: AuditLogQuery) -> ExceptionManagementResult<Vec<AuditLogEntry>> {
        let logs = self.logs.read().await;
        let results: Vec<AuditLogEntry> = logs
            .iter()
            .filter(|entry| query.matches(entry))
            .cloned()
            .collect();
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_log_entry_creation() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        assert_eq!(entry.event_type, ExceptionAuditEventType::RequestCreated);
        assert_eq!(entry.actor_id, "dev-1");
        assert_eq!(entry.actor_role, "developer");
        assert_eq!(entry.workspace_id, "ws-1");
        assert_eq!(entry.correlation_id, "corr-1");
    }

    #[test]
    fn test_audit_log_entry_with_exception_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestApproved,
            "admin-1".to_string(),
            "administrator".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        )
        .with_exception_id("exc-1".to_string());

        assert_eq!(entry.exception_id, Some("exc-1".to_string()));
    }

    #[test]
    fn test_audit_log_entry_with_request_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        )
        .with_request_id("req-1".to_string());

        assert_eq!(entry.request_id, Some("req-1".to_string()));
    }

    #[test]
    fn test_audit_log_query_matches_event_type() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let query = AuditLogQuery::new()
            .with_event_type(ExceptionAuditEventType::RequestCreated);
        assert!(query.matches(&entry));

        let query = AuditLogQuery::new()
            .with_event_type(ExceptionAuditEventType::RequestApproved);
        assert!(!query.matches(&entry));
    }

    #[test]
    fn test_audit_log_query_matches_actor_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let query = AuditLogQuery::new().with_actor_id("dev-1".to_string());
        assert!(query.matches(&entry));

        let query = AuditLogQuery::new().with_actor_id("dev-2".to_string());
        assert!(!query.matches(&entry));
    }

    #[test]
    fn test_audit_log_query_matches_workspace_id() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let query = AuditLogQuery::new().with_workspace_id("ws-1".to_string());
        assert!(query.matches(&entry));

        let query = AuditLogQuery::new().with_workspace_id("ws-2".to_string());
        assert!(!query.matches(&entry));
    }

    #[test]
    fn test_audit_log_query_matches_date_range() {
        let entry = AuditLogEntry::new(
            ExceptionAuditEventType::RequestCreated,
            "dev-1".to_string(),
            "developer".to_string(),
            "ws-1".to_string(),
            "corr-1".to_string(),
        );

        let start = entry.timestamp - chrono::Duration::hours(1);
        let end = entry.timestamp + chrono::Duration::hours(1);
        let query = AuditLogQuery::new().with_date_range(start, end);
        assert!(query.matches(&entry));

        let start = entry.timestamp + chrono::Duration::hours(1);
        let end = entry.timestamp + chrono::Duration::hours(2);
        let query = AuditLogQuery::new().with_date_range(start, end);
        assert!(!query.matches(&entry));
    }

    #[tokio::test]
    async fn test_in_memory_auditor_log_request_created() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
            .await
            .unwrap();

        let logs = auditor.get_all_logs().await;
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].event_type, ExceptionAuditEventType::RequestCreated);
        assert_eq!(logs[0].request_id, Some("req-1".to_string()));
    }

    #[tokio::test]
    async fn test_in_memory_auditor_log_request_approved() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
            .await
            .unwrap();

        let logs = auditor.get_all_logs().await;
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].event_type, ExceptionAuditEventType::RequestApproved);
        assert_eq!(logs[0].exception_id, Some("exc-1".to_string()));
    }

    #[tokio::test]
    async fn test_in_memory_auditor_query_by_event_type() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
            .await
            .unwrap();
        auditor
            .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
            .await
            .unwrap();

        let query = AuditLogQuery::new()
            .with_event_type(ExceptionAuditEventType::RequestCreated);
        let results = auditor.query_audit_log(query).await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].event_type, ExceptionAuditEventType::RequestCreated);
    }

    #[tokio::test]
    async fn test_in_memory_auditor_query_by_actor_id() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
            .await
            .unwrap();
        auditor
            .log_request_approved("req-1", "exc-1", "admin-1", "ws-1", "corr-1")
            .await
            .unwrap();

        let query = AuditLogQuery::new().with_actor_id("dev-1".to_string());
        let results = auditor.query_audit_log(query).await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].actor_id, "dev-1");
    }

    #[tokio::test]
    async fn test_in_memory_auditor_clear_logs() {
        let auditor = InMemoryExceptionAuditor::new();
        auditor
            .log_request_created("req-1", "dev-1", "ws-1", "std-1", "corr-1")
            .await
            .unwrap();

        let logs = auditor.get_all_logs().await;
        assert_eq!(logs.len(), 1);

        auditor.clear_logs().await;
        let logs = auditor.get_all_logs().await;
        assert_eq!(logs.len(), 0);
    }
}
