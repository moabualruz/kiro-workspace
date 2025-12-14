#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approval_request_creation() {
        let request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test template".to_string(),
            "Test description".to_string(),
            0.5,
            0.3,
            vec![ApprovalRole::Developer],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        assert_eq!(request.request_id, "req-1");
        assert_eq!(request.status, LearningApprovalStatus::Pending);
        assert_eq!(request.decisions.len(), 0);
    }

    #[test]
    fn test_approval_decision_record() {
        let record = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Looks good".to_string(),
            Some("Approved".to_string()),
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert_eq!(record.decision, ApprovalDecision::Approve);
        assert_eq!(record.approver_role, ApprovalRole::Developer);
    }

    #[test]
    fn test_approval_manager_creation() {
        let manager = LearningApprovalManager::new();
        assert_eq!(manager.requests.len(), 0);
    }

    #[test]
    fn test_create_template_approval_request() {
        let mut manager = LearningApprovalManager::new();
        let result = manager.create_template_approval_request(
            "template-1".to_string(),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert!(result.is_ok());
        let request_id = result.unwrap();
        assert!(manager.get_request(&request_id).is_ok());
    }

    #[test]
    fn test_approval_completion() {
        let mut request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            vec![ApprovalRole::Developer],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        assert!(!request.is_approval_complete());

        let decision = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = request.add_decision(decision);
        assert!(request.is_approval_complete());
        assert_eq!(request.status, LearningApprovalStatus::Approved);
    }

    #[test]
    fn test_approval_rejection() {
        let mut request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            vec![ApprovalRole::Developer],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        let decision = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Reject,
            "Not ready".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = request.add_decision(decision);
        assert!(request.is_approval_rejected());
        assert_eq!(request.status, LearningApprovalStatus::Rejected);
    }

    #[test]
    fn test_required_approvers_low_risk() {
        let manager = LearningApprovalManager::new();
        let approvers = manager.determine_required_approvers(0.2, 0.2);
        assert_eq!(approvers.len(), 1);
        assert!(approvers.contains(&ApprovalRole::Developer));
    }

    #[test]
    fn test_required_approvers_medium_risk() {
        let manager = LearningApprovalManager::new();
        let approvers = manager.determine_required_approvers(0.5, 0.5);
        assert!(approvers.contains(&ApprovalRole::Developer));
        assert!(approvers.contains(&ApprovalRole::Architect));
    }

    #[test]
    fn test_required_approvers_high_risk() {
        let manager = LearningApprovalManager::new();
        let approvers = manager.determine_required_approvers(0.8, 0.8);
        assert!(approvers.contains(&ApprovalRole::Developer));
        assert!(approvers.contains(&ApprovalRole::Architect));
        assert!(approvers.contains(&ApprovalRole::Administrator));
    }

    #[test]
    fn test_pending_approvers() {
        let mut request = LearningApprovalRequest::new(
            "req-1".to_string(),
            ProposalType::Template("template-1".to_string()),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.5,
            vec![
                ApprovalRole::Developer,
                ApprovalRole::Architect,
                ApprovalRole::Administrator,
            ],
            "2024-01-01T00:00:00Z".to_string(),
            None,
        );

        assert_eq!(request.get_pending_approvers().len(), 3);

        let decision = ApprovalDecisionRecord::new(
            "dec-1".to_string(),
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = request.add_decision(decision);
        assert_eq!(request.get_pending_approvers().len(), 2);
    }

    #[test]
    fn test_approval_statistics() {
        let mut manager = LearningApprovalManager::new();

        let _ = manager.create_template_approval_request(
            "template-1".to_string(),
            "Test".to_string(),
            "Description".to_string(),
            0.5,
            0.3,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let stats = manager.get_statistics();
        assert_eq!(stats.total, 1);
        assert_eq!(stats.pending, 1);
    }

    #[test]
    fn test_process_decision() {
        let mut manager = LearningApprovalManager::new();

        let request_id = manager
            .create_template_approval_request(
                "template-1".to_string(),
                "Test".to_string(),
                "Description".to_string(),
                0.5,
                0.3,
                "2024-01-01T00:00:00Z".to_string(),
            )
            .unwrap();

        let result = manager.process_decision(
            &request_id,
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Looks good".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::Pending);

        // Now add Architect approval to complete the approval
        let result = manager.process_decision(
            &request_id,
            ApprovalRole::Architect,
            "jane".to_string(),
            ApprovalDecision::Approve,
            "Looks good".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::Approved);
    }

    #[test]
    fn test_apply_proposal() {
        let mut manager = LearningApprovalManager::new();

        let request_id = manager
            .create_template_approval_request(
                "template-1".to_string(),
                "Test".to_string(),
                "Description".to_string(),
                0.5,
                0.3,
                "2024-01-01T00:00:00Z".to_string(),
            )
            .unwrap();

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Architect,
            "jane".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let result = manager.apply_proposal(&request_id);
        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::Applied);
    }

    #[test]
    fn test_rollback_proposal() {
        let mut manager = LearningApprovalManager::new();

        let request_id = manager
            .create_template_approval_request(
                "template-1".to_string(),
                "Test".to_string(),
                "Description".to_string(),
                0.5,
                0.3,
                "2024-01-01T00:00:00Z".to_string(),
            )
            .unwrap();

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Developer,
            "john".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = manager.process_decision(
            &request_id,
            ApprovalRole::Architect,
            "jane".to_string(),
            ApprovalDecision::Approve,
            "Approved".to_string(),
            None,
            "2024-01-01T00:00:00Z".to_string(),
        );

        let _ = manager.apply_proposal(&request_id);

        let result = manager.rollback_proposal(&request_id);
        assert!(result.is_ok());

        let request = manager.get_request(&request_id).unwrap();
        assert_eq!(request.status, LearningApprovalStatus::RolledBack);
    }
}

