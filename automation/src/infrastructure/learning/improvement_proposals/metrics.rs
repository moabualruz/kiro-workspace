//! Metrics and observability for improvement proposals
//!
//! Tracks:
//! - Proposal generation rate and performance
//! - Pattern analysis performance
//! - Proposal storage performance
//! - Approval/rejection ratios
//! - Improvement application success rates
//! - Validation failure rates

use crate::infrastructure::telemetry::collector::MetricsCollector;
use crate::infrastructure::telemetry::metrics::Metric;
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
    pub fn record_proposal_generated(
        &self,
        resource_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("operation".to_string(), "proposal_generated".to_string());

        self.collector
            .record_counter("improvement_proposals_generated", 1, tags)
    }

    /// Record pattern analysis performance
    pub fn record_pattern_analysis_duration(
        &self,
        duration_ms: u64,
        pattern_count: usize,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("operation".to_string(), "pattern_analysis".to_string());
        tags.insert("pattern_count".to_string(), pattern_count.to_string());

        self.collector
            .record_duration("pattern_analysis_duration_ms", duration_ms, tags)
    }

    /// Record proposal storage performance
    pub fn record_proposal_storage_duration(
        &self,
        duration_ms: u64,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("operation".to_string(), "proposal_storage".to_string());

        self.collector
            .record_duration("proposal_storage_duration_ms", duration_ms, tags)
    }

    /// Record high-confidence patterns identified
    pub fn record_high_confidence_patterns(
        &self,
        count: usize,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("operation".to_string(), "pattern_filtering".to_string());

        self.collector
            .record_counter("high_confidence_patterns", count as u64, tags)
    }

    // ============ Approval Workflow Metrics ============

    /// Record proposal approval
    pub fn record_proposal_approved(
        &self,
        resource_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("decision".to_string(), "approved".to_string());

        self.collector.record_counter("proposal_decisions", 1, tags)
    }

    /// Record proposal rejection
    pub fn record_proposal_rejected(
        &self,
        resource_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("decision".to_string(), "rejected".to_string());

        self.collector.record_counter("proposal_decisions", 1, tags)
    }

    /// Record approval decision time
    pub fn record_approval_decision_time(
        &self,
        duration_ms: u64,
        decision: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("decision".to_string(), decision.to_string());
        tags.insert("operation".to_string(), "approval_decision".to_string());

        self.collector
            .record_duration("approval_decision_time_ms", duration_ms, tags)
    }

    /// Record pending proposal count
    pub fn record_pending_proposals(
        &self,
        count: usize,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("status".to_string(), "pending".to_string());

        self.collector
            .record_gauge("pending_proposals", count as f64, tags)
    }

    // ============ Improvement Application Metrics ============

    /// Record successful improvement application
    pub fn record_improvement_applied(
        &self,
        resource_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("result".to_string(), "success".to_string());

        self.collector
            .record_counter("improvements_applied", 1, tags)
    }

    /// Record failed improvement application
    pub fn record_improvement_failed(
        &self,
        resource_type: &str,
        reason: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert("result".to_string(), "failure".to_string());
        tags.insert("reason".to_string(), reason.to_string());

        self.collector
            .record_counter("improvements_failed", 1, tags)
    }

    /// Record improvement application duration
    pub fn record_improvement_application_duration(
        &self,
        duration_ms: u64,
        resource_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("resource_type".to_string(), resource_type.to_string());
        tags.insert(
            "operation".to_string(),
            "improvement_application".to_string(),
        );

        self.collector
            .record_duration("improvement_application_duration_ms", duration_ms, tags)
    }

    /// Record validation failure
    pub fn record_validation_failure(
        &self,
        validation_type: &str,
        resource_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("validation_type".to_string(), validation_type.to_string());
        tags.insert("resource_type".to_string(), resource_type.to_string());

        self.collector
            .record_counter("validation_failures", 1, tags)
    }

    /// Record validation success
    pub fn record_validation_success(
        &self,
        validation_type: &str,
        resource_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("validation_type".to_string(), validation_type.to_string());
        tags.insert("resource_type".to_string(), resource_type.to_string());

        self.collector
            .record_counter("validation_successes", 1, tags)
    }

    // ============ Alerting Metrics ============

    /// Record alert triggered
    pub fn record_alert_triggered(
        &self,
        alert_type: &str,
        severity: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
        let mut tags = HashMap::new();
        tags.insert("alert_type".to_string(), alert_type.to_string());
        tags.insert("severity".to_string(), severity.to_string());

        self.collector.record_counter("alerts_triggered", 1, tags)
    }

    /// Record alert resolved
    pub fn record_alert_resolved(
        &self,
        alert_type: &str,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<()> {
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
    pub fn record(
        self,
        collector: &Arc<MetricsCollector>,
    ) -> crate::infrastructure::telemetry::error::TelemetryResult<u64> {
        let ms = self.elapsed_ms();
        let metric = Metric::duration(&self.name, ms).with_tags(self.tags);
        collector.record(metric)?;
        Ok(ms)
    }
}
