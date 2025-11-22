#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collaboration_message() {
        let msg = CollaborationMessage::new(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        )
        .with_confidence(0.95)
        .with_payload("intent".to_string(), serde_json::json!("Add User entity"));

        assert_eq!(msg.message_type, MessageType::AnalysisComplete);
        assert_eq!(msg.confidence, Some(0.95));
        assert_eq!(
            msg.get_payload("intent"),
            Some(&serde_json::json!("Add User entity"))
        );
    }

    #[test]
    fn test_approval_gate() {
        let mut gate = ApprovalGate::new(
            WorkflowPhase::Refinement,
            WorkflowPhase::Generation,
            "Developer approval needed".to_string(),
            vec!["developer@example.com".to_string()],
        );

        assert!(!gate.all_approved);
        assert_eq!(gate.pending_approvers().len(), 1);

        gate.approve("developer@example.com".to_string(), None);

        assert!(gate.all_approved);
        assert_eq!(gate.pending_approvers().len(), 0);
        assert!(gate.is_resolved());
    }

    #[test]
    fn test_approval_gate_rejection() {
        let mut gate = ApprovalGate::new(
            WorkflowPhase::Refinement,
            WorkflowPhase::Generation,
            "Developer approval needed".to_string(),
            vec!["developer@example.com".to_string()],
        );

        gate.reject(
            "developer@example.com".to_string(),
            "Needs more clarification".to_string(),
        );

        assert!(!gate.all_approved);
        assert!(gate.is_resolved());
    }

    #[test]
    fn test_approval_gate_multiple_approvers() {
        let mut gate = ApprovalGate::new(
            WorkflowPhase::Generation,
            WorkflowPhase::Validation,
            "Multiple approvals needed".to_string(),
            vec![
                "architect@example.com".to_string(),
                "developer@example.com".to_string(),
            ],
        );

        gate.approve("architect@example.com".to_string(), None);
        assert!(!gate.all_approved);

        gate.approve("developer@example.com".to_string(), None);
        assert!(gate.all_approved);
    }
}

