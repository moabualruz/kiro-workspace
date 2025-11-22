#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disagreement_creation() {
        let disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        assert_eq!(
            disagreement.disagreement_type,
            DisagreementType::WorkspaceRuleViolation
        );
        assert!(!disagreement.is_resolved());
    }

    #[test]
    fn test_disagreement_resolution() {
        let mut disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        disagreement.resolve("Resolved".to_string());

        assert!(disagreement.is_resolved());
        assert_eq!(disagreement.resolution, Some("Resolved".to_string()));
    }

    #[test]
    fn test_disagreement_resolver() {
        let mut disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        let resolved = DisagreementResolver::resolve(&mut disagreement);

        assert!(resolved);
        assert_eq!(disagreement.authority, Authority::Automation);
        assert!(disagreement.is_resolved());
    }

    #[test]
    fn test_approval_request_creation() {
        let request = DisagreementApprovalRequest::new(
            "disagreement-1".to_string(),
            "Test approval".to_string(),
            "Option A".to_string(),
            "Option B".to_string(),
            "Option A recommended".to_string(),
            vec!["developer@example.com".to_string()],
        );

        assert!(!request.all_approved);
        assert_eq!(request.pending_approvers().len(), 1);
    }

    #[test]
    fn test_approval_request_approval() {
        let mut request = DisagreementApprovalRequest::new(
            "disagreement-1".to_string(),
            "Test approval".to_string(),
            "Option A".to_string(),
            "Option B".to_string(),
            "Option A recommended".to_string(),
            vec!["developer@example.com".to_string()],
        );

        request.approve("developer@example.com".to_string(), None);

        assert!(request.all_approved);
        assert!(request.is_resolved());
    }

    #[test]
    fn test_approval_request_rejection() {
        let mut request = DisagreementApprovalRequest::new(
            "disagreement-1".to_string(),
            "Test approval".to_string(),
            "Option A".to_string(),
            "Option B".to_string(),
            "Option A recommended".to_string(),
            vec!["developer@example.com".to_string()],
        );

        request.reject(
            "developer@example.com".to_string(),
            "Not approved".to_string(),
        );

        assert!(!request.all_approved);
        assert!(request.is_resolved());
    }

    #[test]
    fn test_disagreement_logger() {
        let disagreement = Disagreement::new(
            DisagreementType::WorkspaceRuleViolation,
            WorkflowPhase::Analysis,
            "Test disagreement".to_string(),
            "AI position".to_string(),
            "Automation position".to_string(),
        );

        let log = DisagreementLogger::log(&disagreement);
        assert!(log.contains("Disagreement"));
        assert!(log.contains("WorkspaceRuleViolation"));
    }

    #[test]
    fn test_authority_ordering() {
        assert!(Authority::Automation > Authority::AI);
        assert!(Authority::AI > Authority::Human);
        assert!(Authority::Human > Authority::Unresolvable);
    }
}

