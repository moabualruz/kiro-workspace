#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_validate_complete_proposal() {
        let proposal = ImprovementProposal::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            crate::learning::improvement_proposals::ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        );

        assert!(ProposalValidator::validate_proposal(&proposal).is_ok());
    }

    #[test]
    fn test_validate_proposal_invalid_confidence() {
        let proposal = ImprovementProposal::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            crate::learning::improvement_proposals::ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            1.5, // Invalid: > 1.0
            5,
            "system".to_string(),
        );

        assert!(ProposalValidator::validate_proposal(&proposal).is_err());
    }

    #[test]
    fn test_validate_approval_record_approved() {
        let record = ApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            crate::learning::improvement_proposals::ApprovalDecision::Approved,
            None,
        );

        assert!(ApprovalRecordValidator::validate_approval_record(&record).is_ok());
    }

    #[test]
    fn test_validate_approval_record_rejected_without_reason() {
        let record = ApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            crate::learning::improvement_proposals::ApprovalDecision::Rejected,
            None,
        );

        assert!(ApprovalRecordValidator::validate_approval_record(&record).is_err());
    }

    #[test]
    fn test_validate_audit_log_entry() {
        let details = serde_json::json!({
            "proposal_id": "prop-1",
            "status": "approved"
        });

        let entry = AuditLogEntry::new(
            "audit-1".to_string(),
            "prop-1".to_string(),
            crate::learning::improvement_proposals::AuditEventType::ProposalApproved,
            "admin-1".to_string(),
            details,
        );

        assert!(AuditLogValidator::validate_audit_log_entry(&entry).is_ok());
    }

    #[test]
    fn test_validate_status_consistency_pending() {
        let proposal = ImprovementProposal::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            crate::learning::improvement_proposals::ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        );

        assert!(StatusConsistencyValidator::validate_status_consistency(&proposal).is_ok());
    }

    #[test]
    fn test_validate_transition_pending_to_approved() {
        let result = StatusConsistencyValidator::validate_transition(
            crate::learning::improvement_proposals::ProposalStatus::Pending,
            crate::learning::improvement_proposals::ProposalStatus::Approved,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_transition_invalid() {
        let result = StatusConsistencyValidator::validate_transition(
            crate::learning::improvement_proposals::ProposalStatus::Rejected,
            crate::learning::improvement_proposals::ProposalStatus::Approved,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_status_matches_history_rejected() {
        let mut proposal = ImprovementProposal::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            crate::learning::improvement_proposals::ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        );
        proposal.status = crate::learning::improvement_proposals::ProposalStatus::Rejected;

        let rejection_record = ApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            crate::learning::improvement_proposals::ApprovalDecision::Rejected,
            Some("Not applicable".to_string()),
        );

        let result = StatusConsistencyValidator::validate_status_matches_history(
            &proposal,
            &[rejection_record],
            &[],
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_status_matches_history_rejected_without_record() {
        let mut proposal = ImprovementProposal::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            crate::learning::improvement_proposals::ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        );
        proposal.status = crate::learning::improvement_proposals::ProposalStatus::Rejected;

        let result = StatusConsistencyValidator::validate_status_matches_history(&proposal, &[], &[]);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_status_matches_history_applied() {
        let mut proposal = ImprovementProposal::new(
            "prop-1".to_string(),
            "pattern-1".to_string(),
            "Add error handling".to_string(),
            "Pattern shows missing error handling".to_string(),
            "boilerplates/rust-axum".to_string(),
            crate::learning::improvement_proposals::ResourceType::Boilerplate,
            "Add try-catch blocks".to_string(),
            "Improved error handling in generated code".to_string(),
            0.85,
            5,
            "system".to_string(),
        );
        proposal.status = crate::learning::improvement_proposals::ProposalStatus::Applied;

        let approval_record = ApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            crate::learning::improvement_proposals::ApprovalDecision::Approved,
            None,
        );

        let details = serde_json::json!({
            "proposal_id": "prop-1",
            "target_resource": "boilerplates/rust-axum"
        });

        let audit_entry = AuditLogEntry::new(
            "audit-1".to_string(),
            "prop-1".to_string(),
            crate::learning::improvement_proposals::AuditEventType::ImprovementApplied,
            "system".to_string(),
            details,
        );

        let result = StatusConsistencyValidator::validate_status_matches_history(
            &proposal,
            &[approval_record],
            &[audit_entry],
        );
        assert!(result.is_ok());
    }
}

