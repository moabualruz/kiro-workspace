#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checkpoint_creation() {
        let checkpoint = Checkpoint::new(
            "cp1".to_string(),
            "Project Creation Approval".to_string(),
            CheckpointType::Approval,
            CheckpointTrigger::Action("create_project".to_string()),
        )
        .with_approver(ApproverRequirement::new("Architect".to_string(), 1))
        .with_timeout(Duration::hours(24));

        assert_eq!(checkpoint.id, "cp1");
        assert_eq!(checkpoint.required_approvers.len(), 1);
        assert!(checkpoint.blocking);
    }

    #[test]
    fn test_approval_request_creation() {
        let request = ApprovalRequest::new(
            "cp1".to_string(),
            "project-1".to_string(),
            "create_project".to_string(),
            "developer@example.com".to_string(),
            vec!["Architect".to_string()],
            Duration::hours(24),
        );

        assert_eq!(request.status, ApprovalStatus::Pending);
        assert_eq!(request.required_approvers.len(), 1);
        assert!(!request.is_expired());
    }

    #[test]
    fn test_approval_decision_recording() {
        let mut request = ApprovalRequest::new(
            "cp1".to_string(),
            "project-1".to_string(),
            "create_project".to_string(),
            "developer@example.com".to_string(),
            vec!["Architect".to_string()],
            Duration::hours(24),
        );

        let decision = ApprovalDecision::approve("Architect".to_string(), None);
        request.record_decision(decision).unwrap();

        assert_eq!(request.status, ApprovalStatus::Approved);
        assert!(request.all_approved());
    }

    #[test]
    fn test_approval_rejection() {
        let mut request = ApprovalRequest::new(
            "cp1".to_string(),
            "project-1".to_string(),
            "create_project".to_string(),
            "developer@example.com".to_string(),
            vec!["Architect".to_string()],
            Duration::hours(24),
        );

        let decision = ApprovalDecision::reject(
            "Architect".to_string(),
            "Needs more clarification".to_string(),
        );
        request.record_decision(decision).unwrap();

        assert_eq!(request.status, ApprovalStatus::Rejected);
        assert!(request.is_rejected());
    }

    #[test]
    fn test_multi_approver_approval() {
        let mut request = ApprovalRequest::new(
            "cp1".to_string(),
            "project-1".to_string(),
            "create_project".to_string(),
            "developer@example.com".to_string(),
            vec!["Architect".to_string(), "Developer".to_string()],
            Duration::hours(24),
        );

        // First approver approves
        let decision1 = ApprovalDecision::approve("Architect".to_string(), None);
        request.record_decision(decision1).unwrap();
        assert_eq!(request.status, ApprovalStatus::Pending);

        // Second approver approves
        let decision2 = ApprovalDecision::approve("Developer".to_string(), None);
        request.record_decision(decision2).unwrap();
        assert_eq!(request.status, ApprovalStatus::Approved);
    }

    #[test]
    fn test_approval_pipeline() {
        let mut pipeline = ApprovalPipeline::new();

        let checkpoint = Checkpoint::new(
            "cp1".to_string(),
            "Project Creation".to_string(),
            CheckpointType::Approval,
            CheckpointTrigger::Action("create_project".to_string()),
        )
        .with_approver(ApproverRequirement::new("Architect".to_string(), 1));

        pipeline.register_checkpoint(checkpoint).unwrap();

        let request = pipeline
            .create_approval_request(
                "cp1".to_string(),
                "project-1".to_string(),
                "create_project".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        assert_eq!(request.status, ApprovalStatus::Pending);
        assert_eq!(pipeline.get_pending_requests().len(), 1);
    }

    #[test]
    fn test_pending_approvers() {
        let request = ApprovalRequest::new(
            "cp1".to_string(),
            "project-1".to_string(),
            "create_project".to_string(),
            "developer@example.com".to_string(),
            vec![
                "Architect".to_string(),
                "Developer".to_string(),
                "Compliance".to_string(),
            ],
            Duration::hours(24),
        );

        assert_eq!(request.pending_approvers().len(), 3);
    }

    #[test]
    fn test_conditional_approval() {
        let decision = ApprovalDecision::approve_with_conditions(
            "Architect".to_string(),
            vec![
                "Add security review".to_string(),
                "Add performance testing".to_string(),
            ],
            Some("Approved with conditions".to_string()),
        );

        assert!(decision.approved);
        assert_eq!(decision.conditions.len(), 2);
    }
}

