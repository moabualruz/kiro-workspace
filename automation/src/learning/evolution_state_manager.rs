//! Workspace Evolution Mode State Management
//!
//! This module manages the workspace state transitions during evolution mode.
//! It tracks the current state, validates transitions, and persists state for recovery.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Workspace evolution state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvolutionState {
    /// Workspace is in normal operational mode
    Operational,

    /// Workspace is in evolution mode (learning and improvement)
    Evolution,

    /// Workspace is locked during evolution (no changes allowed)
    Locked,

    /// Workspace is deprecated
    Deprecated,
}

impl std::fmt::Display for EvolutionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvolutionState::Operational => write!(f, "Operational"),
            EvolutionState::Evolution => write!(f, "Evolution"),
            EvolutionState::Locked => write!(f, "Locked"),
            EvolutionState::Deprecated => write!(f, "Deprecated"),
        }
    }
}

/// Evolution phase within evolution mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvolutionPhase {
    /// Analysis phase: scan projects and extract patterns
    Analysis,

    /// Proposal phase: generate improvement proposals
    Proposal,

    /// Review phase: present proposals to developers
    Review,

    /// Approval phase: require explicit approval
    Approval,

    /// Application phase: apply approved improvements
    Application,

    /// Validation phase: validate improvements
    Validation,

    /// Documentation phase: document results
    Documentation,
}

impl std::fmt::Display for EvolutionPhase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvolutionPhase::Analysis => write!(f, "Analysis"),
            EvolutionPhase::Proposal => write!(f, "Proposal"),
            EvolutionPhase::Review => write!(f, "Review"),
            EvolutionPhase::Approval => write!(f, "Approval"),
            EvolutionPhase::Application => write!(f, "Application"),
            EvolutionPhase::Validation => write!(f, "Validation"),
            EvolutionPhase::Documentation => write!(f, "Documentation"),
        }
    }
}

/// Record of a state transition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateTransition {
    /// State being transitioned from
    pub from_state: EvolutionState,

    /// State being transitioned to
    pub to_state: EvolutionState,

    /// Timestamp of transition
    pub timestamp: DateTime<Utc>,

    /// User who triggered the transition
    pub triggered_by: String,

    /// Reason for transition
    pub reason: String,

    /// Whether transition was successful
    pub success: bool,

    /// Error message if transition failed
    pub error: Option<String>,
}

impl StateTransition {
    /// Create a new state transition
    pub fn new(
        from_state: EvolutionState,
        to_state: EvolutionState,
        triggered_by: String,
        reason: String,
    ) -> Self {
        StateTransition {
            from_state,
            to_state,
            timestamp: Utc::now(),
            triggered_by,
            reason,
            success: true,
            error: None,
        }
    }

    /// Mark transition as failed
    pub fn with_error(mut self, error: String) -> Self {
        self.success = false;
        self.error = Some(error);
        self
    }
}

/// Record of a phase transition within evolution mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionPhaseTransition {
    /// Phase being transitioned from
    pub from_phase: Option<EvolutionPhase>,

    /// Phase being transitioned to
    pub to_phase: EvolutionPhase,

    /// Timestamp of transition
    pub timestamp: DateTime<Utc>,

    /// User who triggered the transition
    pub triggered_by: String,

    /// Reason for transition
    pub reason: String,

    /// Whether transition was successful
    pub success: bool,

    /// Error message if transition failed
    pub error: Option<String>,
}

impl EvolutionPhaseTransition {
    /// Create a new phase transition
    pub fn new(
        from_phase: Option<EvolutionPhase>,
        to_phase: EvolutionPhase,
        triggered_by: String,
        reason: String,
    ) -> Self {
        EvolutionPhaseTransition {
            from_phase,
            to_phase,
            timestamp: Utc::now(),
            triggered_by,
            reason,
            success: true,
            error: None,
        }
    }

    /// Mark transition as failed
    pub fn with_error(mut self, error: String) -> Self {
        self.success = false;
        self.error = Some(error);
        self
    }
}

/// Workspace evolution state manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionStateManager {
    /// Current workspace state
    current_state: EvolutionState,

    /// Current evolution phase (only set when in Evolution state)
    current_phase: Option<EvolutionPhase>,

    /// History of state transitions
    state_transitions: Vec<StateTransition>,

    /// History of phase transitions
    phase_transitions: Vec<EvolutionPhaseTransition>,

    /// Metadata about current evolution session
    evolution_session: Option<EvolutionSession>,

    /// Allowed state transitions
    allowed_transitions: HashMap<EvolutionState, Vec<EvolutionState>>,
}

/// Metadata about an evolution session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionSession {
    /// Unique session ID
    pub session_id: String,

    /// When the session started
    pub started_at: DateTime<Utc>,

    /// When the session ended (if completed)
    pub ended_at: Option<DateTime<Utc>>,

    /// User who initiated the session
    pub initiated_by: String,

    /// Number of projects analyzed
    pub projects_analyzed: usize,

    /// Number of patterns discovered
    pub patterns_discovered: usize,

    /// Number of improvements proposed
    pub improvements_proposed: usize,

    /// Number of improvements approved
    pub improvements_approved: usize,

    /// Number of improvements applied
    pub improvements_applied: usize,

    /// Session status
    pub status: EvolutionSessionStatus,

    /// Error message if session failed
    pub error: Option<String>,
}

/// Status of an evolution session
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvolutionSessionStatus {
    /// Session is in progress
    InProgress,

    /// Session is waiting for approval
    PendingApproval,

    /// Session completed successfully
    Completed,

    /// Session failed
    Failed,

    /// Session was cancelled
    Cancelled,
}

impl std::fmt::Display for EvolutionSessionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvolutionSessionStatus::InProgress => write!(f, "InProgress"),
            EvolutionSessionStatus::PendingApproval => write!(f, "PendingApproval"),
            EvolutionSessionStatus::Completed => write!(f, "Completed"),
            EvolutionSessionStatus::Failed => write!(f, "Failed"),
            EvolutionSessionStatus::Cancelled => write!(f, "Cancelled"),
        }
    }
}

impl EvolutionStateManager {
    /// Create a new evolution state manager
    pub fn new() -> Self {
        let mut allowed_transitions = HashMap::new();

        // Operational can transition to Evolution or Deprecated
        allowed_transitions.insert(
            EvolutionState::Operational,
            vec![EvolutionState::Evolution, EvolutionState::Deprecated],
        );

        // Evolution can transition to Locked or back to Operational
        allowed_transitions.insert(
            EvolutionState::Evolution,
            vec![EvolutionState::Locked, EvolutionState::Operational],
        );

        // Locked can transition back to Operational
        allowed_transitions.insert(EvolutionState::Locked, vec![EvolutionState::Operational]);

        // Deprecated has no transitions
        allowed_transitions.insert(EvolutionState::Deprecated, vec![]);

        EvolutionStateManager {
            current_state: EvolutionState::Operational,
            current_phase: None,
            state_transitions: Vec::new(),
            phase_transitions: Vec::new(),
            evolution_session: None,
            allowed_transitions,
        }
    }

    /// Get the current workspace state
    pub fn current_state(&self) -> EvolutionState {
        self.current_state
    }

    /// Get the current evolution phase
    pub fn current_phase(&self) -> Option<EvolutionPhase> {
        self.current_phase
    }

    /// Get the current evolution session
    pub fn current_session(&self) -> Option<&EvolutionSession> {
        self.evolution_session.as_ref()
    }

    /// Check if a state transition is allowed
    pub fn is_transition_allowed(&self, to_state: EvolutionState) -> bool {
        self.allowed_transitions
            .get(&self.current_state)
            .map(|allowed| allowed.contains(&to_state))
            .unwrap_or(false)
    }

    /// Transition to a new state
    pub fn transition_to_state(
        &mut self,
        to_state: EvolutionState,
        triggered_by: String,
        reason: String,
    ) -> Result<(), String> {
        if !self.is_transition_allowed(to_state) {
            return Err(format!(
                "Cannot transition from {} to {}",
                self.current_state, to_state
            ));
        }

        let transition = StateTransition::new(self.current_state, to_state, triggered_by, reason);
        self.state_transitions.push(transition);

        // Clear current phase when leaving Evolution state
        if self.current_state == EvolutionState::Evolution && to_state != EvolutionState::Evolution
        {
            self.current_phase = None;
        }

        self.current_state = to_state;
        Ok(())
    }

    /// Transition to a new evolution phase
    pub fn transition_to_phase(
        &mut self,
        to_phase: EvolutionPhase,
        triggered_by: String,
        reason: String,
    ) -> Result<(), String> {
        if self.current_state != EvolutionState::Evolution {
            return Err(
                "Cannot transition to evolution phase outside of Evolution state".to_string(),
            );
        }

        let transition =
            EvolutionPhaseTransition::new(self.current_phase, to_phase, triggered_by, reason);
        self.phase_transitions.push(transition);

        self.current_phase = Some(to_phase);
        Ok(())
    }

    /// Start a new evolution session
    pub fn start_evolution_session(
        &mut self,
        session_id: String,
        initiated_by: String,
    ) -> Result<(), String> {
        if self.current_state != EvolutionState::Evolution {
            return Err("Cannot start evolution session outside of Evolution state".to_string());
        }

        self.evolution_session = Some(EvolutionSession {
            session_id,
            started_at: Utc::now(),
            ended_at: None,
            initiated_by,
            projects_analyzed: 0,
            patterns_discovered: 0,
            improvements_proposed: 0,
            improvements_approved: 0,
            improvements_applied: 0,
            status: EvolutionSessionStatus::InProgress,
            error: None,
        });

        Ok(())
    }

    /// Update evolution session statistics
    pub fn update_session_stats(
        &mut self,
        projects_analyzed: Option<usize>,
        patterns_discovered: Option<usize>,
        improvements_proposed: Option<usize>,
        improvements_approved: Option<usize>,
        improvements_applied: Option<usize>,
    ) -> Result<(), String> {
        if let Some(session) = &mut self.evolution_session {
            if let Some(count) = projects_analyzed {
                session.projects_analyzed = count;
            }
            if let Some(count) = patterns_discovered {
                session.patterns_discovered = count;
            }
            if let Some(count) = improvements_proposed {
                session.improvements_proposed = count;
            }
            if let Some(count) = improvements_approved {
                session.improvements_approved = count;
            }
            if let Some(count) = improvements_applied {
                session.improvements_applied = count;
            }
            Ok(())
        } else {
            Err("No active evolution session".to_string())
        }
    }

    /// Complete the evolution session
    pub fn complete_evolution_session(&mut self) -> Result<(), String> {
        if let Some(session) = &mut self.evolution_session {
            session.ended_at = Some(Utc::now());
            session.status = EvolutionSessionStatus::Completed;
            Ok(())
        } else {
            Err("No active evolution session".to_string())
        }
    }

    /// Fail the evolution session
    pub fn fail_evolution_session(&mut self, error: String) -> Result<(), String> {
        if let Some(session) = &mut self.evolution_session {
            session.ended_at = Some(Utc::now());
            session.status = EvolutionSessionStatus::Failed;
            session.error = Some(error);
            Ok(())
        } else {
            Err("No active evolution session".to_string())
        }
    }

    /// Get state transition history
    pub fn state_transition_history(&self) -> &[StateTransition] {
        &self.state_transitions
    }

    /// Get phase transition history
    pub fn phase_transition_history(&self) -> &[EvolutionPhaseTransition] {
        &self.phase_transitions
    }

    /// Check if workspace is locked
    pub fn is_locked(&self) -> bool {
        self.current_state == EvolutionState::Locked
    }

    /// Check if workspace is in evolution mode
    pub fn is_in_evolution(&self) -> bool {
        self.current_state == EvolutionState::Evolution
    }

    /// Check if workspace is operational
    pub fn is_operational(&self) -> bool {
        self.current_state == EvolutionState::Operational
    }

    /// Check if workspace is deprecated
    pub fn is_deprecated(&self) -> bool {
        self.current_state == EvolutionState::Deprecated
    }

    /// Get the next evolution phase
    pub fn next_phase(&self) -> Option<EvolutionPhase> {
        match self.current_phase {
            None => Some(EvolutionPhase::Analysis),
            Some(EvolutionPhase::Analysis) => Some(EvolutionPhase::Proposal),
            Some(EvolutionPhase::Proposal) => Some(EvolutionPhase::Review),
            Some(EvolutionPhase::Review) => Some(EvolutionPhase::Approval),
            Some(EvolutionPhase::Approval) => Some(EvolutionPhase::Application),
            Some(EvolutionPhase::Application) => Some(EvolutionPhase::Validation),
            Some(EvolutionPhase::Validation) => Some(EvolutionPhase::Documentation),
            Some(EvolutionPhase::Documentation) => None,
        }
    }

    /// Check if a phase is complete
    pub fn is_phase_complete(&self) -> bool {
        self.current_phase == Some(EvolutionPhase::Documentation)
    }
}

impl Default for EvolutionStateManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let manager = EvolutionStateManager::new();
        assert_eq!(manager.current_state(), EvolutionState::Operational);
        assert_eq!(manager.current_phase(), None);
        assert!(manager.is_operational());
    }

    #[test]
    fn test_transition_to_evolution() {
        let mut manager = EvolutionStateManager::new();
        let result = manager.transition_to_state(
            EvolutionState::Evolution,
            "admin".to_string(),
            "Starting evolution cycle".to_string(),
        );
        assert!(result.is_ok());
        assert_eq!(manager.current_state(), EvolutionState::Evolution);
        assert!(manager.is_in_evolution());
    }

    #[test]
    fn test_invalid_transition() {
        let mut manager = EvolutionStateManager::new();
        let result = manager.transition_to_state(
            EvolutionState::Locked,
            "admin".to_string(),
            "Invalid transition".to_string(),
        );
        assert!(result.is_err());
        assert_eq!(manager.current_state(), EvolutionState::Operational);
    }

    #[test]
    fn test_evolution_phases() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();

        // Test phase transitions
        let phases = vec![
            EvolutionPhase::Analysis,
            EvolutionPhase::Proposal,
            EvolutionPhase::Review,
            EvolutionPhase::Approval,
            EvolutionPhase::Application,
            EvolutionPhase::Validation,
            EvolutionPhase::Documentation,
        ];

        for phase in phases {
            let result = manager.transition_to_phase(
                phase,
                "admin".to_string(),
                format!("Transitioning to {:?}", phase),
            );
            assert!(result.is_ok());
            assert_eq!(manager.current_phase(), Some(phase));
        }
    }

    #[test]
    fn test_evolution_session() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();

        let result = manager.start_evolution_session("session-1".to_string(), "admin".to_string());
        assert!(result.is_ok());
        assert!(manager.current_session().is_some());

        let session = manager.current_session().unwrap();
        assert_eq!(session.session_id, "session-1");
        assert_eq!(session.status, EvolutionSessionStatus::InProgress);

        // Update stats
        manager
            .update_session_stats(Some(5), Some(10), Some(3), None, None)
            .unwrap();

        let session = manager.current_session().unwrap();
        assert_eq!(session.projects_analyzed, 5);
        assert_eq!(session.patterns_discovered, 10);
        assert_eq!(session.improvements_proposed, 3);

        // Complete session
        manager.complete_evolution_session().unwrap();
        let session = manager.current_session().unwrap();
        assert_eq!(session.status, EvolutionSessionStatus::Completed);
        assert!(session.ended_at.is_some());
    }

    #[test]
    fn test_state_transition_history() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();
        manager
            .transition_to_state(
                EvolutionState::Locked,
                "admin".to_string(),
                "Lock workspace".to_string(),
            )
            .unwrap();

        let history = manager.state_transition_history();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].from_state, EvolutionState::Operational);
        assert_eq!(history[0].to_state, EvolutionState::Evolution);
        assert_eq!(history[1].from_state, EvolutionState::Evolution);
        assert_eq!(history[1].to_state, EvolutionState::Locked);
    }

    #[test]
    fn test_next_phase() {
        let mut manager = EvolutionStateManager::new();
        manager
            .transition_to_state(
                EvolutionState::Evolution,
                "admin".to_string(),
                "Start evolution".to_string(),
            )
            .unwrap();

        assert_eq!(manager.next_phase(), Some(EvolutionPhase::Analysis));

        manager
            .transition_to_phase(
                EvolutionPhase::Analysis,
                "admin".to_string(),
                "Start analysis".to_string(),
            )
            .unwrap();

        assert_eq!(manager.next_phase(), Some(EvolutionPhase::Proposal));
    }
}
