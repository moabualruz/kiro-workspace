//! Approval Workflow with Metrics Integration
//!
//! Wraps the approval workflow to record metrics for:
//! - Approval/rejection decisions
//! - Decision timing
//! - Pending proposal counts

use crate::learning::improvement_proposals::{
    ApprovalRecord, ApprovalWorkflow, ImprovementProposal, ImprovementProposalResult,
    ImprovementProposalsMetrics, ProposalPresentation, ProposalStatus,
};
use crate::telemetry::collector::MetricsCollector;
use std::sync::Arc;
use std::time::Instant;

/// Approval workflow with metrics recording
pub struct MetricsAwareApprovalWorkflow {
    /// Underlying approval workflow
    inner: Arc<dyn ApprovalWorkflow>,

    /// Metrics recorder
    metrics: ImprovementProposalsMetrics,
}

impl MetricsAwareApprovalWorkflow {
    /// Create new metrics-aware approval workflow
    pub fn new(
        inner: Arc<dyn ApprovalWorkflow>,
        collector: Arc<MetricsCollector>,
    ) -> Self {
        Self {
            inner,
            metrics: ImprovementProposalsMetrics::new(collector),
        }
    }

    /// Record pending proposals count
    pub fn record_pending_count(&self) -> ImprovementProposalResult<()> {
        let pending = self.inner.list_pending_proposals()?;
        let _ = self.metrics.record_pending_proposals(pending.len());
        Ok(())
    }
}

impl ApprovalWorkflow for MetricsAwareApprovalWorkflow {
    fn present_for_approval(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalPresentation> {
        self.inner.present_for_approval(proposal_id)
    }

    fn approve_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
    ) -> ImprovementProposalResult<ApprovalRecord> {
        let start = Instant::now();

        // Get proposal to determine resource type
        let presentation = self.inner.present_for_approval(proposal_id)?;
        let resource_type = presentation.proposal.resource_type.to_string();

        // Perform approval
        let record = self.inner.approve_proposal(proposal_id, approver_id)?;

        // Record metrics
        let duration_ms = start.elapsed().as_millis() as u64;
        let _ = self.metrics.record_proposal_approved(&resource_type);
        let _ = self.metrics.record_approval_decision_time(duration_ms, "approved");

        // Update pending count
        let _ = self.record_pending_count();

        Ok(record)
    }

    fn reject_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
        reason: &str,
    ) -> ImprovementProposalResult<ApprovalRecord> {
        let start = Instant::now();

        // Get proposal to determine resource type
        let presentation = self.inner.present_for_approval(proposal_id)?;
        let resource_type = presentation.proposal.resource_type.to_string();

        // Perform rejection
        let record = self.inner.reject_proposal(proposal_id, approver_id, reason)?;

        // Record metrics
        let duration_ms = start.elapsed().as_millis() as u64;
        let _ = self.metrics.record_proposal_rejected(&resource_type);
        let _ = self.metrics.record_approval_decision_time(duration_ms, "rejected");

        // Update pending count
        let _ = self.record_pending_count();

        Ok(record)
    }

    fn get_approval_status(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalStatus> {
        self.inner.get_approval_status(proposal_id)
    }

    fn get_approval_history(&self, proposal_id: &str) -> ImprovementProposalResult<Vec<ApprovalRecord>> {
        self.inner.get_approval_history(proposal_id)
    }

    fn list_pending_proposals(&self) -> ImprovementProposalResult<Vec<ImprovementProposal>> {
        let pending = self.inner.list_pending_proposals()?;
        let _ = self.metrics.record_pending_proposals(pending.len());
        Ok(pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::{
        DefaultApprovalWorkflow, ImprovementProposal, ResourceType,
    };

    fn create_test_proposal(id: &str) -> ImprovementProposal {
        ImprovementProposal::new(
            id.to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        )
    }

    #[test]
    fn test_metrics_aware_approval() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let inner = Arc::new(DefaultApprovalWorkflow::new());
        let workflow = MetricsAwareApprovalWorkflow::new(inner.clone(), collector);

        let proposal = create_test_proposal("prop-1");
        inner.add_proposal(proposal).unwrap();

        let record = workflow.approve_proposal("prop-1", "admin-1").unwrap();
        assert_eq!(record.proposal_id, "prop-1");
    }

    #[test]
    fn test_metrics_aware_rejection() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let inner = Arc::new(DefaultApprovalWorkflow::new());
        let workflow = MetricsAwareApprovalWorkflow::new(inner.clone(), collector);

        let proposal = create_test_proposal("prop-1");
        inner.add_proposal(proposal).unwrap();

        let record = workflow
            .reject_proposal("prop-1", "admin-1", "Not applicable")
            .unwrap();
        assert_eq!(record.proposal_id, "prop-1");
    }

    #[test]
    fn test_pending_count_recording() {
        let collector = Arc::new(MetricsCollector::with_defaults());
        let inner = Arc::new(DefaultApprovalWorkflow::new());
        let workflow = MetricsAwareApprovalWorkflow::new(inner.clone(), collector);

        let proposal1 = create_test_proposal("prop-1");
        let proposal2 = create_test_proposal("prop-2");
        inner.add_proposal(proposal1).unwrap();
        inner.add_proposal(proposal2).unwrap();

        let pending = workflow.list_pending_proposals().unwrap();
        assert_eq!(pending.len(), 2);
    }
}
