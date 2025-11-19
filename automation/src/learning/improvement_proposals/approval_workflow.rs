//! Approval Workflow Component
//!
//! Manages administrator review and approval decisions for improvement proposals.
//! Implements the workflow for presenting proposals, recording approvals/rejections,
//! and managing proposal status transitions.

use crate::learning::improvement_proposals::{
    ApprovalDecision, ApprovalRecord, ImprovementProposal, ImprovementProposalError,
    ImprovementProposalResult, ProposalStatus,
};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Data structure for presenting a proposal to an administrator
#[derive(Debug, Clone)]
pub struct ProposalPresentation {
    /// The proposal being presented
    pub proposal: ImprovementProposal,

    /// Formatted description for display
    pub display_description: String,

    /// Formatted rationale for display
    pub display_rationale: String,

    /// Formatted impact for display
    pub display_impact: String,
}

impl ProposalPresentation {
    /// Create a new proposal presentation
    pub fn new(proposal: ImprovementProposal) -> Self {
        Self {
            display_description: proposal.description.clone(),
            display_rationale: proposal.rationale.clone(),
            display_impact: proposal.expected_impact.clone(),
            proposal,
        }
    }
}

/// Trait for managing approval workflows
pub trait ApprovalWorkflow: Send + Sync {
    /// Present a proposal to an administrator for review
    fn present_for_approval(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalPresentation>;

    /// Record an administrator's approval decision
    fn approve_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
    ) -> ImprovementProposalResult<ApprovalRecord>;

    /// Record an administrator's rejection decision
    fn reject_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
        reason: &str,
    ) -> ImprovementProposalResult<ApprovalRecord>;

    /// Get the current approval status of a proposal
    fn get_approval_status(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalStatus>;

    /// Get the approval history for a proposal
    fn get_approval_history(&self, proposal_id: &str) -> ImprovementProposalResult<Vec<ApprovalRecord>>;

    /// List all pending proposals awaiting approval
    fn list_pending_proposals(&self) -> ImprovementProposalResult<Vec<ImprovementProposal>>;
}

/// Default implementation of ApprovalWorkflow
pub struct DefaultApprovalWorkflow {
    /// In-memory storage of proposals
    proposals: Arc<RwLock<HashMap<String, ImprovementProposal>>>,

    /// In-memory storage of approval records
    approval_records: Arc<RwLock<HashMap<String, Vec<ApprovalRecord>>>>,
}

impl DefaultApprovalWorkflow {
    /// Create a new default approval workflow
    pub fn new() -> Self {
        Self {
            proposals: Arc::new(RwLock::new(HashMap::new())),
            approval_records: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Add a proposal to the workflow (for testing/initialization)
    pub fn add_proposal(&self, proposal: ImprovementProposal) -> ImprovementProposalResult<()> {
        let mut proposals = self
            .proposals
            .write()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;
        proposals.insert(proposal.id.clone(), proposal);
        Ok(())
    }

    /// Update a proposal's status
    fn update_proposal_status(
        &self,
        proposal_id: &str,
        new_status: ProposalStatus,
    ) -> ImprovementProposalResult<()> {
        let mut proposals = self
            .proposals
            .write()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        let proposal = proposals
            .get_mut(proposal_id)
            .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))?;

        // Validate state transition
        if !new_status.is_valid_transition_from(proposal.status) {
            return Err(ImprovementProposalError::invalid_state_transition(format!(
                "Cannot transition from {} to {}",
                proposal.status, new_status
            )));
        }

        proposal.status = new_status;
        Ok(())
    }
}

impl Default for DefaultApprovalWorkflow {
    fn default() -> Self {
        Self::new()
    }
}

impl ApprovalWorkflow for DefaultApprovalWorkflow {
    fn present_for_approval(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalPresentation> {
        let proposals = self
            .proposals
            .read()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        let proposal = proposals
            .get(proposal_id)
            .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))?
            .clone();

        // Only pending proposals can be presented
        if proposal.status != ProposalStatus::Pending {
            return Err(ImprovementProposalError::workflow_error(format!(
                "Proposal {} is not pending (status: {})",
                proposal_id, proposal.status
            )));
        }

        Ok(ProposalPresentation::new(proposal))
    }

    fn approve_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
    ) -> ImprovementProposalResult<ApprovalRecord> {
        // Validate inputs
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::workflow_error(
                "Proposal ID cannot be empty",
            ));
        }

        if approver_id.is_empty() {
            return Err(ImprovementProposalError::unauthorized(
                "Approver ID cannot be empty",
            ));
        }

        // Validate proposal exists and is pending
        {
            let proposals = self
                .proposals
                .read()
                .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

            let proposal = proposals
                .get(proposal_id)
                .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))?;

            if proposal.status != ProposalStatus::Pending {
                return Err(ImprovementProposalError::invalid_state_transition(format!(
                    "Cannot approve proposal {} in {} state (only Pending proposals can be approved)",
                    proposal_id, proposal.status
                )));
            }
        }

        // Create approval record
        let approval_record = ApprovalRecord::new(
            proposal_id.to_string(),
            approver_id.to_string(),
            ApprovalDecision::Approved,
            None,
        );

        // Store approval record with error recovery
        {
            let mut records = self.approval_records.write().map_err(|e| {
                ImprovementProposalError::workflow_error(format!(
                    "Failed to store approval record: {}",
                    e
                ))
            })?;
            records
                .entry(proposal_id.to_string())
                .or_insert_with(Vec::new)
                .push(approval_record.clone());
        }

        // Update proposal status
        self.update_proposal_status(proposal_id, ProposalStatus::Approved)?;

        Ok(approval_record)
    }

    fn reject_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
        reason: &str,
    ) -> ImprovementProposalResult<ApprovalRecord> {
        // Validate inputs
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::workflow_error(
                "Proposal ID cannot be empty",
            ));
        }

        if approver_id.is_empty() {
            return Err(ImprovementProposalError::unauthorized(
                "Approver ID cannot be empty",
            ));
        }

        if reason.is_empty() {
            return Err(ImprovementProposalError::workflow_error(
                "Rejection reason cannot be empty",
            ));
        }

        // Validate proposal exists and is pending
        {
            let proposals = self
                .proposals
                .read()
                .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

            let proposal = proposals
                .get(proposal_id)
                .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))?;

            if proposal.status != ProposalStatus::Pending {
                return Err(ImprovementProposalError::invalid_state_transition(format!(
                    "Cannot reject proposal {} in {} state (only Pending proposals can be rejected)",
                    proposal_id, proposal.status
                )));
            }
        }

        // Create rejection record
        let rejection_record = ApprovalRecord::new(
            proposal_id.to_string(),
            approver_id.to_string(),
            ApprovalDecision::Rejected,
            Some(reason.to_string()),
        );

        // Store rejection record with error recovery
        {
            let mut records = self.approval_records.write().map_err(|e| {
                ImprovementProposalError::workflow_error(format!(
                    "Failed to store rejection record: {}",
                    e
                ))
            })?;
            records
                .entry(proposal_id.to_string())
                .or_insert_with(Vec::new)
                .push(rejection_record.clone());
        }

        // Update proposal status
        self.update_proposal_status(proposal_id, ProposalStatus::Rejected)?;

        Ok(rejection_record)
    }

    fn get_approval_status(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalStatus> {
        let proposals = self
            .proposals
            .read()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        let proposal = proposals
            .get(proposal_id)
            .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))?;

        Ok(proposal.status)
    }

    fn get_approval_history(&self, proposal_id: &str) -> ImprovementProposalResult<Vec<ApprovalRecord>> {
        let records = self
            .approval_records
            .read()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        Ok(records
            .get(proposal_id)
            .cloned()
            .unwrap_or_default())
    }

    fn list_pending_proposals(&self) -> ImprovementProposalResult<Vec<ImprovementProposal>> {
        let proposals = self
            .proposals
            .read()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        let pending: Vec<ImprovementProposal> = proposals
            .values()
            .filter(|p| p.status == ProposalStatus::Pending)
            .cloned()
            .collect();

        Ok(pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::ResourceType;
    use chrono::Utc;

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
    fn test_present_for_approval() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal = create_test_proposal("prop-1");
        workflow.add_proposal(proposal).unwrap();

        let presentation = workflow.present_for_approval("prop-1").unwrap();
        assert_eq!(presentation.proposal.id, "prop-1");
        assert_eq!(presentation.proposal.status, ProposalStatus::Pending);
    }

    #[test]
    fn test_present_for_approval_not_found() {
        let workflow = DefaultApprovalWorkflow::new();
        let result = workflow.present_for_approval("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_approve_proposal() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal = create_test_proposal("prop-1");
        workflow.add_proposal(proposal).unwrap();

        let record = workflow.approve_proposal("prop-1", "admin-1").unwrap();
        assert_eq!(record.proposal_id, "prop-1");
        assert_eq!(record.approver_id, "admin-1");
        assert_eq!(record.decision, ApprovalDecision::Approved);
        assert!(record.rejection_reason.is_none());

        // Verify status changed
        let status = workflow.get_approval_status("prop-1").unwrap();
        assert_eq!(status, ProposalStatus::Approved);
    }

    #[test]
    fn test_reject_proposal() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal = create_test_proposal("prop-1");
        workflow.add_proposal(proposal).unwrap();

        let record = workflow
            .reject_proposal("prop-1", "admin-1", "Not applicable")
            .unwrap();
        assert_eq!(record.proposal_id, "prop-1");
        assert_eq!(record.approver_id, "admin-1");
        assert_eq!(record.decision, ApprovalDecision::Rejected);
        assert_eq!(record.rejection_reason, Some("Not applicable".to_string()));

        // Verify status changed
        let status = workflow.get_approval_status("prop-1").unwrap();
        assert_eq!(status, ProposalStatus::Rejected);
    }

    #[test]
    fn test_cannot_approve_non_pending() {
        let workflow = DefaultApprovalWorkflow::new();
        let mut proposal = create_test_proposal("prop-1");
        proposal.status = ProposalStatus::Approved;
        workflow.add_proposal(proposal).unwrap();

        let result = workflow.approve_proposal("prop-1", "admin-1");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_approval_history() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal = create_test_proposal("prop-1");
        workflow.add_proposal(proposal).unwrap();

        workflow.approve_proposal("prop-1", "admin-1").unwrap();

        let history = workflow.get_approval_history("prop-1").unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].decision, ApprovalDecision::Approved);
    }

    #[test]
    fn test_list_pending_proposals() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal1 = create_test_proposal("prop-1");
        let mut proposal2 = create_test_proposal("prop-2");
        proposal2.status = ProposalStatus::Approved;

        workflow.add_proposal(proposal1).unwrap();
        workflow.add_proposal(proposal2).unwrap();

        let pending = workflow.list_pending_proposals().unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, "prop-1");
    }

    #[test]
    fn test_approval_record_timestamp() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal = create_test_proposal("prop-1");
        workflow.add_proposal(proposal).unwrap();

        let before = Utc::now();
        let record = workflow.approve_proposal("prop-1", "admin-1").unwrap();
        let after = Utc::now();

        assert!(record.timestamp >= before);
        assert!(record.timestamp <= after);
    }

    #[test]
    fn test_approve_proposal_empty_proposal_id() {
        let workflow = DefaultApprovalWorkflow::new();
        let result = workflow.approve_proposal("", "admin-1");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Proposal ID cannot be empty"));
    }

    #[test]
    fn test_approve_proposal_empty_approver_id() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal = create_test_proposal("prop-1");
        workflow.add_proposal(proposal).unwrap();

        let result = workflow.approve_proposal("prop-1", "");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Approver ID cannot be empty"));
    }

    #[test]
    fn test_approve_proposal_invalid_state_transition() {
        let workflow = DefaultApprovalWorkflow::new();
        let mut proposal = create_test_proposal("prop-1");
        proposal.status = ProposalStatus::Rejected;
        workflow.add_proposal(proposal).unwrap();

        let result = workflow.approve_proposal("prop-1", "admin-1");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Cannot approve proposal"));
    }

    #[test]
    fn test_reject_proposal_empty_reason() {
        let workflow = DefaultApprovalWorkflow::new();
        let proposal = create_test_proposal("prop-1");
        workflow.add_proposal(proposal).unwrap();

        let result = workflow.reject_proposal("prop-1", "admin-1", "");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Rejection reason cannot be empty"));
    }

    #[test]
    fn test_reject_proposal_invalid_state_transition() {
        let workflow = DefaultApprovalWorkflow::new();
        let mut proposal = create_test_proposal("prop-1");
        proposal.status = ProposalStatus::Approved;
        workflow.add_proposal(proposal).unwrap();

        let result = workflow.reject_proposal("prop-1", "admin-1", "Not ready");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Cannot reject proposal"));
    }

    #[test]
    fn test_present_for_approval_non_pending() {
        let workflow = DefaultApprovalWorkflow::new();
        let mut proposal = create_test_proposal("prop-1");
        proposal.status = ProposalStatus::Approved;
        workflow.add_proposal(proposal).unwrap();

        let result = workflow.present_for_approval("prop-1");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not pending"));
    }
}
