#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proposal_creation() {
        let proposal = ImprovementProposal::new(
            "prop-1".to_string(),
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
        );

        assert_eq!(proposal.id, "prop-1");
        assert_eq!(proposal.status, ProposalStatus::Pending);
        assert!(proposal.is_complete());
    }

    #[test]
    fn test_proposal_status_transitions() {
        assert!(ProposalStatus::Approved.is_valid_transition_from(ProposalStatus::Pending));
        assert!(ProposalStatus::Rejected.is_valid_transition_from(ProposalStatus::Pending));
        assert!(ProposalStatus::Applied.is_valid_transition_from(ProposalStatus::Approved));
        assert!(ProposalStatus::Failed.is_valid_transition_from(ProposalStatus::Approved));

        // Invalid transitions
        assert!(!ProposalStatus::Pending.is_valid_transition_from(ProposalStatus::Applied));
        assert!(!ProposalStatus::Approved.is_valid_transition_from(ProposalStatus::Rejected));
    }

    #[test]
    fn test_approval_record_creation() {
        let record = ApprovalRecord::new(
            "prop-1".to_string(),
            "admin-1".to_string(),
            ApprovalDecision::Approved,
            None,
        );

        assert_eq!(record.proposal_id, "prop-1");
        assert_eq!(record.approver_id, "admin-1");
        assert_eq!(record.decision, ApprovalDecision::Approved);
        assert!(record.rejection_reason.is_none());
    }

    #[test]
    fn test_audit_log_entry_creation() {
        let details = serde_json::json!({
            "proposal_id": "prop-1",
            "status": "approved"
        });

        let entry = AuditLogEntry::new(
            "audit-1".to_string(),
            "prop-1".to_string(),
            AuditEventType::ProposalApproved,
            "admin-1".to_string(),
            details,
        );

        assert_eq!(entry.id, "audit-1");
        assert_eq!(entry.event_type, AuditEventType::ProposalApproved);
        assert!(entry.immutable);
    }
}

