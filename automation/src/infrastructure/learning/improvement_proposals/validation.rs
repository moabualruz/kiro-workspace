//! Validation for Improvement Proposals

use crate::infrastructure::learning::improvement_proposals::{
    ApprovalRecord, AuditLogEntry, ImprovementProposal, ImprovementProposalError,
    ImprovementProposalResult,
};

/// Validator for improvement proposals
pub struct ProposalValidator;

impl ProposalValidator {
    /// Validate an improvement proposal
    pub fn validate_proposal(proposal: &ImprovementProposal) -> ImprovementProposalResult<()> {
        // Check completeness
        if !proposal.is_complete() {
            return Err(ImprovementProposalError::validation_error(
                "Proposal is incomplete: missing required fields",
            ));
        }

        // Validate confidence score
        if proposal.pattern_confidence < 0.0 || proposal.pattern_confidence > 1.0 {
            return Err(ImprovementProposalError::validation_error(
                "Pattern confidence must be between 0.0 and 1.0",
            ));
        }

        // Validate frequency
        if proposal.pattern_frequency == 0 {
            return Err(ImprovementProposalError::validation_error(
                "Pattern frequency must be greater than 0",
            ));
        }

        // Validate description length
        if proposal.description.is_empty() || proposal.description.len() > 1000 {
            return Err(ImprovementProposalError::validation_error(
                "Description must be between 1 and 1000 characters",
            ));
        }

        // Validate rationale length
        if proposal.rationale.is_empty() || proposal.rationale.len() > 5000 {
            return Err(ImprovementProposalError::validation_error(
                "Rationale must be between 1 and 5000 characters",
            ));
        }

        // Validate affected resource path
        if proposal.affected_resource.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Affected resource path cannot be empty",
            ));
        }

        // Validate proposed changes
        if proposal.proposed_changes.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Proposed changes cannot be empty",
            ));
        }

        // Validate expected impact
        if proposal.expected_impact.is_empty() || proposal.expected_impact.len() > 2000 {
            return Err(ImprovementProposalError::validation_error(
                "Expected impact must be between 1 and 2000 characters",
            ));
        }

        Ok(())
    }
}

/// Validator for approval records
pub struct ApprovalRecordValidator;

impl ApprovalRecordValidator {
    /// Validate an approval record
    pub fn validate_approval_record(record: &ApprovalRecord) -> ImprovementProposalResult<()> {
        // Validate proposal ID
        if record.proposal_id.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Proposal ID cannot be empty",
            ));
        }

        // Validate approver ID
        if record.approver_id.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Approver ID cannot be empty",
            ));
        }

        // Validate rejection reason if rejected
        if record.decision
            == crate::infrastructure::learning::improvement_proposals::ApprovalDecision::Rejected
        {
            if record.rejection_reason.is_none()
                || record.rejection_reason.as_ref().unwrap().is_empty()
            {
                return Err(ImprovementProposalError::validation_error(
                    "Rejection reason is required when rejecting a proposal",
                ));
            }

            let reason = record.rejection_reason.as_ref().unwrap();
            if reason.len() > 1000 {
                return Err(ImprovementProposalError::validation_error(
                    "Rejection reason must not exceed 1000 characters",
                ));
            }
        }

        Ok(())
    }
}

/// Validator for audit log entries
pub struct AuditLogValidator;

impl AuditLogValidator {
    /// Validate an audit log entry
    pub fn validate_audit_log_entry(entry: &AuditLogEntry) -> ImprovementProposalResult<()> {
        // Validate ID
        if entry.id.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Audit log ID cannot be empty",
            ));
        }

        // Validate proposal ID
        if entry.proposal_id.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Proposal ID cannot be empty",
            ));
        }

        // Validate actor ID
        if entry.actor_id.is_empty() {
            return Err(ImprovementProposalError::validation_error(
                "Actor ID cannot be empty",
            ));
        }

        // Validate immutability flag
        if !entry.immutable {
            return Err(ImprovementProposalError::validation_error(
                "Audit log entries must be immutable",
            ));
        }

        Ok(())
    }
}

/// Validator for proposal status consistency
pub struct StatusConsistencyValidator;

impl StatusConsistencyValidator {
    /// Validate that a proposal's status is consistent
    pub fn validate_status_consistency(
        proposal: &ImprovementProposal,
    ) -> ImprovementProposalResult<()> {
        // All proposals must have a valid status
        match proposal.status {
            crate::infrastructure::learning::improvement_proposals::ProposalStatus::Pending
            | crate::infrastructure::learning::improvement_proposals::ProposalStatus::Approved
            | crate::infrastructure::learning::improvement_proposals::ProposalStatus::Rejected
            | crate::infrastructure::learning::improvement_proposals::ProposalStatus::Applied
            | crate::infrastructure::learning::improvement_proposals::ProposalStatus::Failed => {
                Ok(())
            },
        }
    }

    /// Validate that a status transition is valid
    pub fn validate_transition(
        from_status: crate::infrastructure::learning::improvement_proposals::ProposalStatus,
        to_status: crate::infrastructure::learning::improvement_proposals::ProposalStatus,
    ) -> ImprovementProposalResult<()> {
        if !to_status.is_valid_transition_from(from_status) {
            return Err(ImprovementProposalError::invalid_state_transition(format!(
                "Cannot transition from {} to {}",
                from_status, to_status
            )));
        }
        Ok(())
    }

    /// Validate that a proposal's status matches its expected state
    /// based on its approval and application history
    pub fn validate_status_matches_history(
        proposal: &ImprovementProposal,
        approval_records: &[ApprovalRecord],
        audit_entries: &[AuditLogEntry],
    ) -> ImprovementProposalResult<()> {
        // If proposal is rejected, there should be a rejection record
        if proposal.status
            == crate::infrastructure::learning::improvement_proposals::ProposalStatus::Rejected
        {
            let has_rejection = approval_records.iter().any(|r| {
                r.proposal_id == proposal.id
                    && r.decision == crate::infrastructure::learning::improvement_proposals::ApprovalDecision::Rejected
            });

            if !has_rejection {
                return Err(ImprovementProposalError::validation_error(
                    "Rejected proposal must have a rejection record",
                ));
            }
        }

        // If proposal is approved, there should be an approval record
        if proposal.status
            == crate::infrastructure::learning::improvement_proposals::ProposalStatus::Approved
            || proposal.status
                == crate::infrastructure::learning::improvement_proposals::ProposalStatus::Applied
            || proposal.status
                == crate::infrastructure::learning::improvement_proposals::ProposalStatus::Failed
        {
            let has_approval = approval_records.iter().any(|r| {
                r.proposal_id == proposal.id
                    && r.decision == crate::infrastructure::learning::improvement_proposals::ApprovalDecision::Approved
            });

            if !has_approval {
                return Err(ImprovementProposalError::validation_error(
                    "Approved/Applied/Failed proposal must have an approval record",
                ));
            }
        }

        // If proposal is applied, there should be an application audit entry
        if proposal.status
            == crate::infrastructure::learning::improvement_proposals::ProposalStatus::Applied
        {
            let has_application = audit_entries.iter().any(|e| {
                e.proposal_id == proposal.id
                    && e.event_type == crate::infrastructure::learning::improvement_proposals::AuditEventType::ImprovementApplied
            });

            if !has_application {
                return Err(ImprovementProposalError::validation_error(
                    "Applied proposal must have an application audit entry",
                ));
            }
        }

        Ok(())
    }
}
