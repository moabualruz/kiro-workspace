//! Generation Audit Logger
//!
//! Logs all generation attempts, enforcement decisions, and violations detected
//! during the code generation pipeline.

use crate::standards::{
    StandardViolation, ViolationSeverity,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Generation audit event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationAuditEvent {
    /// Correlation ID for tracking
    pub correlation_id: String,

    /// Event type
    pub event_type: GenerationEventType,

    /// Project ID
    pub project_id: String,

    /// Generated file path
    pub file_path: String,

    /// Language of generated code
    pub language: String,

    /// Violations detected
    pub violations: Vec<StandardViolation>,

    /// Enforcement decision
    pub enforcement_decision: String,

    /// Whether generation was allowed
    pub allowed: bool,

    /// Timestamp
    pub timestamp: String,

    /// Additional context
    pub context: std::collections::HashMap<String, String>,
}

/// Generation event type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum GenerationEventType {
    /// Generation started
    GenerationStarted,

    /// Pre-generation validation
    PreGenerationValidation,

    /// Code generated
    CodeGenerated,

    /// Post-generation validation
    PostGenerationValidation,

    /// Violations detected
    ViolationsDetected,

    /// Enforcement decision made
    EnforcementDecision,

    /// Generation allowed
    GenerationAllowed,

    /// Generation blocked
    GenerationBlocked,

    /// Generation completed
    GenerationCompleted,

    /// Generation failed
    GenerationFailed,
}

impl GenerationAuditEvent {
    /// Create a new generation audit event
    pub fn new(
        correlation_id: String,
        event_type: GenerationEventType,
        project_id: String,
        file_path: String,
        language: String,
    ) -> Self {
        Self {
            correlation_id,
            event_type,
            project_id,
            file_path,
            language,
            violations: Vec::new(),
            enforcement_decision: String::new(),
            allowed: true,
            timestamp: Utc::now().to_rfc3339(),
            context: std::collections::HashMap::new(),
        }
    }

    /// Add violations to the event
    pub fn with_violations(mut self, violations: Vec<StandardViolation>) -> Self {
        self.violations = violations;
        self
    }

    /// Set enforcement decision
    pub fn with_enforcement_decision(mut self, decision: String) -> Self {
        self.enforcement_decision = decision;
        self
    }

    /// Set whether generation was allowed
    pub fn with_allowed(mut self, allowed: bool) -> Self {
        self.allowed = allowed;
        self
    }

    /// Add context
    pub fn with_context(mut self, key: String, value: String) -> Self {
        self.context.insert(key, value);
        self
    }

    /// Get violation summary
    pub fn get_violation_summary(&self) -> ViolationSummary {
        let critical = self
            .violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Critical)
            .count();
        let errors = self
            .violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Error)
            .count();
        let warnings = self
            .violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Warning)
            .count();
        let info = self
            .violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Info)
            .count();

        ViolationSummary {
            total: self.violations.len(),
            critical,
            errors,
            warnings,
            info,
        }
    }
}

/// Violation summary for audit events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationSummary {
    /// Total violations
    pub total: usize,

    /// Critical violations
    pub critical: usize,

    /// Error violations
    pub errors: usize,

    /// Warning violations
    pub warnings: usize,

    /// Info violations
    pub info: usize,
}

/// Generation audit logger
pub trait GenerationAuditLogger: Send + Sync {
    /// Log a generation audit event
    fn log_event(&self, event: GenerationAuditEvent) -> Result<(), String>;

    /// Query events by correlation ID
    fn query_by_correlation_id(&self, correlation_id: &str) -> Result<Vec<GenerationAuditEvent>, String>;

    /// Query events by project ID
    fn query_by_project(&self, project_id: &str) -> Result<Vec<GenerationAuditEvent>, String>;

    /// Query events by event type
    fn query_by_event_type(&self, event_type: GenerationEventType) -> Result<Vec<GenerationAuditEvent>, String>;

    /// Get events for a specific generation attempt
    fn get_generation_attempt(&self, correlation_id: &str) -> Result<GenerationAttempt, String>;
}

/// A complete generation attempt with all related events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationAttempt {
    /// Correlation ID
    pub correlation_id: String,

    /// Project ID
    pub project_id: String,

    /// File path
    pub file_path: String,

    /// Language
    pub language: String,

    /// All events for this attempt
    pub events: Vec<GenerationAuditEvent>,

    /// Whether generation was allowed
    pub allowed: bool,

    /// Total violations
    pub total_violations: usize,

    /// Start time
    pub start_time: String,

    /// End time
    pub end_time: Option<String>,

    /// Duration in milliseconds
    pub duration_ms: Option<u64>,
}

impl GenerationAttempt {
    /// Create a new generation attempt
    pub fn new(
        correlation_id: String,
        project_id: String,
        file_path: String,
        language: String,
    ) -> Self {
        Self {
            correlation_id,
            project_id,
            file_path,
            language,
            events: Vec::new(),
            allowed: true,
            total_violations: 0,
            start_time: Utc::now().to_rfc3339(),
            end_time: None,
            duration_ms: None,
        }
    }

    /// Add an event to the attempt
    pub fn add_event(&mut self, event: GenerationAuditEvent) {
        self.total_violations = event.violations.len();
        self.allowed = event.allowed;
        self.events.push(event);
    }

    /// Mark the attempt as complete
    pub fn complete(&mut self) {
        self.end_time = Some(Utc::now().to_rfc3339());
        if let Ok(start) = chrono::DateTime::parse_from_rfc3339(&self.start_time) {
            if let Ok(end) = chrono::DateTime::parse_from_rfc3339(
                self.end_time.as_ref().unwrap(),
            ) {
                self.duration_ms = Some((end.timestamp_millis() - start.timestamp_millis()) as u64);
            }
        }
    }

    /// Get violation summary
    pub fn get_violation_summary(&self) -> ViolationSummary {
        let mut critical = 0;
        let mut errors = 0;
        let mut warnings = 0;
        let mut info = 0;

        for event in &self.events {
            for violation in &event.violations {
                match violation.severity {
                    ViolationSeverity::Critical => critical += 1,
                    ViolationSeverity::Error => errors += 1,
                    ViolationSeverity::Warning => warnings += 1,
                    ViolationSeverity::Info => info += 1,
                }
            }
        }

        ViolationSummary {
            total: self.total_violations,
            critical,
            errors,
            warnings,
            info,
        }
    }
}

/// In-memory implementation of GenerationAuditLogger
pub struct InMemoryGenerationAuditLogger {
    events: Arc<parking_lot::RwLock<Vec<GenerationAuditEvent>>>,
}

impl InMemoryGenerationAuditLogger {
    /// Create a new in-memory generation audit logger
    pub fn new() -> Self {
        Self {
            events: Arc::new(parking_lot::RwLock::new(Vec::new())),
        }
    }

    /// Get all events
    pub fn get_all_events(&self) -> Vec<GenerationAuditEvent> {
        self.events.read().clone()
    }

    /// Clear all events
    pub fn clear(&self) {
        self.events.write().clear();
    }
}

impl Default for InMemoryGenerationAuditLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl GenerationAuditLogger for InMemoryGenerationAuditLogger {
    fn log_event(&self, event: GenerationAuditEvent) -> Result<(), String> {
        self.events.write().push(event);
        Ok(())
    }

    fn query_by_correlation_id(&self, correlation_id: &str) -> Result<Vec<GenerationAuditEvent>, String> {
        let events = self.events.read();
        Ok(events
            .iter()
            .filter(|e| e.correlation_id == correlation_id)
            .cloned()
            .collect())
    }

    fn query_by_project(&self, project_id: &str) -> Result<Vec<GenerationAuditEvent>, String> {
        let events = self.events.read();
        Ok(events
            .iter()
            .filter(|e| e.project_id == project_id)
            .cloned()
            .collect())
    }

    fn query_by_event_type(&self, event_type: GenerationEventType) -> Result<Vec<GenerationAuditEvent>, String> {
        let events = self.events.read();
        Ok(events
            .iter()
            .filter(|e| e.event_type == event_type)
            .cloned()
            .collect())
    }

    fn get_generation_attempt(&self, correlation_id: &str) -> Result<GenerationAttempt, String> {
        let events = self.query_by_correlation_id(correlation_id)?;

        if events.is_empty() {
            return Err(format!("No events found for correlation ID: {}", correlation_id));
        }

        let first_event = &events[0];
        let mut attempt = GenerationAttempt::new(
            correlation_id.to_string(),
            first_event.project_id.clone(),
            first_event.file_path.clone(),
            first_event.language.clone(),
        );

        for event in events {
            attempt.add_event(event);
        }

        attempt.complete();
        Ok(attempt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generation_audit_event_creation() {
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::GenerationStarted,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        assert_eq!(event.correlation_id, "test-correlation-id");
        assert_eq!(event.project_id, "test-project");
        assert_eq!(event.file_path, "test.rs");
        assert_eq!(event.language, "rust");
        assert!(event.allowed);
    }

    #[test]
    fn test_generation_audit_event_with_violations() {
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::ViolationsDetected,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        )
        .with_allowed(false);

        assert!(!event.allowed);
    }

    #[test]
    fn test_in_memory_logger_creation() {
        let logger = InMemoryGenerationAuditLogger::new();
        let events = logger.get_all_events();
        assert!(events.is_empty());
    }

    #[test]
    fn test_in_memory_logger_log_event() {
        let logger = InMemoryGenerationAuditLogger::new();
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::GenerationStarted,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        let result = logger.log_event(event);
        assert!(result.is_ok());

        let events = logger.get_all_events();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_in_memory_logger_query_by_correlation_id() {
        let logger = InMemoryGenerationAuditLogger::new();
        let event = GenerationAuditEvent::new(
            "test-correlation-id".to_string(),
            GenerationEventType::GenerationStarted,
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        logger.log_event(event).unwrap();

        let events = logger.query_by_correlation_id("test-correlation-id").unwrap();
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn test_generation_attempt_creation() {
        let attempt = GenerationAttempt::new(
            "test-correlation-id".to_string(),
            "test-project".to_string(),
            "test.rs".to_string(),
            "rust".to_string(),
        );

        assert_eq!(attempt.correlation_id, "test-correlation-id");
        assert_eq!(attempt.project_id, "test-project");
        assert!(attempt.events.is_empty());
    }
}
