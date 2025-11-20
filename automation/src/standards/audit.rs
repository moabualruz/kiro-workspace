//! Audit Logger for Standards System
//!
//! Provides comprehensive audit logging for validation and enforcement events.
//! Supports querying, filtering, and retention policies.

use crate::standards::{StandardViolation, ViolationSeverity};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Errors that can occur during audit operations
#[derive(Debug, Error)]
pub enum AuditLoggerError {
    #[error("Failed to log event: {0}")]
    LogError(String),

    #[error("Failed to query logs: {0}")]
    QueryError(String),

    #[error("Invalid filter parameters: {0}")]
    InvalidFilter(String),
}

/// Result type for audit logger operations
pub type AuditLoggerResult<T> = Result<T, AuditLoggerError>;

/// Validation audit event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationAuditEvent {
    pub timestamp: DateTime<Utc>,
    pub project: String,
    pub file: String,
    pub language: String,
    pub violations_found: usize,
    pub critical_violations: usize,
    pub warning_violations: usize,
    pub correlation_id: String,
}

impl ValidationAuditEvent {
    pub fn new(
        project: String,
        file: String,
        language: String,
        correlation_id: String,
    ) -> Self {
        Self {
            timestamp: Utc::now(),
            project,
            file,
            language,
            violations_found: 0,
            critical_violations: 0,
            warning_violations: 0,
            correlation_id,
        }
    }

    pub fn with_violations(
        mut self,
        violations: &[StandardViolation],
    ) -> Self {
        self.violations_found = violations.len();
        self.critical_violations = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Critical)
            .count();
        self.warning_violations = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Warning)
            .count();
        self
    }
}

/// Enforcement audit event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnforcementAuditEvent {
    pub timestamp: DateTime<Utc>,
    pub project: String,
    pub file: String,
    pub violations: Vec<StandardViolation>,
    pub allowed: bool,
    pub reason: String,
    pub correlation_id: String,
}

impl EnforcementAuditEvent {
    pub fn new(
        project: String,
        file: String,
        correlation_id: String,
    ) -> Self {
        Self {
            timestamp: Utc::now(),
            project,
            file,
            violations: Vec::new(),
            allowed: true,
            reason: String::new(),
            correlation_id,
        }
    }

    pub fn with_violations(mut self, violations: Vec<StandardViolation>) -> Self {
        self.violations = violations;
        self
    }

    pub fn with_decision(mut self, allowed: bool, reason: String) -> Self {
        self.allowed = allowed;
        self.reason = reason;
        self
    }
}

/// Audit log filters for querying
#[derive(Debug, Clone, Default)]
pub struct AuditFilters {
    pub project: Option<String>,
    pub file: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub min_violations: Option<usize>,
    pub correlation_id: Option<String>,
}

impl AuditFilters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_project(mut self, project: String) -> Self {
        self.project = Some(project);
        self
    }

    pub fn with_file(mut self, file: String) -> Self {
        self.file = Some(file);
        self
    }

    pub fn with_time_range(
        mut self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Self {
        self.start_time = Some(start);
        self.end_time = Some(end);
        self
    }

    pub fn with_min_violations(mut self, min: usize) -> Self {
        self.min_violations = Some(min);
        self
    }

    pub fn with_correlation_id(mut self, id: String) -> Self {
        self.correlation_id = Some(id);
        self
    }
}

/// Audit logger trait
pub trait AuditLogger: Send + Sync {
    /// Log a validation event
    fn log_validation(&self, event: ValidationAuditEvent) -> AuditLoggerResult<()>;

    /// Log an enforcement event
    fn log_enforcement(&self, event: EnforcementAuditEvent) -> AuditLoggerResult<()>;

    /// Query validation events
    fn query_validation_events(
        &self,
        filters: &AuditFilters,
    ) -> AuditLoggerResult<Vec<ValidationAuditEvent>>;

    /// Query enforcement events
    fn query_enforcement_events(
        &self,
        filters: &AuditFilters,
    ) -> AuditLoggerResult<Vec<EnforcementAuditEvent>>;

    /// Get all events for a correlation ID
    fn get_correlation_events(
        &self,
        correlation_id: &str,
    ) -> AuditLoggerResult<CorrelationEvents>;

    /// Get audit statistics
    fn get_statistics(&self, filters: &AuditFilters) -> AuditLoggerResult<AuditStatistics>;
}

/// Events grouped by correlation ID
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationEvents {
    pub correlation_id: String,
    pub validation_events: Vec<ValidationAuditEvent>,
    pub enforcement_events: Vec<EnforcementAuditEvent>,
}

impl CorrelationEvents {
    pub fn new(correlation_id: String) -> Self {
        Self {
            correlation_id,
            validation_events: Vec::new(),
            enforcement_events: Vec::new(),
        }
    }
}

/// Audit statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditStatistics {
    pub total_validations: usize,
    pub total_enforcements: usize,
    pub total_violations: usize,
    pub critical_violations: usize,
    pub warning_violations: usize,
    pub blocked_enforcements: usize,
    pub allowed_enforcements: usize,
    pub violations_by_project: HashMap<String, usize>,
    pub violations_by_file: HashMap<String, usize>,
}

impl AuditStatistics {
    pub fn new() -> Self {
        Self {
            total_validations: 0,
            total_enforcements: 0,
            total_violations: 0,
            critical_violations: 0,
            warning_violations: 0,
            blocked_enforcements: 0,
            allowed_enforcements: 0,
            violations_by_project: HashMap::new(),
            violations_by_file: HashMap::new(),
        }
    }
}

impl Default for AuditStatistics {
    fn default() -> Self {
        Self::new()
    }
}

/// In-memory implementation of AuditLogger
pub struct InMemoryAuditLogger {
    validation_events: std::sync::Arc<parking_lot::RwLock<Vec<ValidationAuditEvent>>>,
    enforcement_events: std::sync::Arc<parking_lot::RwLock<Vec<EnforcementAuditEvent>>>,
}

impl InMemoryAuditLogger {
    pub fn new() -> Self {
        Self {
            validation_events: std::sync::Arc::new(parking_lot::RwLock::new(Vec::new())),
            enforcement_events: std::sync::Arc::new(parking_lot::RwLock::new(Vec::new())),
        }
    }

    /// Get all validation events
    pub fn get_all_validation_events(&self) -> Vec<ValidationAuditEvent> {
        self.validation_events.read().clone()
    }

    /// Get all enforcement events
    pub fn get_all_enforcement_events(&self) -> Vec<EnforcementAuditEvent> {
        self.enforcement_events.read().clone()
    }

    /// Clear all events
    pub fn clear(&self) {
        self.validation_events.write().clear();
        self.enforcement_events.write().clear();
    }
}

impl Default for InMemoryAuditLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl AuditLogger for InMemoryAuditLogger {
    fn log_validation(&self, event: ValidationAuditEvent) -> AuditLoggerResult<()> {
        self.validation_events.write().push(event);
        Ok(())
    }

    fn log_enforcement(&self, event: EnforcementAuditEvent) -> AuditLoggerResult<()> {
        self.enforcement_events.write().push(event);
        Ok(())
    }

    fn query_validation_events(
        &self,
        filters: &AuditFilters,
    ) -> AuditLoggerResult<Vec<ValidationAuditEvent>> {
        let events = self.validation_events.read();
        let filtered: Vec<_> = events
            .iter()
            .filter(|e| {
                if let Some(ref project) = filters.project {
                    if e.project != *project {
                        return false;
                    }
                }
                if let Some(ref file) = filters.file {
                    if e.file != *file {
                        return false;
                    }
                }
                if let Some(start) = filters.start_time {
                    if e.timestamp < start {
                        return false;
                    }
                }
                if let Some(end) = filters.end_time {
                    if e.timestamp > end {
                        return false;
                    }
                }
                if let Some(min_violations) = filters.min_violations {
                    if e.violations_found < min_violations {
                        return false;
                    }
                }
                if let Some(ref corr_id) = filters.correlation_id {
                    if e.correlation_id != *corr_id {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();
        Ok(filtered)
    }

    fn query_enforcement_events(
        &self,
        filters: &AuditFilters,
    ) -> AuditLoggerResult<Vec<EnforcementAuditEvent>> {
        let events = self.enforcement_events.read();
        let filtered: Vec<_> = events
            .iter()
            .filter(|e| {
                if let Some(ref project) = filters.project {
                    if e.project != *project {
                        return false;
                    }
                }
                if let Some(ref file) = filters.file {
                    if e.file != *file {
                        return false;
                    }
                }
                if let Some(start) = filters.start_time {
                    if e.timestamp < start {
                        return false;
                    }
                }
                if let Some(end) = filters.end_time {
                    if e.timestamp > end {
                        return false;
                    }
                }
                if let Some(min_violations) = filters.min_violations {
                    if e.violations.len() < min_violations {
                        return false;
                    }
                }
                if let Some(ref corr_id) = filters.correlation_id {
                    if e.correlation_id != *corr_id {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();
        Ok(filtered)
    }

    fn get_correlation_events(
        &self,
        correlation_id: &str,
    ) -> AuditLoggerResult<CorrelationEvents> {
        let mut result = CorrelationEvents::new(correlation_id.to_string());

        let validation_events = self.validation_events.read();
        result.validation_events = validation_events
            .iter()
            .filter(|e| e.correlation_id == correlation_id)
            .cloned()
            .collect();

        let enforcement_events = self.enforcement_events.read();
        result.enforcement_events = enforcement_events
            .iter()
            .filter(|e| e.correlation_id == correlation_id)
            .cloned()
            .collect();

        Ok(result)
    }

    fn get_statistics(&self, filters: &AuditFilters) -> AuditLoggerResult<AuditStatistics> {
        let mut stats = AuditStatistics::new();

        let validation_events = self.query_validation_events(filters)?;
        stats.total_validations = validation_events.len();
        for event in &validation_events {
            stats.total_violations += event.violations_found;
            stats.critical_violations += event.critical_violations;
            stats.warning_violations += event.warning_violations;
            *stats
                .violations_by_project
                .entry(event.project.clone())
                .or_insert(0) += event.violations_found;
            *stats
                .violations_by_file
                .entry(event.file.clone())
                .or_insert(0) += event.violations_found;
        }

        let enforcement_events = self.query_enforcement_events(filters)?;
        stats.total_enforcements = enforcement_events.len();
        for event in &enforcement_events {
            if event.allowed {
                stats.allowed_enforcements += 1;
            } else {
                stats.blocked_enforcements += 1;
            }
            stats.total_violations += event.violations.len();
            for violation in &event.violations {
                if violation.severity == ViolationSeverity::Critical {
                    stats.critical_violations += 1;
                } else if violation.severity == ViolationSeverity::Warning {
                    stats.warning_violations += 1;
                }
            }
            *stats
                .violations_by_project
                .entry(event.project.clone())
                .or_insert(0) += event.violations.len();
            *stats
                .violations_by_file
                .entry(event.file.clone())
                .or_insert(0) += event.violations.len();
        }

        Ok(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::CodeLocation;

    fn create_test_violation(severity: ViolationSeverity) -> StandardViolation {
        StandardViolation::new(
            "test-standard".to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            severity,
            CodeLocation::new(
                "src/main.rs".to_string(),
                42,
                10,
                "let x = 5;".to_string(),
            ),
            "Test violation".to_string(),
            "let myVar = 5;".to_string(),
        )
    }

    #[test]
    fn test_validation_audit_event_creation() {
        let event = ValidationAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "rust".to_string(),
            "corr-123".to_string(),
        );

        assert_eq!(event.project, "project-1");
        assert_eq!(event.file, "src/main.rs");
        assert_eq!(event.language, "rust");
        assert_eq!(event.violations_found, 0);
    }

    #[test]
    fn test_validation_audit_event_with_violations() {
        let violations = vec![
            create_test_violation(ViolationSeverity::Critical),
            create_test_violation(ViolationSeverity::Warning),
        ];

        let event = ValidationAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "rust".to_string(),
            "corr-123".to_string(),
        )
        .with_violations(&violations);

        assert_eq!(event.violations_found, 2);
        assert_eq!(event.critical_violations, 1);
        assert_eq!(event.warning_violations, 1);
    }

    #[test]
    fn test_enforcement_audit_event_creation() {
        let event = EnforcementAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "corr-123".to_string(),
        );

        assert_eq!(event.project, "project-1");
        assert_eq!(event.file, "src/main.rs");
        assert!(event.allowed);
        assert!(event.violations.is_empty());
    }

    #[test]
    fn test_enforcement_audit_event_with_decision() {
        let event = EnforcementAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "corr-123".to_string(),
        )
        .with_decision(false, "Critical violations found".to_string());

        assert!(!event.allowed);
        assert_eq!(event.reason, "Critical violations found");
    }

    #[test]
    fn test_audit_filters_default() {
        let filters = AuditFilters::new();

        assert!(filters.project.is_none());
        assert!(filters.file.is_none());
        assert!(filters.start_time.is_none());
        assert!(filters.end_time.is_none());
    }

    #[test]
    fn test_audit_filters_with_project() {
        let filters = AuditFilters::new().with_project("project-1".to_string());

        assert_eq!(filters.project, Some("project-1".to_string()));
    }

    #[test]
    fn test_in_memory_logger_log_validation() {
        let logger = InMemoryAuditLogger::new();
        let event = ValidationAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "rust".to_string(),
            "corr-123".to_string(),
        );

        let result = logger.log_validation(event);
        assert!(result.is_ok());

        let events = logger.get_all_validation_events();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_in_memory_logger_log_enforcement() {
        let logger = InMemoryAuditLogger::new();
        let event = EnforcementAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "corr-123".to_string(),
        );

        let result = logger.log_enforcement(event);
        assert!(result.is_ok());

        let events = logger.get_all_enforcement_events();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_query_validation_events_by_project() {
        let logger = InMemoryAuditLogger::new();

        let event1 = ValidationAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "rust".to_string(),
            "corr-1".to_string(),
        );
        let event2 = ValidationAuditEvent::new(
            "project-2".to_string(),
            "src/lib.rs".to_string(),
            "rust".to_string(),
            "corr-2".to_string(),
        );

        logger.log_validation(event1).unwrap();
        logger.log_validation(event2).unwrap();

        let filters = AuditFilters::new().with_project("project-1".to_string());
        let results = logger.query_validation_events(&filters).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].project, "project-1");
    }

    #[test]
    fn test_query_enforcement_events_by_file() {
        let logger = InMemoryAuditLogger::new();

        let event1 = EnforcementAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "corr-1".to_string(),
        );
        let event2 = EnforcementAuditEvent::new(
            "project-1".to_string(),
            "src/lib.rs".to_string(),
            "corr-2".to_string(),
        );

        logger.log_enforcement(event1).unwrap();
        logger.log_enforcement(event2).unwrap();

        let filters = AuditFilters::new().with_file("src/main.rs".to_string());
        let results = logger.query_enforcement_events(&filters).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].file, "src/main.rs");
    }

    #[test]
    fn test_get_correlation_events() {
        let logger = InMemoryAuditLogger::new();

        let val_event = ValidationAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "rust".to_string(),
            "corr-123".to_string(),
        );
        let enf_event = EnforcementAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "corr-123".to_string(),
        );

        logger.log_validation(val_event).unwrap();
        logger.log_enforcement(enf_event).unwrap();

        let result = logger.get_correlation_events("corr-123").unwrap();

        assert_eq!(result.validation_events.len(), 1);
        assert_eq!(result.enforcement_events.len(), 1);
    }

    #[test]
    fn test_get_statistics() {
        let logger = InMemoryAuditLogger::new();

        let violations = vec![
            create_test_violation(ViolationSeverity::Critical),
            create_test_violation(ViolationSeverity::Warning),
        ];

        let val_event = ValidationAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "rust".to_string(),
            "corr-1".to_string(),
        )
        .with_violations(&violations);

        logger.log_validation(val_event).unwrap();

        let filters = AuditFilters::new();
        let stats = logger.get_statistics(&filters).unwrap();

        assert_eq!(stats.total_validations, 1);
        assert_eq!(stats.total_violations, 2);
        assert_eq!(stats.critical_violations, 1);
        assert_eq!(stats.warning_violations, 1);
    }

    #[test]
    fn test_clear_events() {
        let logger = InMemoryAuditLogger::new();

        let val_event = ValidationAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "rust".to_string(),
            "corr-1".to_string(),
        );
        let enf_event = EnforcementAuditEvent::new(
            "project-1".to_string(),
            "src/main.rs".to_string(),
            "corr-2".to_string(),
        );

        logger.log_validation(val_event).unwrap();
        logger.log_enforcement(enf_event).unwrap();

        assert_eq!(logger.get_all_validation_events().len(), 1);
        assert_eq!(logger.get_all_enforcement_events().len(), 1);

        logger.clear();

        assert_eq!(logger.get_all_validation_events().len(), 0);
        assert_eq!(logger.get_all_enforcement_events().len(), 0);
    }
}
