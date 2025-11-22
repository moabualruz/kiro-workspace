//! Proposal Status Management Component
//!
//! Manages proposal status transitions and enforces consistency rules.
//! Ensures proposals follow valid state paths and prevents invalid transitions.

use crate::infrastructure::learning::improvement_proposals::{
    ImprovementProposal, ImprovementProposalError, ImprovementProposalResult, ProposalStatus,
};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Trait for managing proposal status transitions
pub trait StatusManager: Send + Sync {
    /// Transition a proposal to a new status
    fn transition_status(
        &self,
        proposal_id: &str,
        new_status: ProposalStatus,
    ) -> ImprovementProposalResult<()>;

    /// Get the current status of a proposal
    fn get_status(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalStatus>;

    /// Check if a status transition is valid
    fn is_valid_transition(
        &self,
        proposal_id: &str,
        new_status: ProposalStatus,
    ) -> ImprovementProposalResult<bool>;

    /// Get the status history of a proposal
    fn get_status_history(&self, proposal_id: &str) -> ImprovementProposalResult<Vec<StatusTransition>>;

    /// Register a proposal for status tracking
    fn register_proposal(&self, proposal: &ImprovementProposal) -> ImprovementProposalResult<()>;
}

/// Record of a status transition
#[derive(Debug, Clone)]
pub struct StatusTransition {
    /// The proposal ID
    pub proposal_id: String,

    /// The previous status
    pub from_status: ProposalStatus,

    /// The new status
    pub to_status: ProposalStatus,

    /// Timestamp of the transition
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl StatusTransition {
    /// Create a new status transition record
    pub fn new(
        proposal_id: String,
        from_status: ProposalStatus,
        to_status: ProposalStatus,
    ) -> Self {
        Self {
            proposal_id,
            from_status,
            to_status,
            timestamp: chrono::Utc::now(),
        }
    }
}

/// Default implementation of StatusManager
pub struct DefaultStatusManager {
    /// Current status of each proposal
    statuses: Arc<RwLock<HashMap<String, ProposalStatus>>>,

    /// Status transition history for each proposal
    history: Arc<RwLock<HashMap<String, Vec<StatusTransition>>>>,
}

impl DefaultStatusManager {
    /// Create a new default status manager
    pub fn new() -> Self {
        Self {
            statuses: Arc::new(RwLock::new(HashMap::new())),
            history: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for DefaultStatusManager {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusManager for DefaultStatusManager {
    fn transition_status(
        &self,
        proposal_id: &str,
        new_status: ProposalStatus,
    ) -> ImprovementProposalResult<()> {
        // Get current status
        let current_status = {
            let statuses = self
                .statuses
                .read()
                .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

            statuses
                .get(proposal_id)
                .copied()
                .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))?
        };

        // Validate transition
        if !new_status.is_valid_transition_from(current_status) {
            return Err(ImprovementProposalError::invalid_state_transition(format!(
                "Cannot transition from {} to {}",
                current_status, new_status
            )));
        }

        // Update status
        {
            let mut statuses = self.statuses.write().map_err(|e| {
                ImprovementProposalError::workflow_error(format!("Lock error: {}", e))
            })?;
            statuses.insert(proposal_id.to_string(), new_status);
        }

        // Record transition in history
        {
            let mut history = self.history.write().map_err(|e| {
                ImprovementProposalError::workflow_error(format!("Lock error: {}", e))
            })?;

            let transition = StatusTransition::new(
                proposal_id.to_string(),
                current_status,
                new_status,
            );

            history
                .entry(proposal_id.to_string())
                .or_insert_with(Vec::new)
                .push(transition);
        }

        Ok(())
    }

    fn get_status(&self, proposal_id: &str) -> ImprovementProposalResult<ProposalStatus> {
        let statuses = self
            .statuses
            .read()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        statuses
            .get(proposal_id)
            .copied()
            .ok_or_else(|| ImprovementProposalError::proposal_not_found(proposal_id))
    }

    fn is_valid_transition(
        &self,
        proposal_id: &str,
        new_status: ProposalStatus,
    ) -> ImprovementProposalResult<bool> {
        let current_status = self.get_status(proposal_id)?;
        Ok(new_status.is_valid_transition_from(current_status))
    }

    fn get_status_history(&self, proposal_id: &str) -> ImprovementProposalResult<Vec<StatusTransition>> {
        let history = self
            .history
            .read()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        Ok(history
            .get(proposal_id)
            .cloned()
            .unwrap_or_default())
    }

    fn register_proposal(&self, proposal: &ImprovementProposal) -> ImprovementProposalResult<()> {
        let mut statuses = self
            .statuses
            .write()
            .map_err(|e| ImprovementProposalError::workflow_error(format!("Lock error: {}", e)))?;

        statuses.insert(proposal.id.clone(), proposal.status);

        // Initialize history with creation transition
        let mut history = self.history.write().map_err(|e| {
            ImprovementProposalError::workflow_error(format!("Lock error: {}", e))
        })?;

        let creation_transition = StatusTransition::new(
            proposal.id.clone(),
            ProposalStatus::Pending, // All proposals start as Pending
            proposal.status,
        );

        history
            .entry(proposal.id.clone())
            .or_insert_with(Vec::new)
            .push(creation_transition);

        Ok(())
    }
}

