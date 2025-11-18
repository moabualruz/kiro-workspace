//! Workflow Phase Definitions and Handlers

use crate::workflow::{WorkflowContext, WorkflowResult};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The 7 phases of the workflow
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkflowPhase {
    /// Phase 1: Developer describes intent or business need
    Request,

    /// Phase 2: AI analyzes intent and extracts domain logic
    Analysis,

    /// Phase 3: Automation asks clarifying questions, developer provides answers
    Clarification,

    /// Phase 4: AI refines understanding based on answers
    Refinement,

    /// Phase 5: Automation generates code and configuration
    Generation,

    /// Phase 6: AI validates output and suggests corrections
    Validation,

    /// Phase 7: AI assists with business logic, developer iterates
    BusinessLogic,
}

impl fmt::Display for WorkflowPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkflowPhase::Request => write!(f, "Request"),
            WorkflowPhase::Analysis => write!(f, "Analysis"),
            WorkflowPhase::Clarification => write!(f, "Clarification"),
            WorkflowPhase::Refinement => write!(f, "Refinement"),
            WorkflowPhase::Generation => write!(f, "Generation"),
            WorkflowPhase::Validation => write!(f, "Validation"),
            WorkflowPhase::BusinessLogic => write!(f, "BusinessLogic"),
        }
    }
}

impl WorkflowPhase {
    /// Get the next phase in the workflow
    pub fn next(&self) -> Option<WorkflowPhase> {
        match self {
            WorkflowPhase::Request => Some(WorkflowPhase::Analysis),
            WorkflowPhase::Analysis => Some(WorkflowPhase::Clarification),
            WorkflowPhase::Clarification => Some(WorkflowPhase::Refinement),
            WorkflowPhase::Refinement => Some(WorkflowPhase::Generation),
            WorkflowPhase::Generation => Some(WorkflowPhase::Validation),
            WorkflowPhase::Validation => Some(WorkflowPhase::BusinessLogic),
            WorkflowPhase::BusinessLogic => None,
        }
    }

    /// Get the previous phase in the workflow
    pub fn previous(&self) -> Option<WorkflowPhase> {
        match self {
            WorkflowPhase::Request => None,
            WorkflowPhase::Analysis => Some(WorkflowPhase::Request),
            WorkflowPhase::Clarification => Some(WorkflowPhase::Analysis),
            WorkflowPhase::Refinement => Some(WorkflowPhase::Clarification),
            WorkflowPhase::Generation => Some(WorkflowPhase::Refinement),
            WorkflowPhase::Validation => Some(WorkflowPhase::Generation),
            WorkflowPhase::BusinessLogic => Some(WorkflowPhase::Validation),
        }
    }

    /// Check if this is the final phase
    pub fn is_final(&self) -> bool {
        matches!(self, WorkflowPhase::BusinessLogic)
    }

    /// Get all phases in order
    pub fn all_phases() -> Vec<WorkflowPhase> {
        vec![
            WorkflowPhase::Request,
            WorkflowPhase::Analysis,
            WorkflowPhase::Clarification,
            WorkflowPhase::Refinement,
            WorkflowPhase::Generation,
            WorkflowPhase::Validation,
            WorkflowPhase::BusinessLogic,
        ]
    }
}

/// Output from a phase execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseOutput {
    /// Phase that was executed
    pub phase: WorkflowPhase,

    /// Whether phase execution was successful
    pub success: bool,

    /// Output data from the phase
    pub data: std::collections::HashMap<String, serde_json::Value>,

    /// Messages or warnings from the phase
    pub messages: Vec<String>,

    /// Whether approval is required before proceeding
    pub requires_approval: bool,

    /// Approval reason if approval is required
    pub approval_reason: Option<String>,
}

impl PhaseOutput {
    /// Create a new phase output
    pub fn new(phase: WorkflowPhase) -> Self {
        PhaseOutput {
            phase,
            success: true,
            data: std::collections::HashMap::new(),
            messages: Vec::new(),
            requires_approval: false,
            approval_reason: None,
        }
    }

    /// Mark phase as failed
    pub fn with_failure(mut self, message: String) -> Self {
        self.success = false;
        self.messages.push(message);
        self
    }

    /// Add a message
    pub fn with_message(mut self, message: String) -> Self {
        self.messages.push(message);
        self
    }

    /// Set approval requirement
    pub fn with_approval_required(mut self, reason: String) -> Self {
        self.requires_approval = true;
        self.approval_reason = Some(reason);
        self
    }

    /// Add data to output
    pub fn with_data(mut self, key: String, value: serde_json::Value) -> Self {
        self.data.insert(key, value);
        self
    }
}

/// Context passed to phase handlers
#[derive(Debug, Clone)]
pub struct PhaseContext {
    /// The workflow context
    pub workflow_context: WorkflowContext,

    /// Previous phase output (if any)
    pub previous_output: Option<PhaseOutput>,
}

impl PhaseContext {
    /// Create a new phase context
    pub fn new(workflow_context: WorkflowContext) -> Self {
        PhaseContext {
            workflow_context,
            previous_output: None,
        }
    }

    /// Set previous phase output
    pub fn with_previous_output(mut self, output: PhaseOutput) -> Self {
        self.previous_output = Some(output);
        self
    }
}

/// Trait for phase handlers
pub trait PhaseHandler: Send + Sync {
    /// Get the phase this handler manages
    fn phase(&self) -> WorkflowPhase;

    /// Called when entering the phase
    fn on_enter(&mut self, _context: &PhaseContext) -> WorkflowResult<()> {
        Ok(())
    }

    /// Execute the phase
    fn execute(&mut self, context: &PhaseContext) -> WorkflowResult<PhaseOutput>;

    /// Called when exiting the phase
    fn on_exit(&mut self, _context: &PhaseContext) -> WorkflowResult<()> {
        Ok(())
    }

    /// Check if transition to next phase is allowed (guard condition)
    fn can_transition(&self, _context: &PhaseContext) -> WorkflowResult<bool> {
        Ok(true)
    }

    /// Rollback the phase (undo changes)
    fn rollback(&mut self, _context: &PhaseContext) -> WorkflowResult<()> {
        Ok(())
    }

    /// Get phase description
    fn description(&self) -> String {
        format!("Phase: {}", self.phase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phase_ordering() {
        assert_eq!(WorkflowPhase::Request.next(), Some(WorkflowPhase::Analysis));
        assert_eq!(
            WorkflowPhase::Analysis.next(),
            Some(WorkflowPhase::Clarification)
        );
        assert_eq!(
            WorkflowPhase::Clarification.next(),
            Some(WorkflowPhase::Refinement)
        );
        assert_eq!(
            WorkflowPhase::Refinement.next(),
            Some(WorkflowPhase::Generation)
        );
        assert_eq!(
            WorkflowPhase::Generation.next(),
            Some(WorkflowPhase::Validation)
        );
        assert_eq!(
            WorkflowPhase::Validation.next(),
            Some(WorkflowPhase::BusinessLogic)
        );
        assert_eq!(WorkflowPhase::BusinessLogic.next(), None);
    }

    #[test]
    fn test_phase_previous() {
        assert_eq!(WorkflowPhase::Request.previous(), None);
        assert_eq!(
            WorkflowPhase::Analysis.previous(),
            Some(WorkflowPhase::Request)
        );
        assert_eq!(
            WorkflowPhase::BusinessLogic.previous(),
            Some(WorkflowPhase::Validation)
        );
    }

    #[test]
    fn test_phase_is_final() {
        assert!(!WorkflowPhase::Request.is_final());
        assert!(WorkflowPhase::BusinessLogic.is_final());
    }

    #[test]
    fn test_all_phases() {
        let phases = WorkflowPhase::all_phases();
        assert_eq!(phases.len(), 7);
        assert_eq!(phases[0], WorkflowPhase::Request);
        assert_eq!(phases[6], WorkflowPhase::BusinessLogic);
    }

    #[test]
    fn test_phase_output() {
        let output = PhaseOutput::new(WorkflowPhase::Request)
            .with_message("Test message".to_string())
            .with_approval_required("Developer approval needed".to_string());

        assert!(output.success);
        assert_eq!(output.messages.len(), 1);
        assert!(output.requires_approval);
        assert_eq!(
            output.approval_reason,
            Some("Developer approval needed".to_string())
        );
    }
}
