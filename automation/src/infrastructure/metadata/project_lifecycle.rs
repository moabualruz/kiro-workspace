//! Project lifecycle management
//!
//! Provides state machine implementation for project lifecycle management,
//! including state transitions, validation, and history tracking.
//!
//! Implements Requirements 53 (Project Lifecycle Management) and
//! 97 (Project Lifecycle Enforcement).

use crate::infrastructure::metadata::error::{MetadataError, MetadataResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Project lifecycle states
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProjectState {
    /// Project is being initialized
    /// - Metadata is being configured
    /// - Business documents are being collected
    /// - Allowed: Configure metadata, add documents, define entities
    /// - Blocked: Generate code, enforce consistency
    Creation,

    /// Project is operational
    /// - Code generation is allowed
    /// - Entity addition is allowed
    /// - Allowed: All normal operations
    /// - Blocked: None
    Active,

    /// Workspace is in learning/improvement cycle
    /// - Project is locked for updates
    /// - Allowed: Review proposals, approve changes
    /// - Blocked: Generate code, add entities, modify metadata
    Evolution,

    /// Project is deprecated or retired
    /// - Project is frozen
    /// - Allowed: Read-only access, export
    /// - Blocked: All modifications
    Archived,
}

impl std::fmt::Display for ProjectState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectState::Creation => write!(f, "Creation"),
            ProjectState::Active => write!(f, "Active"),
            ProjectState::Evolution => write!(f, "Evolution"),
            ProjectState::Archived => write!(f, "Archived"),
        }
    }
}

impl ProjectState {
    /// Get all valid states
    pub fn all() -> &'static [ProjectState] {
        &[
            ProjectState::Creation,
            ProjectState::Active,
            ProjectState::Evolution,
            ProjectState::Archived,
        ]
    }

    /// Check if this state allows code generation
    pub fn allows_generation(&self) -> bool {
        matches!(self, ProjectState::Active)
    }

    /// Check if this state allows entity addition
    pub fn allows_entity_addition(&self) -> bool {
        matches!(self, ProjectState::Active | ProjectState::Creation)
    }

    /// Check if this state allows metadata modification
    pub fn allows_metadata_modification(&self) -> bool {
        matches!(self, ProjectState::Active | ProjectState::Creation)
    }

    /// Check if this state allows read-only access
    pub fn allows_read_access(&self) -> bool {
        matches!(
            self,
            ProjectState::Creation
                | ProjectState::Active
                | ProjectState::Evolution
                | ProjectState::Archived
        )
    }

    /// Check if this state allows consistency enforcement
    pub fn allows_consistency_enforcement(&self) -> bool {
        matches!(self, ProjectState::Active)
    }
}

/// State transition record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateTransition {
    /// Previous state
    pub from_state: ProjectState,

    /// New state
    pub to_state: ProjectState,

    /// Timestamp of transition
    pub timestamp: DateTime<Utc>,

    /// Reason for transition
    pub reason: String,

    /// User or system that triggered transition
    pub triggered_by: String,

    /// Additional metadata about the transition
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

impl StateTransition {
    /// Create a new state transition
    pub fn new(
        from_state: ProjectState,
        to_state: ProjectState,
        reason: impl Into<String>,
        triggered_by: impl Into<String>,
    ) -> Self {
        StateTransition {
            from_state,
            to_state,
            timestamp: Utc::now(),
            reason: reason.into(),
            triggered_by: triggered_by.into(),
            metadata: HashMap::new(),
        }
    }
}

/// Project lifecycle state machine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectLifecycle {
    /// Current state
    pub current_state: ProjectState,

    /// State history (append-only)
    #[serde(default)]
    pub history: Vec<StateTransition>,

    /// Project ID
    pub project_id: String,
}

impl ProjectLifecycle {
    /// Create a new project lifecycle (starts in Creation state)
    pub fn new(project_id: impl Into<String>) -> Self {
        ProjectLifecycle {
            current_state: ProjectState::Creation,
            history: Vec::new(),
            project_id: project_id.into(),
        }
    }

    /// Get the current state
    pub fn current_state(&self) -> ProjectState {
        self.current_state
    }

    /// Get state history
    pub fn history(&self) -> &[StateTransition] {
        &self.history
    }

    /// Transition to a new state with validation
    pub fn transition_to(
        &mut self,
        new_state: ProjectState,
        reason: impl Into<String>,
        triggered_by: impl Into<String>,
    ) -> MetadataResult<()> {
        // Validate transition
        self.validate_transition(self.current_state, new_state)?;

        // Create transition record
        let transition = StateTransition::new(self.current_state, new_state, reason, triggered_by);

        // Record transition
        self.history.push(transition);

        // Update current state
        self.current_state = new_state;

        Ok(())
    }

    /// Validate a state transition
    fn validate_transition(&self, from: ProjectState, to: ProjectState) -> MetadataResult<()> {
        // Check if transition is valid
        let valid_transitions = match from {
            ProjectState::Creation => vec![ProjectState::Active],
            ProjectState::Active => vec![ProjectState::Evolution, ProjectState::Archived],
            ProjectState::Evolution => vec![ProjectState::Active],
            ProjectState::Archived => vec![], // No transitions from Archived
        };

        if !valid_transitions.contains(&to) {
            return Err(MetadataError::invalid(format!(
                "Invalid state transition: {} -> {}",
                from, to
            )));
        }

        Ok(())
    }

    /// Check if a transition is valid without applying it
    pub fn can_transition_to(&self, new_state: ProjectState) -> bool {
        self.validate_transition(self.current_state, new_state)
            .is_ok()
    }

    /// Get valid next states
    pub fn valid_next_states(&self) -> Vec<ProjectState> {
        match self.current_state {
            ProjectState::Creation => vec![ProjectState::Active],
            ProjectState::Active => vec![ProjectState::Evolution, ProjectState::Archived],
            ProjectState::Evolution => vec![ProjectState::Active],
            ProjectState::Archived => vec![],
        }
    }

    /// Get the previous state (if any)
    pub fn previous_state(&self) -> Option<ProjectState> {
        self.history.last().map(|t| t.from_state)
    }

    /// Get the time spent in current state
    pub fn time_in_current_state(&self) -> Option<chrono::Duration> {
        self.history.last().map(|t| {
            let now = Utc::now();
            now - t.timestamp
        })
    }

    /// Get state transition count
    pub fn transition_count(&self) -> usize {
        self.history.len()
    }

    /// Get transitions for a specific state
    pub fn transitions_for_state(&self, state: ProjectState) -> Vec<&StateTransition> {
        self.history
            .iter()
            .filter(|t| t.to_state == state)
            .collect()
    }
}

/// Lifecycle validator for checking preconditions
pub struct LifecycleValidator;

impl LifecycleValidator {
    /// Validate that project can transition from Creation to Active
    /// Preconditions: Metadata must be complete
    pub fn validate_creation_to_active(metadata_complete: bool) -> MetadataResult<()> {
        if !metadata_complete {
            return Err(MetadataError::invalid(
                "Cannot transition to Active: metadata is not complete",
            ));
        }
        Ok(())
    }

    /// Validate that project can transition from Active to Evolution
    /// Preconditions: Workspace must be in evolution mode
    pub fn validate_active_to_evolution(workspace_in_evolution: bool) -> MetadataResult<()> {
        if !workspace_in_evolution {
            return Err(MetadataError::invalid(
                "Cannot transition to Evolution: workspace is not in evolution mode",
            ));
        }
        Ok(())
    }

    /// Validate that project can transition from Evolution to Active
    /// Preconditions: Evolution cycle must be complete
    pub fn validate_evolution_to_active(evolution_complete: bool) -> MetadataResult<()> {
        if !evolution_complete {
            return Err(MetadataError::invalid(
                "Cannot transition to Active: evolution cycle is not complete",
            ));
        }
        Ok(())
    }

    /// Validate that project can transition from Active to Archived
    /// Preconditions: Project must be no longer needed
    pub fn validate_active_to_archived(force: bool) -> MetadataResult<()> {
        if !force {
            return Err(MetadataError::invalid(
                "Cannot archive active project without force flag",
            ));
        }
        Ok(())
    }
}

