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

