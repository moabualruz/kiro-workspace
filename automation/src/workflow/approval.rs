//! Approval Pipeline Manager
//!
//! Manages approval checkpoints, approval gates, and approval decisions.
//! Implements Requirements:
//! - Requirement 51: Human Approval Pipeline
//! - Requirement 79: Human Roles and Responsibility Model
//! - Requirement 104: Human Governance Authority Model

use crate::workflow::{WorkflowError, WorkflowPhase, WorkflowResult};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of checkpoint
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckpointType {
    /// Validation checkpoint - verify output meets requirements
    Validation,
    /// Approval checkpoint - require human approval
    Approval,
    /// Compliance checkpoint - verify compliance with rules
    Compliance,
    /// Security checkpoint - verify security constraints
    Security,
    /// Quality checkpoint - verify quality standards
    Quality,
}

impl std::fmt::Display for CheckpointType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CheckpointType::Validation => write!(f, "Validation"),
            CheckpointType::Approval => write!(f, "Approval"),
            CheckpointType::Compliance => write!(f, "Compliance"),
            CheckpointType::Security => write!(f, "Security"),
            CheckpointType::Quality => write!(f, "Quality"),
        }
    }
}

/// Checkpoint trigger event
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckpointTrigger {
    /// Triggered before code generation
    PreGeneration,
    /// Triggered after code generation
    PostGeneration,
    /// Triggered before deployment
    PreDeployment,
    /// Triggered after deployment
    PostDeployment,
    /// Triggered on phase transition
    PhaseTransition(WorkflowPhase),
    /// Triggered on specific action
    Action(String),
}

impl std::fmt::Display for CheckpointTrigger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CheckpointTrigger::PreGeneration => write!(f, "PreGeneration"),
            CheckpointTrigger::PostGeneration => write!(f, "PostGeneration"),
            CheckpointTrigger::PreDeployment => write!(f, "PreDeployment"),
            CheckpointTrigger::PostDeployment => write!(f, "PostDeployment"),
            CheckpointTrigger::PhaseTransition(phase) => write!(f, "PhaseTransition({})", phase),
            CheckpointTrigger::Action(action) => write!(f, "Action({})", action),
        }
    }
}

/// Approver requirement for a checkpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproverRequirement {
    /// Role that can approve
    pub role: String,
    /// Number of approvers from this role required
    pub count: usize,
    /// Whether this role can delegate approval
    pub can_delegate: bool,
}

impl ApproverRequirement {
    /// Create a new approver requirement
    pub fn new(role: String, count: usize) -> Self {
        ApproverRequirement {
            role,
            count,
            can_delegate: true,
        }
    }

    /// Create a non-delegable approver requirement
    pub fn non_delegable(role: String, count: usize) -> Self {
        ApproverRequirement {
            role,
            count,
            can_delegate: false,
        }
    }
}

/// Checkpoint definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    /// Unique checkpoint identifier
    pub id: String,
    /// Checkpoint name
    pub name: String,
    /// Checkpoint type
    pub checkpoint_type: CheckpointType,
    /// What triggers this checkpoint
    pub trigger: CheckpointTrigger,
    /// Required approvers
    pub required_approvers: Vec<ApproverRequirement>,
    /// Timeout for approval
    pub timeout: Duration,
    /// Role to escalate to if timeout reached
    pub escalation_to: Option<String>,
    /// Whether this checkpoint blocks execution
    pub blocking: bool,
    /// Whether audit trail is required
    pub audit_required: bool,
}

impl Checkpoint {
    /// Create a new checkpoint
    pub fn new(
        id: String,
        name: String,
        checkpoint_type: CheckpointType,
        trigger: CheckpointTrigger,
    ) -> Self {
        Checkpoint {
            id,
            name,
            checkpoint_type,
            trigger,
            required_approvers: Vec::new(),
            timeout: Duration::hours(24),
            escalation_to: None,
            blocking: true,
            audit_required: true,
        }
    }

    /// Add an approver requirement
    pub fn with_approver(mut self, requirement: ApproverRequirement) -> Self {
        self.required_approvers.push(requirement);
        self
    }

    /// Set timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Set escalation role
    pub fn with_escalation(mut self, role: String) -> Self {
        self.escalation_to = Some(role);
        self
    }

    /// Set whether blocking
    pub fn with_blocking(mut self, blocking: bool) -> Self {
        self.blocking = blocking;
        self
    }
}

/// Approval status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalStatus {
    /// Waiting for approval
    Pending,
    /// All required approvals received
    Approved,
    /// At least one rejection received
    Rejected,
    /// Escalated to higher authority
    Escalated,
    /// Delegated to another approver
    Delegated,
    /// Approval request expired
    Expired,
}

impl std::fmt::Display for ApprovalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApprovalStatus::Pending => write!(f, "Pending"),
            ApprovalStatus::Approved => write!(f, "Approved"),
            ApprovalStatus::Rejected => write!(f, "Rejected"),
            ApprovalStatus::Escalated => write!(f, "Escalated"),
            ApprovalStatus::Delegated => write!(f, "Delegated"),
            ApprovalStatus::Expired => write!(f, "Expired"),
        }
    }
}

/// Approval decision record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalDecision {
    /// Who made the decision
    pub approver: String,
    /// Whether approved (true) or rejected (false)
    pub approved: bool,
    /// Optional comment
    pub comment: Option<String>,
    /// Conditions for approval (if any)
    pub conditions: Vec<String>,
    /// Timestamp of decision
    pub timestamp: DateTime<Utc>,
}

impl ApprovalDecision {
    /// Create an approval decision
    pub fn approve(approver: String, comment: Option<String>) -> Self {
        ApprovalDecision {
            approver,
            approved: true,
            comment,
            conditions: Vec::new(),
            timestamp: Utc::now(),
        }
    }

    /// Create a rejection decision
    pub fn reject(approver: String, reason: String) -> Self {
        ApprovalDecision {
            approver,
            approved: false,
            comment: Some(reason),
            conditions: Vec::new(),
            timestamp: Utc::now(),
        }
    }

    /// Create a conditional approval
    pub fn approve_with_conditions(
        approver: String,
        conditions: Vec<String>,
        comment: Option<String>,
    ) -> Self {
        ApprovalDecision {
            approver,
            approved: true,
            comment,
            conditions,
            timestamp: Utc::now(),
        }
    }
}

/// Approval request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRequest {
    /// Unique approval request identifier
    pub id: String,
    /// Checkpoint that triggered this request
    pub checkpoint_id: String,
    /// Resource being approved (e.g., project ID, entity ID)
    pub resource_id: String,
    /// Action being approved
    pub action: String,
    /// Who requested the approval
    pub requested_by: String,
    /// Required approvers (by role)
    pub required_approvers: Vec<String>,
    /// Approval decisions received
    pub approvals: HashMap<String, ApprovalDecision>,
    /// Current approval status
    pub status: ApprovalStatus,
    /// When request was created
    pub created_at: DateTime<Utc>,
    /// When request was resolved
    pub resolved_at: Option<DateTime<Utc>>,
    /// When request expires
    pub timeout_at: DateTime<Utc>,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ApprovalRequest {
    /// Create a new approval request
    pub fn new(
        checkpoint_id: String,
        resource_id: String,
        action: String,
        requested_by: String,
        required_approvers: Vec<String>,
        timeout: Duration,
    ) -> Self {
        let now = Utc::now();
        ApprovalRequest {
            id: uuid::Uuid::new_v4().to_string(),
            checkpoint_id,
            resource_id,
            action,
            requested_by,
            required_approvers,
            approvals: HashMap::new(),
            status: ApprovalStatus::Pending,
            created_at: now,
            resolved_at: None,
            timeout_at: now + timeout,
            metadata: HashMap::new(),
        }
    }

    /// Record an approval decision
    pub fn record_decision(&mut self, decision: ApprovalDecision) -> WorkflowResult<()> {
        if self.status != ApprovalStatus::Pending {
            return Err(WorkflowError::Other(format!(
                "Cannot record decision on {} approval request",
                self.status
            )));
        }

        if !self.required_approvers.contains(&decision.approver) {
            return Err(WorkflowError::Other(format!(
                "Approver {} is not required for this request",
                decision.approver
            )));
        }

        self.approvals
            .insert(decision.approver.clone(), decision.clone());

        // Update status based on decisions
        self.update_status();

        Ok(())
    }

    /// Update approval status based on decisions
    fn update_status(&mut self) {
        // Check if any rejections
        if self.approvals.values().any(|d| !d.approved) {
            self.status = ApprovalStatus::Rejected;
            self.resolved_at = Some(Utc::now());
            return;
        }

        // Check if all required approvers have approved
        if self.required_approvers.iter().all(|approver| {
            self.approvals
                .get(approver)
                .map(|d| d.approved)
                .unwrap_or(false)
        }) {
            self.status = ApprovalStatus::Approved;
            self.resolved_at = Some(Utc::now());
            return;
        }

        // Still pending
        self.status = ApprovalStatus::Pending;
    }

    /// Check if approval is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.timeout_at
    }

    /// Get pending approvers
    pub fn pending_approvers(&self) -> Vec<String> {
        self.required_approvers
            .iter()
            .filter(|approver| !self.approvals.contains_key(*approver))
            .cloned()
            .collect()
    }

    /// Check if all required approvals are received
    pub fn all_approved(&self) -> bool {
        self.status == ApprovalStatus::Approved
    }

    /// Check if any approval was rejected
    pub fn is_rejected(&self) -> bool {
        self.status == ApprovalStatus::Rejected
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: String, value: serde_json::Value) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

/// Approval pipeline manager
pub struct ApprovalPipeline {
    /// Registered checkpoints
    checkpoints: HashMap<String, Checkpoint>,
    /// Active approval requests
    approval_requests: HashMap<String, ApprovalRequest>,
    /// Approval history (for audit trail)
    approval_history: Vec<ApprovalAuditEntry>,
}

impl ApprovalPipeline {
    /// Create a new approval pipeline
    pub fn new() -> Self {
        ApprovalPipeline {
            checkpoints: HashMap::new(),
            approval_requests: HashMap::new(),
            approval_history: Vec::new(),
        }
    }

    /// Register a checkpoint
    pub fn register_checkpoint(&mut self, checkpoint: Checkpoint) -> WorkflowResult<()> {
        if self.checkpoints.contains_key(&checkpoint.id) {
            return Err(WorkflowError::Other(format!(
                "Checkpoint {} already registered",
                checkpoint.id
            )));
        }

        self.checkpoints.insert(checkpoint.id.clone(), checkpoint);
        Ok(())
    }

    /// Get a checkpoint
    pub fn get_checkpoint(&self, id: &str) -> Option<&Checkpoint> {
        self.checkpoints.get(id)
    }

    /// Create an approval request
    pub fn create_approval_request(
        &mut self,
        checkpoint_id: String,
        resource_id: String,
        action: String,
        requested_by: String,
    ) -> WorkflowResult<ApprovalRequest> {
        let checkpoint = self.checkpoints.get(&checkpoint_id).ok_or_else(|| {
            WorkflowError::Other(format!("Checkpoint {} not found", checkpoint_id))
        })?;

        // Extract required approvers from checkpoint
        let required_approvers: Vec<String> = checkpoint
            .required_approvers
            .iter()
            .map(|req| req.role.clone())
            .collect();

        let request = ApprovalRequest::new(
            checkpoint_id,
            resource_id,
            action,
            requested_by,
            required_approvers,
            checkpoint.timeout,
        );

        self.approval_requests
            .insert(request.id.clone(), request.clone());

        // Log to audit trail
        self.approval_history.push(ApprovalAuditEntry {
            timestamp: Utc::now(),
            event_type: "approval_requested".to_string(),
            approval_request_id: request.id.clone(),
            actor: request.requested_by.clone(),
            details: format!("Approval requested for action: {}", request.action),
        });

        Ok(request)
    }

    /// Record an approval decision
    pub fn record_approval_decision(
        &mut self,
        request_id: String,
        decision: ApprovalDecision,
    ) -> WorkflowResult<()> {
        let request = self.approval_requests.get_mut(&request_id).ok_or_else(|| {
            WorkflowError::Other(format!("Approval request {} not found", request_id))
        })?;

        request.record_decision(decision.clone())?;

        // Log to audit trail
        let event_type = if decision.approved {
            "approval_approved"
        } else {
            "approval_rejected"
        };

        self.approval_history.push(ApprovalAuditEntry {
            timestamp: Utc::now(),
            event_type: event_type.to_string(),
            approval_request_id: request_id,
            actor: decision.approver.clone(),
            details: decision
                .comment
                .clone()
                .unwrap_or_else(|| "No comment".to_string()),
        });

        Ok(())
    }

    /// Get an approval request
    pub fn get_approval_request(&self, id: &str) -> Option<&ApprovalRequest> {
        self.approval_requests.get(id)
    }

    /// Get all pending approval requests
    pub fn get_pending_requests(&self) -> Vec<&ApprovalRequest> {
        self.approval_requests
            .values()
            .filter(|req| req.status == ApprovalStatus::Pending)
            .collect()
    }

    /// Get pending approvals for a specific approver
    pub fn get_pending_for_approver(&self, approver: &str) -> Vec<&ApprovalRequest> {
        self.approval_requests
            .values()
            .filter(|req| {
                req.status == ApprovalStatus::Pending
                    && req.required_approvers.contains(&approver.to_string())
            })
            .collect()
    }

    /// Get approval history
    pub fn get_approval_history(&self) -> &[ApprovalAuditEntry] {
        &self.approval_history
    }

    /// Check if approval is required for action
    pub fn is_approval_required(&self, trigger: &CheckpointTrigger) -> bool {
        self.checkpoints
            .values()
            .any(|cp| cp.trigger == *trigger && cp.blocking)
    }
}

impl Default for ApprovalPipeline {
    fn default() -> Self {
        Self::new()
    }
}

/// Approval audit entry for tracking approval history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalAuditEntry {
    /// When the event occurred
    pub timestamp: DateTime<Utc>,
    /// Type of event (approval_requested, approval_approved, approval_rejected, etc.)
    pub event_type: String,
    /// Associated approval request ID
    pub approval_request_id: String,
    /// Who performed the action
    pub actor: String,
    /// Additional details
    pub details: String,
}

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
