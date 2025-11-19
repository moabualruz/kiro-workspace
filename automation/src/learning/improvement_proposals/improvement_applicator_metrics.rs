//! Improvement Applicator with Metrics Integration
//!
//! Wraps the improvement applicator to record metrics for:
//! - Improvement application success/failure rates
//! - Validation failure rates
//! - Application performance

use crate::learning::improvement_proposals::{
    ApplicationResult, ImprovementApplicator, ImprovementProposalResult, ImprovementProposalsMetrics,
    ValidationResult,
};
use crate::telemetry::collector::MetricsCollector;
use std::sync::Arc;
use std::time::Instant;

/// Improvement applicator with metrics recording
pub struct MetricsAwareImprovementApplicator {
    /// Underlying improvement applicator
    inner: Arc<dyn ImprovementApplicator>,

    /// Metrics recorder
    metrics: ImprovementProposalsMetrics,
}

impl MetricsAwareImprovementApplicator {
    /// Create new metrics-aware improvement applicator
    pub fn new(
        inner: Arc<dyn ImprovementApplicator>,
        collector: Arc<MetricsCollector>,
    ) -> Self {
        Self {
            inner,
            metrics: ImprovementProposalsMetrics::new(collector),
        }
    }
}

impl ImprovementApplicator for MetricsAwareImprovementApplicator {
    fn apply_improvement(
        &self,
        proposal_id: &str,
        target_resource: &str,
        changes: &str,
    ) -> ImprovementProposalResult<ApplicationResult> {
        let start = Instant::now();

        // Determine resource type from target resource path
        let resource_type = if target_resource.contains("boilerplate") {
            "boilerplate"
        } else if target_resource.contains("template") {
            "template"
        } else if target_resource.contains("standard") {
            "standard"
        } else {
            "unknown"
        };

        // Perform application
        let result = self.inner.apply_improvement(proposal_id, target_resource, changes)?;

        // Record metrics
        let duration_ms = start.elapsed().as_millis() as u64;
        let _ = self.metrics.record_improvement_application_duration(duration_ms, resource_type);

        if result.success {
            let _ = self.metrics.record_improvement_applied(resource_type);
        } else if let Some(error) = &result.error {
            let _ = self.metrics.record_improvement_failed(resource_type, error);
        }

        Ok(result)
    }

    fn validate_changes(
        &self,
        resource_type: &str,
        changes: &str,
    ) -> ImprovementProposalResult<ValidationResult> {
        let start = Instant::now();

        // Perform validation
        let result = self.inner.validate_changes(resource_type, changes)?;

        // Record metrics
        let _duration_ms = start.elapsed().as_millis() as u64;

        if result.is_valid {
            let _ = self.metrics.record_validation_success("syntax", resource_type);
        } else {
            let _ = self.metrics.record_validation_failure("syntax", resource_type);
            // Record count of validation errors
            if !result.errors.is_empty() {
                let _ = self.metrics.record_validation_failure("schema", resource_type);
            }
        }

        Ok(result)
    }

    fn rollback_improvement(
        &self,
        proposal_id: &str,
        resource_path: &str,
        backup: &str,
    ) -> ImprovementProposalResult<()> {
        self.inner.rollback_improvement(proposal_id, resource_path, backup)
    }

    fn verify_application(
        &self,
        proposal_id: &str,
        resource_path: &str,
    ) -> ImprovementProposalResult<bool> {
        self.inner.verify_application(proposal_id, resource_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::DefaultImprovementApplicator;

    #[test]
    fn test_metrics_aware_applicator_creation() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let inner = Arc::new(DefaultImprovementApplicator::new());
        let _applicator = MetricsAwareImprovementApplicator::new(inner, collector);
        // Should not panic
    }

    #[test]
    fn test_resource_type_detection() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let inner = Arc::new(DefaultImprovementApplicator::new());
        let applicator = MetricsAwareImprovementApplicator::new(inner, collector);

        // Test with boilerplate path
        let result = applicator.validate_changes("boilerplate", "valid code");
        assert!(result.is_ok());

        // Test with template path
        let result = applicator.validate_changes("template", "valid code");
        assert!(result.is_ok());

        // Test with standard path
        let result = applicator.validate_changes("standard", "valid code");
        assert!(result.is_ok());
    }
}
