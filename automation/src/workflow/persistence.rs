//! Workflow State Persistence

use crate::workflow::{WorkflowId, WorkflowState, WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Workflow snapshot for fast recovery
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSnapshot {
    /// Snapshot ID
    pub snapshot_id: String,

    /// Workflow ID
    pub workflow_id: WorkflowId,

    /// Complete workflow state at snapshot time
    pub state: WorkflowState,

    /// Timestamp when snapshot was created
    pub created_at: DateTime<Utc>,

    /// Optional description
    pub description: Option<String>,
}

impl WorkflowSnapshot {
    /// Create a new workflow snapshot
    pub fn new(workflow_id: WorkflowId, state: WorkflowState) -> Self {
        WorkflowSnapshot {
            snapshot_id: uuid::Uuid::new_v4().to_string(),
            workflow_id,
            state,
            created_at: Utc::now(),
            description: None,
        }
    }

    /// Add description to snapshot
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }
}

/// Workflow event for event sourcing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEvent {
    /// Event ID
    pub event_id: String,

    /// Workflow ID
    pub workflow_id: WorkflowId,

    /// Event type
    pub event_type: String,

    /// Event data
    pub data: HashMap<String, serde_json::Value>,

    /// Timestamp when event occurred
    pub timestamp: DateTime<Utc>,

    /// Actor who triggered the event
    pub actor: String,
}

impl WorkflowEvent {
    /// Create a new workflow event
    pub fn new(
        workflow_id: WorkflowId,
        event_type: String,
        actor: String,
    ) -> Self {
        WorkflowEvent {
            event_id: uuid::Uuid::new_v4().to_string(),
            workflow_id,
            event_type,
            data: HashMap::new(),
            timestamp: Utc::now(),
            actor,
        }
    }

    /// Add data to event
    pub fn with_data(mut self, key: String, value: serde_json::Value) -> Self {
        self.data.insert(key, value);
        self
    }
}

/// Trait for workflow persistence
pub trait WorkflowPersistence: Send + Sync {
    /// Save workflow state
    fn save_state(&self, state: &WorkflowState) -> WorkflowResult<()>;

    /// Load workflow state
    fn load_state(&self, workflow_id: &WorkflowId) -> WorkflowResult<WorkflowState>;

    /// Delete workflow state
    fn delete_state(&self, workflow_id: &WorkflowId) -> WorkflowResult<()>;

    /// List all workflow IDs
    fn list_workflows(&self) -> WorkflowResult<Vec<WorkflowId>>;

    /// Save workflow event
    fn save_event(&self, event: &WorkflowEvent) -> WorkflowResult<()>;

    /// Load workflow events
    fn load_events(&self, workflow_id: &WorkflowId) -> WorkflowResult<Vec<WorkflowEvent>>;

    /// Save workflow snapshot
    fn save_snapshot(&self, snapshot: &WorkflowSnapshot) -> WorkflowResult<()>;

    /// Load workflow snapshot
    fn load_snapshot(&self, snapshot_id: &str) -> WorkflowResult<WorkflowSnapshot>;

    /// List snapshots for workflow
    fn list_snapshots(&self, workflow_id: &WorkflowId) -> WorkflowResult<Vec<WorkflowSnapshot>>;

    /// Delete old snapshots (keep only recent ones)
    fn cleanup_snapshots(&self, workflow_id: &WorkflowId, keep_count: usize) -> WorkflowResult<()>;
}

/// In-memory workflow persistence (for testing)
#[derive(Debug, Clone)]
pub struct InMemoryPersistence {
    states: std::sync::Arc<std::sync::Mutex<HashMap<WorkflowId, WorkflowState>>>,
    events: std::sync::Arc<std::sync::Mutex<HashMap<WorkflowId, Vec<WorkflowEvent>>>>,
    snapshots: std::sync::Arc<std::sync::Mutex<HashMap<String, WorkflowSnapshot>>>,
}

impl InMemoryPersistence {
    /// Create a new in-memory persistence
    pub fn new() -> Self {
        InMemoryPersistence {
            states: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            events: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            snapshots: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryPersistence {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkflowPersistence for InMemoryPersistence {
    fn save_state(&self, state: &WorkflowState) -> WorkflowResult<()> {
        let mut states = self
            .states
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        states.insert(state.workflow_id.clone(), state.clone());
        Ok(())
    }

    fn load_state(&self, workflow_id: &WorkflowId) -> WorkflowResult<WorkflowState> {
        let states = self
            .states
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        states
            .get(workflow_id)
            .cloned()
            .ok_or_else(|| WorkflowError::WorkflowNotFound(workflow_id.to_string()))
    }

    fn delete_state(&self, workflow_id: &WorkflowId) -> WorkflowResult<()> {
        let mut states = self
            .states
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        states.remove(workflow_id);
        Ok(())
    }

    fn list_workflows(&self) -> WorkflowResult<Vec<WorkflowId>> {
        let states = self
            .states
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        Ok(states.keys().cloned().collect())
    }

    fn save_event(&self, event: &WorkflowEvent) -> WorkflowResult<()> {
        let mut events = self
            .events
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        events
            .entry(event.workflow_id.clone())
            .or_insert_with(Vec::new)
            .push(event.clone());
        Ok(())
    }

    fn load_events(&self, workflow_id: &WorkflowId) -> WorkflowResult<Vec<WorkflowEvent>> {
        let events = self
            .events
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        Ok(events.get(workflow_id).cloned().unwrap_or_default())
    }

    fn save_snapshot(&self, snapshot: &WorkflowSnapshot) -> WorkflowResult<()> {
        let mut snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        snapshots.insert(snapshot.snapshot_id.clone(), snapshot.clone());
        Ok(())
    }

    fn load_snapshot(&self, snapshot_id: &str) -> WorkflowResult<WorkflowSnapshot> {
        let snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        snapshots
            .get(snapshot_id)
            .cloned()
            .ok_or_else(|| WorkflowError::PersistenceError(format!("Snapshot not found: {}", snapshot_id)))
    }

    fn list_snapshots(&self, workflow_id: &WorkflowId) -> WorkflowResult<Vec<WorkflowSnapshot>> {
        let snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;
        let mut result: Vec<_> = snapshots
            .values()
            .filter(|s| s.workflow_id == *workflow_id)
            .cloned()
            .collect();
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result)
    }

    fn cleanup_snapshots(&self, workflow_id: &WorkflowId, keep_count: usize) -> WorkflowResult<()> {
        let mut snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(e.to_string()))?;

        let mut workflow_snapshots: Vec<_> = snapshots
            .iter()
            .filter(|(_, s)| s.workflow_id == *workflow_id)
            .map(|(id, s)| (id.clone(), s.created_at))
            .collect();

        workflow_snapshots.sort_by(|a, b| b.1.cmp(&a.1));

        for (id, _) in workflow_snapshots.iter().skip(keep_count) {
            snapshots.remove(id);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_memory_persistence() {
        let persistence = InMemoryPersistence::new();
        let state = WorkflowState::new(
            WorkflowId::generate(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        persistence.save_state(&state).unwrap();
        let loaded = persistence.load_state(&state.workflow_id).unwrap();

        assert_eq!(loaded.workflow_id, state.workflow_id);
        assert_eq!(loaded.project_name, state.project_name);
    }

    #[test]
    fn test_workflow_events() {
        let persistence = InMemoryPersistence::new();
        let workflow_id = WorkflowId::generate();

        let event = WorkflowEvent::new(
            workflow_id.clone(),
            "phase_transition".to_string(),
            "system".to_string(),
        )
        .with_data("from_phase".to_string(), serde_json::json!("Request"))
        .with_data("to_phase".to_string(), serde_json::json!("Analysis"));

        persistence.save_event(&event).unwrap();
        let events = persistence.load_events(&workflow_id).unwrap();

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "phase_transition");
    }

    #[test]
    fn test_workflow_snapshots() {
        let persistence = InMemoryPersistence::new();
        let workflow_id = WorkflowId::generate();
        let state = WorkflowState::new(
            workflow_id.clone(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        let snapshot = WorkflowSnapshot::new(workflow_id.clone(), state)
            .with_description("After analysis phase".to_string());

        persistence.save_snapshot(&snapshot).unwrap();
        let loaded = persistence.load_snapshot(&snapshot.snapshot_id).unwrap();

        assert_eq!(loaded.snapshot_id, snapshot.snapshot_id);
        assert_eq!(loaded.description, Some("After analysis phase".to_string()));
    }
}
