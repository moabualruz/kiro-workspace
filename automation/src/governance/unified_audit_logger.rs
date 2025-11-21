//! Unified Audit Logging for Enterprise Features
//!
//! Provides cross-feature audit logging that integrates document collection,
//! boilerplate generation, and governance operations into a unified audit trail.

use crate::governance::{AuditLoggingError, AuditLoggingResult};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Unified audit event types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnifiedAuditEventType {
    /// Document upload event
    DocumentUpload,
    /// Document usage in generation
    DocumentUsage,
    /// Document deletion
    DocumentDeletion,
    /// Boilerplate selection
    BoilerplateSelection,
    /// Project generation
    ProjectGeneration,
    /// Standards application
    StandardsApplication,
    /// Compliance validation
    ComplianceValidation,
    /// Governance rule enforcement
    GovernanceEnforcement,
    /// Audit trail query
    AuditTrailQuery,
}

impl UnifiedAuditEventType {
    /// Get event type description
    pub fn description(&self) -> &'static str {
        match self {
            UnifiedAuditEventType::DocumentUpload => "Document uploaded",
            UnifiedAuditEventType::DocumentUsage => "Document used in generation",
            UnifiedAuditEventType::DocumentDeletion => "Document deleted",
            UnifiedAuditEventType::BoilerplateSelection => "Boilerplate selected",
            UnifiedAuditEventType::ProjectGeneration => "Project generated",
            UnifiedAuditEventType::StandardsApplication => "Standards applied",
            UnifiedAuditEventType::ComplianceValidation => "Compliance validated",
            UnifiedAuditEventType::GovernanceEnforcement => "Governance rule enforced",
            UnifiedAuditEventType::AuditTrailQuery => "Audit trail queried",
        }
    }

    /// Get event category
    pub fn category(&self) -> &'static str {
        match self {
            UnifiedAuditEventType::DocumentUpload
            | UnifiedAuditEventType::DocumentUsage
            | UnifiedAuditEventType::DocumentDeletion => "document_management",
            UnifiedAuditEventType::BoilerplateSelection | UnifiedAuditEventType::ProjectGeneration => {
                "boilerplate_generation"
            }
            UnifiedAuditEventType::StandardsApplication
            | UnifiedAuditEventType::ComplianceValidation
            | UnifiedAuditEventType::GovernanceEnforcement => "governance",
            UnifiedAuditEventType::AuditTrailQuery => "audit",
        }
    }
}

/// Unified audit event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedAuditEvent {
    /// Unique event ID
    pub id: String,

    /// Event timestamp
    pub timestamp: DateTime<Utc>,

    /// Event type
    pub event_type: UnifiedAuditEventType,

    /// Project ID
    pub project_id: String,

    /// User who performed the action
    pub user_id: String,

    /// Resource being acted upon
    pub resource_id: Option<String>,

    /// Resource type
    pub resource_type: Option<String>,

    /// Action result (success/failure)
    pub result: AuditResult,

    /// Event details
    pub details: HashMap<String, String>,

    /// Error message if failed
    pub error: Option<String>,

    /// IP address of requester
    pub ip_address: Option<String>,

    /// User agent
    pub user_agent: Option<String>,

    /// Related event IDs (for correlation)
    pub related_events: Vec<String>,

    /// Severity level
    pub severity: AuditSeverity,
}

/// Audit result
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditResult {
    /// Operation succeeded
    Success,
    /// Operation succeeded with warnings
    SuccessWithWarnings,
    /// Operation failed
    Failed,
    /// Operation denied
    Denied,
}

impl AuditResult {
    /// Get result description
    pub fn description(&self) -> &'static str {
        match self {
            AuditResult::Success => "Success",
            AuditResult::SuccessWithWarnings => "Success with warnings",
            AuditResult::Failed => "Failed",
            AuditResult::Denied => "Denied",
        }
    }
}

/// Audit severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AuditSeverity {
    /// Informational
    Info,
    /// Warning
    Warning,
    /// Error
    Error,
    /// Critical
    Critical,
}

impl AuditSeverity {
    /// Get severity description
    pub fn description(&self) -> &'static str {
        match self {
            AuditSeverity::Info => "Informational",
            AuditSeverity::Warning => "Warning",
            AuditSeverity::Error => "Error",
            AuditSeverity::Critical => "Critical",
        }
    }
}

impl UnifiedAuditEvent {
    /// Create new audit event
    pub fn new(
        event_type: UnifiedAuditEventType,
        project_id: String,
        user_id: String,
    ) -> Self {
        UnifiedAuditEvent {
            id: format!("audit-{}", Uuid::new_v4()),
            timestamp: Utc::now(),
            event_type,
            project_id,
            user_id,
            resource_id: None,
            resource_type: None,
            result: AuditResult::Success,
            details: HashMap::new(),
            error: None,
            ip_address: None,
            user_agent: None,
            related_events: Vec::new(),
            severity: AuditSeverity::Info,
        }
    }

    /// Set resource information
    pub fn with_resource(mut self, resource_id: String, resource_type: String) -> Self {
        self.resource_id = Some(resource_id);
        self.resource_type = Some(resource_type);
        self
    }

    /// Set result
    pub fn with_result(mut self, result: AuditResult) -> Self {
        self.result = result;
        self
    }

    /// Set error
    pub fn with_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self.result = AuditResult::Failed;
        self
    }

    /// Add detail
    pub fn add_detail(mut self, key: String, value: String) -> Self {
        self.details.insert(key, value);
        self
    }

    /// Set severity
    pub fn with_severity(mut self, severity: AuditSeverity) -> Self {
        self.severity = severity;
        self
    }

    /// Add related event
    pub fn add_related_event(mut self, event_id: String) -> Self {
        self.related_events.push(event_id);
        self
    }

    /// Set IP address
    pub fn with_ip_address(mut self, ip: String) -> Self {
        self.ip_address = Some(ip);
        self
    }

    /// Set user agent
    pub fn with_user_agent(mut self, agent: String) -> Self {
        self.user_agent = Some(agent);
        self
    }
}

/// Audit trail query filters
#[derive(Debug, Clone, Default)]
pub struct AuditTrailFilters {
    /// Filter by project ID
    pub project_id: Option<String>,

    /// Filter by user ID
    pub user_id: Option<String>,

    /// Filter by event type
    pub event_type: Option<UnifiedAuditEventType>,

    /// Filter by result
    pub result: Option<AuditResult>,

    /// Filter by severity
    pub min_severity: Option<AuditSeverity>,

    /// Start date
    pub start_date: Option<DateTime<Utc>>,

    /// End date
    pub end_date: Option<DateTime<Utc>>,

    /// Filter by resource type
    pub resource_type: Option<String>,

    /// Maximum results
    pub limit: Option<usize>,
}

/// Unified audit logger trait
#[async_trait]
pub trait UnifiedAuditLogger: Send + Sync {
    /// Log an audit event
    async fn log_event(&self, event: UnifiedAuditEvent) -> AuditLoggingResult<String>;

    /// Query audit trail
    async fn query_trail(
        &self,
        filters: &AuditTrailFilters,
    ) -> AuditLoggingResult<Vec<UnifiedAuditEvent>>;

    /// Get audit trail for project
    async fn get_project_trail(
        &self,
        project_id: &str,
    ) -> AuditLoggingResult<Vec<UnifiedAuditEvent>>;

    /// Get audit trail for user
    async fn get_user_trail(&self, user_id: &str) -> AuditLoggingResult<Vec<UnifiedAuditEvent>>;

    /// Get related events
    async fn get_related_events(
        &self,
        event_id: &str,
    ) -> AuditLoggingResult<Vec<UnifiedAuditEvent>>;

    /// Count events matching filters
    async fn count_events(&self, filters: &AuditTrailFilters) -> AuditLoggingResult<usize>;

    /// Get audit statistics
    async fn get_statistics(
        &self,
        project_id: &str,
    ) -> AuditLoggingResult<AuditStatistics>;

    /// Verify audit trail integrity
    async fn verify_integrity(&self) -> AuditLoggingResult<bool>;

    /// Archive old events
    async fn archive_events(&self, before_date: DateTime<Utc>) -> AuditLoggingResult<usize>;
}

/// Audit statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditStatistics {
    /// Total events
    pub total_events: usize,

    /// Events by type
    pub events_by_type: HashMap<String, usize>,

    /// Events by result
    pub events_by_result: HashMap<String, usize>,

    /// Events by severity
    pub events_by_severity: HashMap<String, usize>,

    /// Failed events count
    pub failed_events: usize,

    /// Critical events count
    pub critical_events: usize,

    /// Date range
    pub date_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
}

impl AuditStatistics {
    /// Create new statistics
    pub fn new() -> Self {
        AuditStatistics {
            total_events: 0,
            events_by_type: HashMap::new(),
            events_by_result: HashMap::new(),
            events_by_severity: HashMap::new(),
            failed_events: 0,
            critical_events: 0,
            date_range: None,
        }
    }

    /// Get success rate
    pub fn success_rate(&self) -> f64 {
        if self.total_events == 0 {
            return 100.0;
        }
        ((self.total_events - self.failed_events) as f64 / self.total_events as f64) * 100.0
    }

    /// Get summary
    pub fn get_summary(&self) -> String {
        format!(
            "Audit Statistics: {} total events, {:.1}% success rate, {} critical events",
            self.total_events,
            self.success_rate(),
            self.critical_events
        )
    }
}

/// In-memory unified audit logger implementation
pub struct InMemoryUnifiedAuditLogger {
    events: parking_lot::RwLock<Vec<UnifiedAuditEvent>>,
}

impl InMemoryUnifiedAuditLogger {
    /// Create new in-memory logger
    pub fn new() -> Self {
        InMemoryUnifiedAuditLogger {
            events: parking_lot::RwLock::new(Vec::new()),
        }
    }

    /// Get all events
    pub fn get_all_events(&self) -> Vec<UnifiedAuditEvent> {
        self.events.read().clone()
    }

    /// Clear all events
    pub fn clear(&self) {
        self.events.write().clear();
    }
}

#[async_trait]
impl UnifiedAuditLogger for InMemoryUnifiedAuditLogger {
    async fn log_event(&self, event: UnifiedAuditEvent) -> AuditLoggingResult<String> {
        let event_id = event.id.clone();
        self.events.write().push(event);
        Ok(event_id)
    }

    async fn query_trail(
        &self,
        filters: &AuditTrailFilters,
    ) -> AuditLoggingResult<Vec<UnifiedAuditEvent>> {
        let events = self.events.read();
        let mut results: Vec<_> = events
            .iter()
            .filter(|e| {
                if let Some(ref project_id) = filters.project_id {
                    if e.project_id != *project_id {
                        return false;
                    }
                }
                if let Some(ref user_id) = filters.user_id {
                    if e.user_id != *user_id {
                        return false;
                    }
                }
                if let Some(event_type) = filters.event_type {
                    if e.event_type != event_type {
                        return false;
                    }
                }
                if let Some(result) = filters.result {
                    if e.result != result {
                        return false;
                    }
                }
                if let Some(min_severity) = filters.min_severity {
                    if e.severity < min_severity {
                        return false;
                    }
                }
                if let Some(ref start_date) = filters.start_date {
                    if e.timestamp < *start_date {
                        return false;
                    }
                }
                if let Some(ref end_date) = filters.end_date {
                    if e.timestamp > *end_date {
                        return false;
                    }
                }
                if let Some(ref resource_type) = filters.resource_type {
                    if let Some(ref rt) = e.resource_type {
                        if rt != resource_type {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        if let Some(limit) = filters.limit {
            results.truncate(limit);
        }

        Ok(results)
    }

    async fn get_project_trail(
        &self,
        project_id: &str,
    ) -> AuditLoggingResult<Vec<UnifiedAuditEvent>> {
        let filters = AuditTrailFilters {
            project_id: Some(project_id.to_string()),
            ..Default::default()
        };
        self.query_trail(&filters).await
    }

    async fn get_user_trail(&self, user_id: &str) -> AuditLoggingResult<Vec<UnifiedAuditEvent>> {
        let filters = AuditTrailFilters {
            user_id: Some(user_id.to_string()),
            ..Default::default()
        };
        self.query_trail(&filters).await
    }

    async fn get_related_events(
        &self,
        event_id: &str,
    ) -> AuditLoggingResult<Vec<UnifiedAuditEvent>> {
        let events = self.events.read();
        let mut results = Vec::new();

        // Find the event
        if let Some(event) = events.iter().find(|e| e.id == event_id) {
            // Add related events
            for related_id in &event.related_events {
                if let Some(related) = events.iter().find(|e| &e.id == related_id) {
                    results.push(related.clone());
                }
            }
        }

        Ok(results)
    }

    async fn count_events(&self, filters: &AuditTrailFilters) -> AuditLoggingResult<usize> {
        let results = self.query_trail(filters).await?;
        Ok(results.len())
    }

    async fn get_statistics(
        &self,
        project_id: &str,
    ) -> AuditLoggingResult<AuditStatistics> {
        let events = self.get_project_trail(project_id).await?;

        let mut stats = AuditStatistics::new();
        stats.total_events = events.len();

        let mut min_date = None;
        let mut max_date = None;

        for event in &events {
            // Count by type
            let type_key = format!("{:?}", event.event_type);
            *stats.events_by_type.entry(type_key).or_insert(0) += 1;

            // Count by result
            let result_key = event.result.description().to_string();
            *stats.events_by_result.entry(result_key).or_insert(0) += 1;

            // Count by severity
            let severity_key = event.severity.description().to_string();
            *stats.events_by_severity.entry(severity_key).or_insert(0) += 1;

            // Count failures
            if event.result == AuditResult::Failed {
                stats.failed_events += 1;
            }

            // Count critical
            if event.severity == AuditSeverity::Critical {
                stats.critical_events += 1;
            }

            // Track date range
            if min_date.is_none() || event.timestamp < min_date.unwrap() {
                min_date = Some(event.timestamp);
            }
            if max_date.is_none() || event.timestamp > max_date.unwrap() {
                max_date = Some(event.timestamp);
            }
        }

        if let (Some(min), Some(max)) = (min_date, max_date) {
            stats.date_range = Some((min, max));
        }

        Ok(stats)
    }

    async fn verify_integrity(&self) -> AuditLoggingResult<bool> {
        // In-memory implementation is always consistent
        Ok(true)
    }

    async fn archive_events(&self, before_date: DateTime<Utc>) -> AuditLoggingResult<usize> {
        let mut events = self.events.write();
        let original_len = events.len();
        events.retain(|e| e.timestamp >= before_date);
        Ok(original_len - events.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unified_audit_event_creation() {
        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        assert_eq!(event.event_type, UnifiedAuditEventType::DocumentUpload);
        assert_eq!(event.project_id, "proj-1");
        assert_eq!(event.user_id, "user-1");
        assert_eq!(event.result, AuditResult::Success);
    }

    #[test]
    fn test_unified_audit_event_builder() {
        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::ProjectGeneration,
            "proj-1".to_string(),
            "user-1".to_string(),
        )
        .with_resource("boilerplate-1".to_string(), "boilerplate".to_string())
        .with_result(AuditResult::SuccessWithWarnings)
        .add_detail("files_generated".to_string(), "42".to_string())
        .with_severity(AuditSeverity::Warning);

        assert_eq!(event.resource_id, Some("boilerplate-1".to_string()));
        assert_eq!(event.resource_type, Some("boilerplate".to_string()));
        assert_eq!(event.result, AuditResult::SuccessWithWarnings);
        assert_eq!(event.severity, AuditSeverity::Warning);
        assert_eq!(event.details.get("files_generated"), Some(&"42".to_string()));
    }

    #[test]
    fn test_audit_event_type_category() {
        assert_eq!(
            UnifiedAuditEventType::DocumentUpload.category(),
            "document_management"
        );
        assert_eq!(
            UnifiedAuditEventType::ProjectGeneration.category(),
            "boilerplate_generation"
        );
        assert_eq!(
            UnifiedAuditEventType::StandardsApplication.category(),
            "governance"
        );
    }

    #[test]
    fn test_audit_result_description() {
        assert_eq!(AuditResult::Success.description(), "Success");
        assert_eq!(AuditResult::Failed.description(), "Failed");
    }

    #[test]
    fn test_audit_severity_ordering() {
        assert!(AuditSeverity::Info < AuditSeverity::Warning);
        assert!(AuditSeverity::Warning < AuditSeverity::Error);
        assert!(AuditSeverity::Error < AuditSeverity::Critical);
    }

    #[test]
    fn test_audit_statistics_success_rate() {
        let mut stats = AuditStatistics::new();
        stats.total_events = 10;
        stats.failed_events = 2;

        assert_eq!(stats.success_rate(), 80.0);
    }

    #[test]
    fn test_audit_statistics_success_rate_all_success() {
        let mut stats = AuditStatistics::new();
        stats.total_events = 10;
        stats.failed_events = 0;

        assert_eq!(stats.success_rate(), 100.0);
    }

    #[test]
    fn test_audit_statistics_success_rate_empty() {
        let stats = AuditStatistics::new();

        assert_eq!(stats.success_rate(), 100.0);
    }

    #[tokio::test]
    async fn test_in_memory_logger_log_event() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        let event_id = logger.log_event(event).await.unwrap();

        assert!(!event_id.is_empty());
        assert_eq!(logger.get_all_events().len(), 1);
    }

    #[tokio::test]
    async fn test_in_memory_logger_query_trail() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event1 = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        let event2 = UnifiedAuditEvent::new(
            UnifiedAuditEventType::ProjectGeneration,
            "proj-1".to_string(),
            "user-2".to_string(),
        );

        logger.log_event(event1).await.unwrap();
        logger.log_event(event2).await.unwrap();

        let filters = AuditTrailFilters {
            project_id: Some("proj-1".to_string()),
            ..Default::default()
        };

        let results = logger.query_trail(&filters).await.unwrap();

        assert_eq!(results.len(), 2);
    }

    #[tokio::test]
    async fn test_in_memory_logger_get_project_trail() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        logger.log_event(event).await.unwrap();

        let trail = logger.get_project_trail("proj-1").await.unwrap();

        assert_eq!(trail.len(), 1);
    }

    #[tokio::test]
    async fn test_in_memory_logger_get_statistics() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let event = UnifiedAuditEvent::new(
            UnifiedAuditEventType::DocumentUpload,
            "proj-1".to_string(),
            "user-1".to_string(),
        );

        logger.log_event(event).await.unwrap();

        let stats = logger.get_statistics("proj-1").await.unwrap();

        assert_eq!(stats.total_events, 1);
        assert_eq!(stats.success_rate(), 100.0);
    }

    #[tokio::test]
    async fn test_in_memory_logger_verify_integrity() {
        let logger = InMemoryUnifiedAuditLogger::new();

        let result = logger.verify_integrity().await.unwrap();

        assert!(result);
    }
}
