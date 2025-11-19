//! Proposal Status Management Component
//!
//! Manages proposal status transitions and enforces consistency rules.
//! Ensures proposals follow valid state paths and prevents invalid transitions.

use crate::learning::improvement_proposals::{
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::ResourceType;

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
    fn test_register_proposal() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");

        manager.register_proposal(&proposal).unwrap();

        let status = manager.get_status("prop-1").unwrap();
        assert_eq!(status, ProposalStatus::Pending);
    }

    #[test]
    fn test_transition_pending_to_approved() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        manager
            .transition_status("prop-1", ProposalStatus::Approved)
            .unwrap();

        let status = manager.get_status("prop-1").unwrap();
        assert_eq!(status, ProposalStatus::Approved);
    }

    #[test]
    fn test_transition_pending_to_rejected() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        manager
            .transition_status("prop-1", ProposalStatus::Rejected)
            .unwrap();

        let status = manager.get_status("prop-1").unwrap();
        assert_eq!(status, ProposalStatus::Rejected);
    }

    #[test]
    fn test_transition_approved_to_applied() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        manager
            .transition_status("prop-1", ProposalStatus::Approved)
            .unwrap();
        manager
            .transition_status("prop-1", ProposalStatus::Applied)
            .unwrap();

        let status = manager.get_status("prop-1").unwrap();
        assert_eq!(status, ProposalStatus::Applied);
    }

    #[test]
    fn test_transition_approved_to_failed() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        manager
            .transition_status("prop-1", ProposalStatus::Approved)
            .unwrap();
        manager
            .transition_status("prop-1", ProposalStatus::Failed)
            .unwrap();

        let status = manager.get_status("prop-1").unwrap();
        assert_eq!(status, ProposalStatus::Failed);
    }

    #[test]
    fn test_invalid_transition_pending_to_applied() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        let result = manager.transition_status("prop-1", ProposalStatus::Applied);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_transition_rejected_to_approved() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        manager
            .transition_status("prop-1", ProposalStatus::Rejected)
            .unwrap();

        let result = manager.transition_status("prop-1", ProposalStatus::Approved);
        assert!(result.is_err());
    }

    #[test]
    fn test_is_valid_transition() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        assert!(manager
            .is_valid_transition("prop-1", ProposalStatus::Approved)
            .unwrap());
        assert!(manager
            .is_valid_transition("prop-1", ProposalStatus::Rejected)
            .unwrap());
        assert!(!manager
            .is_valid_transition("prop-1", ProposalStatus::Applied)
            .unwrap());
    }

    #[test]
    fn test_get_status_history() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        manager
            .transition_status("prop-1", ProposalStatus::Approved)
            .unwrap();
        manager
            .transition_status("prop-1", ProposalStatus::Applied)
            .unwrap();

        let history = manager.get_status_history("prop-1").unwrap();
        assert_eq!(history.len(), 3); // Creation + Approved + Applied
        assert_eq!(history[0].to_status, ProposalStatus::Pending);
        assert_eq!(history[1].from_status, ProposalStatus::Pending);
        assert_eq!(history[1].to_status, ProposalStatus::Approved);
        assert_eq!(history[2].from_status, ProposalStatus::Approved);
        assert_eq!(history[2].to_status, ProposalStatus::Applied);
    }

    #[test]
    fn test_proposal_not_found() {
        let manager = DefaultStatusManager::new();

        let result = manager.get_status("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_multiple_proposals() {
        let manager = DefaultStatusManager::new();
        let proposal1 = create_test_proposal("prop-1");
        let proposal2 = create_test_proposal("prop-2");

        manager.register_proposal(&proposal1).unwrap();
        manager.register_proposal(&proposal2).unwrap();

        manager
            .transition_status("prop-1", ProposalStatus::Approved)
            .unwrap();
        manager
            .transition_status("prop-2", ProposalStatus::Rejected)
            .unwrap();

        assert_eq!(manager.get_status("prop-1").unwrap(), ProposalStatus::Approved);
        assert_eq!(manager.get_status("prop-2").unwrap(), ProposalStatus::Rejected);
    }

    #[test]
    fn test_same_status_transition() {
        let manager = DefaultStatusManager::new();
        let proposal = create_test_proposal("prop-1");
        manager.register_proposal(&proposal).unwrap();

        // Transitioning to the same status should be allowed (no-op)
        let result = manager.transition_status("prop-1", ProposalStatus::Pending);
        assert!(result.is_ok());
    }
}
