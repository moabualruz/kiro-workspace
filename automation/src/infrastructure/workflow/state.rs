//! Workflow State Management

use crate::infrastructure::workflow::{WorkflowId, WorkflowPhase};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Status of a workflow
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkflowStatus {
    /// Workflow is in progress
    InProgress,

    /// Workflow is waiting for approval
    PendingApproval,

    /// Workflow is paused
    Paused,

    /// Workflow completed successfully
    Completed,

    /// Workflow failed
    Failed,

    /// Workflow was cancelled
    Cancelled,
}

impl std::fmt::Display for WorkflowStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkflowStatus::InProgress => write!(f, "InProgress"),
            WorkflowStatus::PendingApproval => write!(f, "PendingApproval"),
            WorkflowStatus::Paused => write!(f, "Paused"),
            WorkflowStatus::Completed => write!(f, "Completed"),
            WorkflowStatus::Failed => write!(f, "Failed"),
            WorkflowStatus::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// Record of a phase transition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseTransition {
    /// Phase being transitioned from
    pub from_phase: WorkflowPhase,

    /// Phase being transitioned to
    pub to_phase: WorkflowPhase,

    /// Timestamp of transition
    pub timestamp: DateTime<Utc>,

    /// User who approved the transition (if applicable)
    pub approved_by: Option<String>,

    /// Reason for transition
    pub reason: String,

    /// Whether transition was successful
    pub is_successful: bool,

    /// Error message if transition failed
    pub error: Option<String>,
}

impl PhaseTransition {
    /// Create a new phase transition
    pub fn new(from_phase: WorkflowPhase, to_phase: WorkflowPhase, reason: String) -> Self {
        PhaseTransition {
            from_phase,
            to_phase,
            timestamp: Utc::now(),
            approved_by: None,
            reason,
            is_successful: true,
            error: None,
        }
    }

    /// Mark transition as approved
    pub fn with_approval(mut self, approved_by: String) -> Self {
        self.approved_by = Some(approved_by);
        self
    }

    /// Mark transition as failed
    pub fn with_error(mut self, error: String) -> Self {
        self.is_successful = false;
        self.error = Some(error);
        self
    }
}

/// Complete workflow state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowState {
    /// Unique workflow identifier
    pub workflow_id: WorkflowId,

    /// Project name
    pub project_name: String,

    /// Current phase
    pub current_phase: WorkflowPhase,

    /// Current status
    pub status: WorkflowStatus,

    /// Phase history
    pub phase_history: Vec<PhaseTransition>,

    /// Workflow metadata
    pub metadata: std::collections::HashMap<String, serde_json::Value>,

    /// Timestamp when workflow was created
    pub created_at: DateTime<Utc>,

    /// Timestamp when workflow was last updated
    pub updated_at: DateTime<Utc>,

    /// Developer who initiated the workflow
    pub initiated_by: String,

    /// Completion timestamp (if completed)
    pub completed_at: Option<DateTime<Utc>>,

    /// Failure reason (if failed)
    pub failure_reason: Option<String>,
}

impl WorkflowState {
    /// Create a new workflow state
    pub fn new(workflow_id: WorkflowId, project_name: String, initiated_by: String) -> Self {
        let now = Utc::now();
        WorkflowState {
            workflow_id,
            project_name,
            current_phase: WorkflowPhase::Request,
            status: WorkflowStatus::InProgress,
            phase_history: Vec::new(),
            metadata: std::collections::HashMap::new(),
            created_at: now,
            updated_at: now,
            initiated_by,
            completed_at: None,
            failure_reason: None,
        }
    }

    /// Transition to next phase
    pub fn transition_to(&mut self, next_phase: WorkflowPhase, reason: String) -> PhaseTransition {
        let transition = PhaseTransition::new(self.current_phase, next_phase, reason);
        self.phase_history.push(transition.clone());
        self.current_phase = next_phase;
        self.updated_at = Utc::now();
        transition
    }

    /// Mark workflow as completed
    pub fn mark_completed(&mut self) {
        self.status = WorkflowStatus::Completed;
        self.completed_at = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Mark workflow as failed
    pub fn mark_failed(&mut self, reason: String) {
        self.status = WorkflowStatus::Failed;
        self.failure_reason = Some(reason);
        self.updated_at = Utc::now();
    }

    /// Mark workflow as pending approval
    pub fn mark_pending_approval(&mut self) {
        self.status = WorkflowStatus::PendingApproval;
        self.updated_at = Utc::now();
    }

    /// Mark workflow as paused
    pub fn mark_paused(&mut self) {
        self.status = WorkflowStatus::Paused;
        self.updated_at = Utc::now();
    }

    /// Resume workflow
    pub fn resume(&mut self) {
        if self.status == WorkflowStatus::Paused {
            self.status = WorkflowStatus::InProgress;
            self.updated_at = Utc::now();
        }
    }

    /// Cancel workflow
    pub fn cancel(&mut self) {
        self.status = WorkflowStatus::Cancelled;
        self.updated_at = Utc::now();
    }

    /// Get the number of completed phases
    pub fn completed_phases(&self) -> usize {
        self.phase_history
            .iter()
            .filter(|t| t.is_successful)
            .count()
    }

    /// Check if workflow is active
    pub fn is_active(&self) -> bool {
        matches!(
            self.status,
            WorkflowStatus::InProgress | WorkflowStatus::PendingApproval
        )
    }
}
