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

