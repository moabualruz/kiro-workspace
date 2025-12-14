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

