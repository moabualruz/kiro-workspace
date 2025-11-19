//! Metrics and observability for improvement proposals
//!
//! Tracks:
//! - Proposal generation rate and performance
//! - Pattern analysis performance
//! - Proposal storage performance
//! - Approval/rejection ratios
//! - Improvement application success rates
//! - Validation failure rates

use crate::telemetry::collector::MetricsCollector;
use crate::telemetry::metrics::Metric;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

/// Metrics for improvement proposals feature
pub struct ImprovementProposalsMetrics {
    collector: Arc<MetricsCollector>,
}

impl ImprovementProposalsMetrics {
    /// Create new metrics instance
    pub fn new(collector: Arc<MetricsCollector>) -> Self {
        Self { collector }
    }

    // ============ Proposal Generation Metrics ============

    /// Record proposal generation rate
    pub fn record_proposal_generated(&self, resource_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("operation".to_string(), "proposal_generated".to_string());

        self.collector.record_counter("improvement_proposals_generated", 1, tags)
    }

    /// Record pattern analysis performance
    pub fn record_pattern_analysis_duration(&self, duration_ms: u64, pattern_count: usize) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("operation".to_string(), "pattern_analysis".to_string());
        tags.insert("pattern_count".to_string(), pattern_count.to_string());

        self.collector.record_duration("pattern_analysis_duration_ms", duration_ms, tags)
    }

    /// Record proposal storage performance
    pub fn record_proposal_storage_duration(&self, duration_ms: u64) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("operation".to_string(), "proposal_storage".to_string());

        self.collector.record_duration("proposal_storage_duration_ms", duration_ms, tags)
    }

    /// Record high-confidence patterns identified
    pub fn record_high_confidence_patterns(&self, count: usize) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("operation".to_string(), "pattern_filtering".to_string());

        self.collector.record_counter("high_confidence_patterns", count as u64, tags)
    }

    // ============ Approval Workflow Metrics ============

    /// Record proposal approval
    pub fn record_proposal_approved(&self, resource_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("decision".to_string(), "approved".to_string());

        self.collector.record_counter("proposal_decisions", 1, tags)
    }

    /// Record proposal rejection
    pub fn record_proposal_rejected(&self, resource_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("decision".to_string(), "rejected".to_string());

        self.collector.record_counter("proposal_decisions", 1, tags)
    }

    /// Record approval decision time
    pub fn record_approval_decision_time(&self, duration_ms: u64, decision: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("decision".to_string(), decision.to_string());
        tags.insert("operation".to_string(), "approval_decision".to_string());

        self.collector.record_duration("approval_decision_time_ms", duration_ms, tags)
    }

    /// Record pending proposal count
    pub fn record_pending_proposals(&self, count: usize) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("status".to_string(), "pending".to_string());

        self.collector.record_gauge("pending_proposals", count as f64, tags)
    }

    // ============ Improvement Application Metrics ============

    /// Record successful improvement application
    pub fn record_improvement_applied(&self, resource_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("result".to_string(), "success".to_string());

        self.collector.record_counter("improvements_applied", 1, tags)
    }

    /// Record failed improvement application
    pub fn record_improvement_failed(&self, resource_type: &str, reason: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("result".to_string(), "failure".to_string());
        tags.insert("reason".to_string(), reason.to_string());

        self.collector.record_counter("improvements_failed", 1, tags)
    }

    /// Record improvement application duration
    pub fn record_improvement_application_duration(&self, duration_ms: u64, resource_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("operation".to_string(), "improvement_application".to_string());

        self.collector.record_duration("improvement_application_duration_ms", duration_ms, tags)
    }

    /// Record validation failure
    pub fn record_validation_failure(&self, validation_type: &str, resource_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("validation_type".to_string(), validation_type.to_string());
        tags.insert("resource_type".to_string(), resource_type.to_string());

        self.collector.record_counter("validation_failures", 1, tags)
    }

    /// Record validation success
    pub fn record_validation_success(&self, validation_type: &str, resource_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("validation_type".to_string(), validation_type.to_string());
        tags.insert("resource_type".to_string(), resource_type.to_string());

        self.collector.record_counter("validation_successes", 1, tags)
    }

    // ============ Alerting Metrics ============

    /// Record alert triggered
    pub fn record_alert_triggered(&self, alert_type: &str, severity: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("alert_type".to_string(), alert_type.to_string());
        tags.insert("severity".to_string(), severity.to_string());

        self.collector.record_counter("alerts_triggered", 1, tags)
    }

    /// Record alert resolved
    pub fn record_alert_resolved(&self, alert_type: &str) -> crate::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("alert_type".to_string(), alert_type.to_string());

        self.collector.record_counter("alerts_resolved", 1, tags)
    }
}

/// Timer for measuring operation duration
pub struct OperationTimer {
    start: Instant,
    name: String,
    tags: HashMap<String, String>,
}

impl OperationTimer {
    /// Create new operation timer
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            start: Instant::now(),
            name: name.into(),
            tags: HashMap::new(),
        }
    }

    /// Add a tag
    pub fn with_tag(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(key.into(), value.into());
        self
    }

    /// Get elapsed time in milliseconds
    pub fn elapsed_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    /// Record to metrics collector
    pub fn record(self, collector: &Arc<MetricsCollector>) -> crate::telemetry::error::TelemetryResult<u64> {
        let ms = self.elapsed_ms();
        let metric = Metric::duration(&self.name, ms).with_tags(self.tags);
        collector.record(metric)?;
        Ok(ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_creation() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let metrics = ImprovementProposalsMetrics::new(collector);

        // Should not panic
        let _ = metrics.record_proposal_generated("boilerplate");
    }

    #[test]
    fn test_operation_timer() {
        let timer = OperationTimer::new("test_operation")
            .with_tag("resource_type", "template");

        std::thread::sleep(std::time::Duration::from_millis(5));
        let elapsed = timer.elapsed_ms();
        assert!(elapsed >= 5);
    }

    #[test]
    fn test_approval_metrics() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let metrics = ImprovementProposalsMetrics::new(collector);

        let _ = metrics.record_proposal_approved("boilerplate");
        let _ = metrics.record_proposal_rejected("template");
        let _ = metrics.record_pending_proposals(5);
    }

    #[test]
    fn test_application_metrics() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let metrics = ImprovementProposalsMetrics::new(collector);

        let _ = metrics.record_improvement_applied("boilerplate");
        let _ = metrics.record_improvement_failed("template", "syntax_error");
        let _ = metrics.record_validation_failure("syntax", "boilerplate");
    }
}
