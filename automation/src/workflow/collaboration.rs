//! AI-Automation Collaboration Protocol

use crate::workflow::WorkflowPhase;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of collaboration message
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageType {
    /// AI → Automation: Analysis complete
    AnalysisComplete,

    /// AI → Automation: Clarification needed
    ClarificationNeeded,

    /// AI → Automation: Refinement complete
    RefinementComplete,

    /// AI → Automation: Validation result
    ValidationResult,

    /// Automation → AI: Request analysis
    RequestAnalysis,

    /// Automation → AI: Request clarification
    RequestClarification,

    /// Automation → AI: Request refinement
    RequestRefinement,

    /// Automation → AI: Request validation
    RequestValidation,

    /// Developer approval
    DeveloperApproval,

    /// Developer rejection
    DeveloperRejection,
}

impl std::fmt::Display for MessageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageType::AnalysisComplete => write!(f, "AnalysisComplete"),
            MessageType::ClarificationNeeded => write!(f, "ClarificationNeeded"),
            MessageType::RefinementComplete => write!(f, "RefinementComplete"),
            MessageType::ValidationResult => write!(f, "ValidationResult"),
            MessageType::RequestAnalysis => write!(f, "RequestAnalysis"),
            MessageType::RequestClarification => write!(f, "RequestClarification"),
            MessageType::RequestRefinement => write!(f, "RequestRefinement"),
            MessageType::RequestValidation => write!(f, "RequestValidation"),
            MessageType::DeveloperApproval => write!(f, "DeveloperApproval"),
            MessageType::DeveloperRejection => write!(f, "DeveloperRejection"),
        }
    }
}

/// Collaboration message between AI and Automation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationMessage {
    /// Message type
    pub message_type: MessageType,

    /// Current workflow phase
    pub phase: WorkflowPhase,

    /// Message payload
    pub payload: HashMap<String, serde_json::Value>,

    /// Confidence score (for AI messages)
    pub confidence: Option<f64>,

    /// Whether approval is required
    pub requires_approval: bool,

    /// Approval reason
    pub approval_reason: Option<String>,

    /// Timestamp
    pub timestamp: DateTime<Utc>,

    /// Sender (AI or Automation)
    pub sender: String,

    /// Receiver (AI or Automation)
    pub receiver: String,
}

impl CollaborationMessage {
    /// Create a new collaboration message
    pub fn new(
        message_type: MessageType,
        phase: WorkflowPhase,
        sender: String,
        receiver: String,
    ) -> Self {
        CollaborationMessage {
            message_type,
            phase,
            payload: HashMap::new(),
            confidence: None,
            requires_approval: false,
            approval_reason: None,
            timestamp: Utc::now(),
            sender,
            receiver,
        }
    }

    /// Add payload data
    pub fn with_payload(mut self, key: String, value: serde_json::Value) -> Self {
        self.payload.insert(key, value);
        self
    }

    /// Set confidence score
    pub fn with_confidence(mut self, confidence: f64) -> Self {
        self.confidence = Some(confidence);
        self
    }

    /// Mark as requiring approval
    pub fn with_approval_required(mut self, reason: String) -> Self {
        self.requires_approval = true;
        self.approval_reason = Some(reason);
        self
    }

    /// Get payload value
    pub fn get_payload(&self, key: &str) -> Option<&serde_json::Value> {
        self.payload.get(key)
    }
}

/// Approval gate for phase transitions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalGate {
    /// Phase requiring approval
    pub phase: WorkflowPhase,

    /// Next phase after approval
    pub next_phase: WorkflowPhase,

    /// Reason for approval requirement
    pub reason: String,

    /// Required approvers
    pub required_approvers: Vec<String>,

    /// Approvals received
    pub approvals: HashMap<String, ApprovalRecord>,

    /// Whether all required approvals are obtained
    pub all_approved: bool,

    /// Timestamp when gate was created
    pub created_at: DateTime<Utc>,

    /// Timestamp when gate was resolved
    pub resolved_at: Option<DateTime<Utc>>,
}

impl ApprovalGate {
    /// Create a new approval gate
    pub fn new(
        phase: WorkflowPhase,
        next_phase: WorkflowPhase,
        reason: String,
        required_approvers: Vec<String>,
    ) -> Self {
        ApprovalGate {
            phase,
            next_phase,
            reason,
            required_approvers,
            approvals: HashMap::new(),
            all_approved: false,
            created_at: Utc::now(),
            resolved_at: None,
        }
    }

    /// Record an approval
    pub fn approve(&mut self, approver: String, comment: Option<String>) -> bool {
        if !self.required_approvers.contains(&approver) {
            return false;
        }

        self.approvals.insert(
            approver.clone(),
            ApprovalRecord {
                approver,
                approved: true,
                comment,
                timestamp: Utc::now(),
            },
        );

        // Check if all required approvals are obtained
        self.all_approved = self
            .required_approvers
            .iter()
            .all(|approver| self.approvals.contains_key(approver));

        if self.all_approved {
            self.resolved_at = Some(Utc::now());
        }

        true
    }

    /// Record a rejection
    pub fn reject(&mut self, rejector: String, reason: String) -> bool {
        if !self.required_approvers.contains(&rejector) {
            return false;
        }

        self.approvals.insert(
            rejector.clone(),
            ApprovalRecord {
                approver: rejector,
                approved: false,
                comment: Some(reason),
                timestamp: Utc::now(),
            },
        );

        self.all_approved = false;
        self.resolved_at = Some(Utc::now());

        true
    }

    /// Check if gate is resolved
    pub fn is_resolved(&self) -> bool {
        self.resolved_at.is_some()
    }

    /// Get pending approvers
    pub fn pending_approvers(&self) -> Vec<String> {
        self.required_approvers
            .iter()
            .filter(|approver| !self.approvals.contains_key(*approver))
            .cloned()
            .collect()
    }
}

/// Record of an approval decision
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    /// Who approved/rejected
    pub approver: String,

    /// Whether approved (true) or rejected (false)
    pub approved: bool,

    /// Optional comment
    pub comment: Option<String>,

    /// Timestamp of decision
    pub timestamp: DateTime<Utc>,
}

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
