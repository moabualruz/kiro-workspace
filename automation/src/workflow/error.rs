//! Workflow Engine Error Types

use std::fmt;

/// Workflow error types
#[derive(Debug, Clone)]
pub enum WorkflowError {
    /// Invalid phase transition
    InvalidTransition {
        from: String,
        to: String,
        reason: String,
    },

    /// Phase execution failed
    PhaseExecutionFailed {
        phase: String,
        reason: String,
    },

    /// Approval required but not provided
    ApprovalRequired {
        phase: String,
        reason: String,
    },

    /// Workflow not found
    WorkflowNotFound(String),

    /// Invalid workflow state
    InvalidState(String),

    /// Persistence error
    PersistenceError(String),

    /// Collaboration protocol error
    CollaborationError(String),

    /// Guard condition failed
    GuardConditionFailed {
        phase: String,
        reason: String,
    },

    /// Rollback failed
    RollbackFailed {
        phase: String,
        reason: String,
    },

    /// Validation failed
    ValidationFailed(String),

    /// Generic error
    Other(String),
}

impl fmt::Display for WorkflowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkflowError::InvalidTransition { from, to, reason } => {
                write!(f, "Invalid transition from {} to {}: {}", from, to, reason)
            }
            WorkflowError::PhaseExecutionFailed { phase, reason } => {
                write!(f, "Phase {} execution failed: {}", phase, reason)
            }
            WorkflowError::ApprovalRequired { phase, reason } => {
                write!(f, "Approval required for phase {}: {}", phase, reason)
            }
            WorkflowError::WorkflowNotFound(id) => {
                write!(f, "Workflow not found: {}", id)
            }
            WorkflowError::InvalidState(msg) => {
                write!(f, "Invalid workflow state: {}", msg)
            }
            WorkflowError::PersistenceError(msg) => {
                write!(f, "Persistence error: {}", msg)
            }
            WorkflowError::CollaborationError(msg) => {
                write!(f, "Collaboration error: {}", msg)
            }
            WorkflowError::GuardConditionFailed { phase, reason } => {
                write!(f, "Guard condition failed for phase {}: {}", phase, reason)
            }
            WorkflowError::RollbackFailed { phase, reason } => {
                write!(f, "Rollback failed for phase {}: {}", phase, reason)
            }
            WorkflowError::ValidationFailed(msg) => {
                write!(f, "Validation failed: {}", msg)
            }
            WorkflowError::Other(msg) => {
                write!(f, "Workflow error: {}", msg)
            }
        }
    }
}

impl std::error::Error for WorkflowError {}

/// Result type for workflow operations
pub type WorkflowResult<T> = Result<T, WorkflowError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = WorkflowError::InvalidTransition {
            from: "Request".to_string(),
            to: "Generation".to_string(),
            reason: "Missing clarification phase".to_string(),
        };

        let msg = err.to_string();
        assert!(msg.contains("Invalid transition"));
        assert!(msg.contains("Request"));
        assert!(msg.contains("Generation"));
    }

    #[test]
    fn test_approval_required_error() {
        let err = WorkflowError::ApprovalRequired {
            phase: "Refinement".to_string(),
            reason: "Developer approval needed".to_string(),
        };

        let msg = err.to_string();
        assert!(msg.contains("Approval required"));
        assert!(msg.contains("Refinement"));
    }
}
