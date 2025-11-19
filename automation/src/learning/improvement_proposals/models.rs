//! Core data models for Improvement Proposals

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Unique identifier for improvement proposals
pub type ProposalId = String;

/// Unique identifier for audit log entries
pub type AuditLogId = String;

/// Unique identifier for approvers
pub type ApproverId = String;

/// Improvement Proposal
///
/// Represents a recommendation to modify boilerplates, templates, or standards
/// based on extracted patterns.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImprovementProposal {
    /// Unique proposal ID
    pub id: ProposalId,

    /// Reference to extracted pattern
    pub pattern_id: String,

    /// Human-readable description of the proposed change
    pub description: String,

    /// Reasoning and evidence supporting the proposal
    pub rationale: String,

    /// Path to the affected boilerplate, template, or standard
    pub affected_resource: String,

    /// Type of resource being affected
    pub resource_type: ResourceType,

    /// The actual changes to apply
    pub proposed_changes: String,

    /// Expected effect on future generations
    pub expected_impact: String,

    /// Confidence score of the underlying pattern (0-1)
    pub pattern_confidence: f64,

    /// Number of occurrences of the pattern
    pub pattern_frequency: usize,

    /// Current status of the proposal
    pub status: ProposalStatus,

    /// Timestamp when the proposal was created
    pub created_at: DateTime<Utc>,

    /// System or user ID that created the proposal
    pub created_by: String,
}

impl ImprovementProposal {
    /// Create a new improvement proposal
    pub fn new(
        id: ProposalId,
        pattern_id: String,
        description: String,
        rationale: String,
        affected_resource: String,
        resource_type: ResourceType,
        proposed_changes: String,
        expected_impact: String,
        pattern_confidence: f64,
        pattern_frequency: usize,
        created_by: String,
    ) -> Self {
        Self {
            id,
            pattern_id,
            description,
            rationale,
            affected_resource,
            resource_type,
            proposed_changes,
            expected_impact,
            pattern_confidence,
            pattern_frequency,
            status: ProposalStatus::Pending,
            created_at: Utc::now(),
            created_by,
        }
    }

    /// Check if all required fields are present (for validation)
    pub fn is_complete(&self) -> bool {
        !self.id.is_empty()
            && !self.pattern_id.is_empty()
            && !self.description.is_empty()
            && !self.rationale.is_empty()
            && !self.affected_resource.is_empty()
            && !self.proposed_changes.is_empty()
            && !self.expected_impact.is_empty()
            && self.pattern_confidence >= 0.0
            && self.pattern_confidence <= 1.0
            && self.pattern_frequency > 0
    }
}

/// Status of an improvement proposal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProposalStatus {
    /// Awaiting administrator review
    Pending,

    /// Administrator approved
    Approved,

    /// Administrator rejected
    Rejected,

    /// Improvement applied to resource
    Applied,

    /// Application failed
    Failed,
}

impl ProposalStatus {
    /// Check if this is a valid transition from another status
    pub fn is_valid_transition_from(&self, from: ProposalStatus) -> bool {
        match (from, *self) {
            // From Pending
            (ProposalStatus::Pending, ProposalStatus::Approved) => true,
            (ProposalStatus::Pending, ProposalStatus::Rejected) => true,
            // From Approved
            (ProposalStatus::Approved, ProposalStatus::Applied) => true,
            (ProposalStatus::Approved, ProposalStatus::Failed) => true,
            // Same status (no-op)
            (a, b) if a == b => true,
            // All other transitions are invalid
            _ => false,
        }
    }
}

impl std::fmt::Display for ProposalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProposalStatus::Pending => write!(f, "Pending"),
            ProposalStatus::Approved => write!(f, "Approved"),
            ProposalStatus::Rejected => write!(f, "Rejected"),
            ProposalStatus::Applied => write!(f, "Applied"),
            ProposalStatus::Failed => write!(f, "Failed"),
        }
    }
}

/// Type of resource affected by a proposal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceType {
    /// Boilerplate project template
    Boilerplate,

    /// Reusable code pattern
    Template,

    /// Workspace-wide coding convention
    Standard,
}

impl std::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResourceType::Boilerplate => write!(f, "boilerplate"),
            ResourceType::Template => write!(f, "template"),
            ResourceType::Standard => write!(f, "standard"),
        }
    }
}

/// Record of an administrator's approval or rejection decision
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    /// ID of the proposal being approved/rejected
    pub proposal_id: ProposalId,

    /// ID of the administrator making the decision
    pub approver_id: ApproverId,

    /// The decision made
    pub decision: ApprovalDecision,

    /// Timestamp of the decision
    pub timestamp: DateTime<Utc>,

    /// Reason for rejection (only if rejected)
    pub rejection_reason: Option<String>,
}

impl ApprovalRecord {
    /// Create a new approval record
    pub fn new(
        proposal_id: ProposalId,
        approver_id: ApproverId,
        decision: ApprovalDecision,
        rejection_reason: Option<String>,
    ) -> Self {
        Self {
            proposal_id,
            approver_id,
            decision,
            timestamp: Utc::now(),
            rejection_reason,
        }
    }
}

/// Administrator's decision on a proposal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalDecision {
    /// Proposal was approved
    Approved,

    /// Proposal was rejected
    Rejected,
}

impl std::fmt::Display for ApprovalDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApprovalDecision::Approved => write!(f, "Approved"),
            ApprovalDecision::Rejected => write!(f, "Rejected"),
        }
    }
}

/// Immutable audit log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    /// Unique audit log ID
    pub id: AuditLogId,

    /// ID of the proposal this log entry relates to
    pub proposal_id: ProposalId,

    /// Type of event being logged
    pub event_type: AuditEventType,

    /// ID of the actor (system or user) performing the action
    pub actor_id: String,

    /// Timestamp of the event
    pub timestamp: DateTime<Utc>,

    /// Event-specific details
    pub details: serde_json::Value,

    /// Flag indicating immutability (always true after creation)
    pub immutable: bool,
}

impl AuditLogEntry {
    /// Create a new audit log entry
    pub fn new(
        id: AuditLogId,
        proposal_id: ProposalId,
        event_type: AuditEventType,
        actor_id: String,
        details: serde_json::Value,
    ) -> Self {
        Self {
            id,
            proposal_id,
            event_type,
            actor_id,
            timestamp: Utc::now(),
            details,
            immutable: true,
        }
    }
}

/// Type of event recorded in the audit log
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditEventType {
    /// Proposal was created
    ProposalCreated,

    /// Proposal was approved
    ProposalApproved,

    /// Proposal was rejected
    ProposalRejected,

    /// Improvement was applied
    ImprovementApplied,

    /// Validation failed
    ValidationFailed,
}

impl std::fmt::Display for AuditEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditEventType::ProposalCreated => write!(f, "ProposalCreated"),
            AuditEventType::ProposalApproved => write!(f, "ProposalApproved"),
            AuditEventType::ProposalRejected => write!(f, "ProposalRejected"),
            AuditEventType::ImprovementApplied => write!(f, "ImprovementApplied"),
            AuditEventType::ValidationFailed => write!(f, "ValidationFailed"),
        }
    }
}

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
