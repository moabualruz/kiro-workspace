//! Workflow Engine Implementation

use crate::workflow::{
    ApprovalGate, CollaborationMessage, Disagreement, DisagreementApprovalRequest,
    DisagreementDetector, DisagreementLogger, DisagreementResolver, PhaseContext, PhaseHandler,
    PhaseOutput, ProtocolMessage, WorkflowContext, WorkflowError, WorkflowId, WorkflowPersistence,
    WorkflowPhase, WorkflowResult, WorkflowSnapshot, WorkflowState, WorkflowStatus,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Main workflow engine
pub struct WorkflowEngine {
    /// Persistence layer
    persistence: Arc<dyn WorkflowPersistence>,

    /// Phase handlers
    phase_handlers: HashMap<WorkflowPhase, Arc<dyn PhaseHandler>>,

    /// Active workflows
    active_workflows: HashMap<WorkflowId, WorkflowState>,

    /// Approval gates
    approval_gates: HashMap<WorkflowId, ApprovalGate>,

    /// Collaboration message history
    message_history: HashMap<WorkflowId, Vec<CollaborationMessage>>,

    /// Detected disagreements
    disagreements: HashMap<String, Disagreement>,

    /// Disagreement approval requests
    approval_requests: HashMap<String, DisagreementApprovalRequest>,
}

impl WorkflowEngine {
    /// Create a new workflow engine
    pub fn new(persistence: Arc<dyn WorkflowPersistence>) -> Self {
        WorkflowEngine {
            persistence,
            phase_handlers: HashMap::new(),
            active_workflows: HashMap::new(),
            approval_gates: HashMap::new(),
            message_history: HashMap::new(),
            disagreements: HashMap::new(),
            approval_requests: HashMap::new(),
        }
    }

    /// Register a phase handler
    pub fn register_phase_handler(&mut self, phase: WorkflowPhase, handler: Arc<dyn PhaseHandler>) {
        self.phase_handlers.insert(phase, handler);
    }

    /// Start a new workflow
    pub fn start_workflow(
        &mut self,
        project_name: String,
        developer_input: String,
        initiated_by: String,
    ) -> WorkflowResult<WorkflowId> {
        let context = WorkflowContext::new(project_name, developer_input, initiated_by);
        let workflow_id = context.workflow_id.clone();

        let state = WorkflowState::new(
            workflow_id.clone(),
            context.project_name.clone(),
            context.initiated_by.clone(),
        );

        self.persistence.save_state(&state)?;
        self.active_workflows.insert(workflow_id.clone(), state);

        Ok(workflow_id)
    }

    /// Get current workflow state
    pub fn get_workflow_state(&self, workflow_id: &WorkflowId) -> WorkflowResult<WorkflowState> {
        self.active_workflows
            .get(workflow_id)
            .cloned()
            .ok_or_else(|| WorkflowError::WorkflowNotFound(workflow_id.to_string()))
    }

    /// Execute current phase
    pub fn execute_phase(&mut self, workflow_id: &WorkflowId) -> WorkflowResult<PhaseOutput> {
        let mut state = self.get_workflow_state(workflow_id)?;

        if !state.is_active() {
            return Err(WorkflowError::InvalidState(format!(
                "Workflow is not active: {}",
                state.status
            )));
        }

        let phase = state.current_phase;
        let _handler = self
            .phase_handlers
            .get(&phase)
            .ok_or_else(|| WorkflowError::Other(format!("No handler for phase: {}", phase)))?
            .clone();

        // Create phase context
        let context = PhaseContext::new(WorkflowContext {
            workflow_id: workflow_id.clone(),
            project_name: state.project_name.clone(),
            developer_input: String::new(),
            business_documents: HashMap::new(),
            current_phase: phase,
            phase_history: state.phase_history.clone(),
            metadata: HashMap::new(),
            created_at: state.created_at,
            updated_at: state.updated_at,
            initiated_by: state.initiated_by.clone(),
        });

        // For now, create a default output
        // In a real implementation, we would call the handler methods
        let output = PhaseOutput::new(phase);

        // Update state
        if output.requires_approval {
            state.mark_pending_approval();
            let approval_reason = output.approval_reason.clone().unwrap_or_default();
            let gate = ApprovalGate::new(
                phase,
                phase.next().unwrap_or(WorkflowPhase::BusinessLogic),
                approval_reason,
                vec![state.initiated_by.clone()],
            );
            self.approval_gates.insert(workflow_id.clone(), gate);
        } else if output.success {
            if let Some(next_phase) = phase.next() {
                state.transition_to(next_phase, "Phase completed successfully".to_string());
            } else {
                state.mark_completed();
            }
        } else {
            state.mark_failed(output.messages.join("; "));
        }

        self.persistence.save_state(&state)?;
        self.active_workflows.insert(workflow_id.clone(), state);

        Ok(output)
    }

    /// Approve phase transition
    pub fn approve_transition(
        &mut self,
        workflow_id: &WorkflowId,
        approver: String,
        comment: Option<String>,
    ) -> WorkflowResult<()> {
        let mut state = self.get_workflow_state(workflow_id)?;

        if state.status != WorkflowStatus::PendingApproval {
            return Err(WorkflowError::InvalidState(
                "Workflow is not pending approval".to_string(),
            ));
        }

        let gate = self
            .approval_gates
            .get_mut(workflow_id)
            .ok_or_else(|| WorkflowError::InvalidState("No approval gate found".to_string()))?;

        gate.approve(approver, comment);

        if gate.all_approved {
            if let Some(next_phase) = state.current_phase.next() {
                state.transition_to(next_phase, "Approved by developer".to_string());
            } else {
                state.mark_completed();
            }

            self.persistence.save_state(&state)?;
            self.active_workflows.insert(workflow_id.clone(), state);
        }

        Ok(())
    }

    /// Reject phase transition
    pub fn reject_transition(
        &mut self,
        workflow_id: &WorkflowId,
        rejector: String,
        reason: String,
    ) -> WorkflowResult<()> {
        let mut state = self.get_workflow_state(workflow_id)?;

        if state.status != WorkflowStatus::PendingApproval {
            return Err(WorkflowError::InvalidState(
                "Workflow is not pending approval".to_string(),
            ));
        }

        let gate = self
            .approval_gates
            .get_mut(workflow_id)
            .ok_or_else(|| WorkflowError::InvalidState("No approval gate found".to_string()))?;

        gate.reject(rejector, reason);

        // Go back to previous phase
        if let Some(prev_phase) = state.current_phase.previous() {
            state.transition_to(prev_phase, "Rejected by developer".to_string());
        }

        self.persistence.save_state(&state)?;
        self.active_workflows.insert(workflow_id.clone(), state);

        Ok(())
    }

    /// Pause workflow
    pub fn pause_workflow(&mut self, workflow_id: &WorkflowId) -> WorkflowResult<()> {
        let mut state = self.get_workflow_state(workflow_id)?;
        state.mark_paused();
        self.persistence.save_state(&state)?;
        self.active_workflows.insert(workflow_id.clone(), state);
        Ok(())
    }

    /// Resume workflow
    pub fn resume_workflow(&mut self, workflow_id: &WorkflowId) -> WorkflowResult<()> {
        let mut state = self.get_workflow_state(workflow_id)?;
        state.resume();
        self.persistence.save_state(&state)?;
        self.active_workflows.insert(workflow_id.clone(), state);
        Ok(())
    }

    /// Cancel workflow
    pub fn cancel_workflow(&mut self, workflow_id: &WorkflowId) -> WorkflowResult<()> {
        let mut state = self.get_workflow_state(workflow_id)?;
        state.cancel();
        self.persistence.save_state(&state)?;
        self.active_workflows.insert(workflow_id.clone(), state);
        Ok(())
    }

    /// Create workflow snapshot
    pub fn create_snapshot(
        &self,
        workflow_id: &WorkflowId,
        description: Option<String>,
    ) -> WorkflowResult<String> {
        let state = self.get_workflow_state(workflow_id)?;
        let mut snapshot = WorkflowSnapshot::new(workflow_id.clone(), state);

        if let Some(desc) = description {
            snapshot = snapshot.with_description(desc);
        }

        let snapshot_id = snapshot.snapshot_id.clone();
        self.persistence.save_snapshot(&snapshot)?;

        Ok(snapshot_id)
    }

    /// Restore from snapshot
    pub fn restore_from_snapshot(&mut self, snapshot_id: &str) -> WorkflowResult<WorkflowId> {
        let snapshot = self.persistence.load_snapshot(snapshot_id)?;
        let workflow_id = snapshot.workflow_id.clone();

        self.persistence.save_state(&snapshot.state)?;
        self.active_workflows
            .insert(workflow_id.clone(), snapshot.state);

        Ok(workflow_id)
    }

    /// Record collaboration message
    pub fn record_message(&mut self, workflow_id: &WorkflowId, message: CollaborationMessage) {
        self.message_history
            .entry(workflow_id.clone())
            .or_insert_with(Vec::new)
            .push(message);
    }

    /// Get collaboration message history
    pub fn get_message_history(&self, workflow_id: &WorkflowId) -> Vec<CollaborationMessage> {
        self.message_history
            .get(workflow_id)
            .cloned()
            .unwrap_or_default()
    }

    /// List all active workflows
    pub fn list_workflows(&self) -> Vec<WorkflowId> {
        self.active_workflows.keys().cloned().collect()
    }

    /// Get approval gate status
    pub fn get_approval_gate(&self, workflow_id: &WorkflowId) -> Option<ApprovalGate> {
        self.approval_gates.get(workflow_id).cloned()
    }

    /// Process a protocol message and detect disagreements
    pub fn process_protocol_message(
        &mut self,
        workflow_id: &WorkflowId,
        message: &ProtocolMessage,
    ) -> WorkflowResult<Vec<Disagreement>> {
        // Detect disagreements in the message
        let disagreements = DisagreementDetector::detect(message);

        // Store detected disagreements
        for mut disagreement in disagreements.clone() {
            // Attempt to resolve using authority model
            let resolved = DisagreementResolver::resolve(&mut disagreement);

            // Log the disagreement
            let log_entry = DisagreementLogger::log(&disagreement);
            eprintln!("{}", log_entry);

            // Store disagreement
            self.disagreements
                .insert(disagreement.id.clone(), disagreement.clone());

            // If not resolvable, create approval request
            if !resolved && disagreement.requires_human_approval {
                let approval_request = DisagreementApprovalRequest::new(
                    disagreement.id.clone(),
                    disagreement.description.clone(),
                    disagreement.ai_position.clone(),
                    disagreement.automation_position.clone(),
                    format!("Authority: {}", disagreement.authority),
                    vec!["developer@example.com".to_string()], // TODO: Get from workflow context
                );

                let request_id = approval_request.id.clone();
                self.approval_requests.insert(request_id, approval_request);
            }
        }

        Ok(disagreements)
    }

    /// Get disagreement by ID
    pub fn get_disagreement(&self, disagreement_id: &str) -> Option<Disagreement> {
        self.disagreements.get(disagreement_id).cloned()
    }

    /// Get all disagreements for a workflow
    pub fn get_workflow_disagreements(&self, workflow_id: &WorkflowId) -> Vec<Disagreement> {
        // In a real implementation, we would filter by workflow_id
        // For now, return all disagreements
        self.disagreements.values().cloned().collect()
    }

    /// Approve disagreement resolution
    pub fn approve_disagreement_resolution(
        &mut self,
        disagreement_id: &str,
        approver: String,
        comment: Option<String>,
    ) -> WorkflowResult<()> {
        // Find the approval request for this disagreement
        let request_id = self
            .approval_requests
            .iter()
            .find(|(_, req)| req.disagreement_id == disagreement_id)
            .map(|(id, _)| id.clone());

        if let Some(request_id) = request_id {
            if let Some(request) = self.approval_requests.get_mut(&request_id) {
                request.approve(approver.clone(), comment.clone());

                // Log the approval
                if let Some(decision) = request.approvals.get(&approver) {
                    let log_entry =
                        DisagreementLogger::log_approval_decision(&request_id, decision);
                    eprintln!("{}", log_entry);
                }

                // Mark disagreement as resolved if all approvals obtained
                if request.all_approved {
                    if let Some(disagreement) = self.disagreements.get_mut(disagreement_id) {
                        disagreement.resolve(format!("Approved by {}", approver));
                    }
                }

                Ok(())
            } else {
                Err(WorkflowError::Other(
                    "Approval request not found".to_string(),
                ))
            }
        } else {
            Err(WorkflowError::Other(
                "No approval request for disagreement".to_string(),
            ))
        }
    }

    /// Reject disagreement resolution
    pub fn reject_disagreement_resolution(
        &mut self,
        disagreement_id: &str,
        rejector: String,
        reason: String,
    ) -> WorkflowResult<()> {
        // Find the approval request for this disagreement
        let request_id = self
            .approval_requests
            .iter()
            .find(|(_, req)| req.disagreement_id == disagreement_id)
            .map(|(id, _)| id.clone());

        if let Some(request_id) = request_id {
            if let Some(request) = self.approval_requests.get_mut(&request_id) {
                request.reject(rejector.clone(), reason.clone());

                // Log the rejection
                if let Some(decision) = request.approvals.get(&rejector) {
                    let log_entry =
                        DisagreementLogger::log_approval_decision(&request_id, decision);
                    eprintln!("{}", log_entry);
                }

                Ok(())
            } else {
                Err(WorkflowError::Other(
                    "Approval request not found".to_string(),
                ))
            }
        } else {
            Err(WorkflowError::Other(
                "No approval request for disagreement".to_string(),
            ))
        }
    }

    /// Get approval request for disagreement
    pub fn get_approval_request(
        &self,
        disagreement_id: &str,
    ) -> Option<DisagreementApprovalRequest> {
        self.approval_requests
            .iter()
            .find(|(_, req)| req.disagreement_id == disagreement_id)
            .map(|(_, req)| req.clone())
    }

    /// List all pending approval requests
    pub fn list_pending_approvals(&self) -> Vec<DisagreementApprovalRequest> {
        self.approval_requests
            .values()
            .filter(|req| !req.is_resolved())
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::InMemoryPersistence;

    struct MockPhaseHandler {
        phase: WorkflowPhase,
    }

    impl PhaseHandler for MockPhaseHandler {
        fn phase(&self) -> WorkflowPhase {
            self.phase
        }

        fn execute(&mut self, _context: &PhaseContext) -> WorkflowResult<PhaseOutput> {
            Ok(PhaseOutput::new(self.phase))
        }
    }

    #[test]
    fn test_workflow_creation() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.project_name, "test-project");
        assert_eq!(state.current_phase, WorkflowPhase::Request);
    }

    #[test]
    fn test_workflow_pause_resume() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        engine.pause_workflow(&workflow_id).unwrap();
        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.status, WorkflowStatus::Paused);

        engine.resume_workflow(&workflow_id).unwrap();
        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.status, WorkflowStatus::InProgress);
    }

    #[test]
    fn test_workflow_cancellation() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        engine.cancel_workflow(&workflow_id).unwrap();
        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.status, WorkflowStatus::Cancelled);
    }

    #[test]
    fn test_snapshot_creation_and_restore() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        let snapshot_id = engine
            .create_snapshot(&workflow_id, Some("Initial state".to_string()))
            .unwrap();

        let restored_id = engine.restore_from_snapshot(&snapshot_id).unwrap();
        assert_eq!(restored_id, workflow_id);
    }
}
