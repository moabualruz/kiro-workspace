//! Workflow State Persistence

use crate::infrastructure::workflow::{WorkflowError, WorkflowId, WorkflowResult, WorkflowState};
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
    pub fn new(workflow_id: WorkflowId, event_type: String, actor: String) -> Self {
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
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        states.insert(state.workflow_id.clone(), state.clone());
        Ok(())
    }

    fn load_state(&self, workflow_id: &WorkflowId) -> WorkflowResult<WorkflowState> {
        let states = self
            .states
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        states
            .get(workflow_id)
            .cloned()
            .ok_or_else(|| WorkflowError::WorkflowNotFound(workflow_id.to_string()))
    }

    fn delete_state(&self, workflow_id: &WorkflowId) -> WorkflowResult<()> {
        let mut states = self
            .states
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        states.remove(workflow_id);
        Ok(())
    }

    fn list_workflows(&self) -> WorkflowResult<Vec<WorkflowId>> {
        let states = self
            .states
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        Ok(states.keys().cloned().collect())
    }

    fn save_event(&self, event: &WorkflowEvent) -> WorkflowResult<()> {
        let mut events = self
            .events
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        events
            .entry(event.workflow_id.clone())
            .or_default()
            .push(event.clone());
        Ok(())
    }

    fn load_events(&self, workflow_id: &WorkflowId) -> WorkflowResult<Vec<WorkflowEvent>> {
        let events = self
            .events
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        Ok(events.get(workflow_id).cloned().unwrap_or_default())
    }

    fn save_snapshot(&self, snapshot: &WorkflowSnapshot) -> WorkflowResult<()> {
        let mut snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        snapshots.insert(snapshot.snapshot_id.clone(), snapshot.clone());
        Ok(())
    }

    fn load_snapshot(&self, snapshot_id: &str) -> WorkflowResult<WorkflowSnapshot> {
        let snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        snapshots.get(snapshot_id).cloned().ok_or_else(|| {
            WorkflowError::PersistenceError(format!("Snapshot not found: {}", snapshot_id))
        })
    }

    fn list_snapshots(&self, workflow_id: &WorkflowId) -> WorkflowResult<Vec<WorkflowSnapshot>> {
        let snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;
        let mut result: Vec<_> = snapshots
            .values()
            .filter(|s| s.workflow_id == *workflow_id)
            .cloned()
            .collect();
        result.sort_by_key(|b| std::cmp::Reverse(b.created_at));
        Ok(result)
    }

    fn cleanup_snapshots(&self, workflow_id: &WorkflowId, keep_count: usize) -> WorkflowResult<()> {
        let mut snapshots = self
            .snapshots
            .lock()
            .map_err(|e| WorkflowError::PersistenceError(format!("Lock error: {}", e)))?;

        let mut workflow_snapshots: Vec<_> = snapshots
            .iter()
            .filter(|(_, s)| s.workflow_id == *workflow_id)
            .map(|(id, s)| ((*id).clone(), s.created_at))
            .collect();

        workflow_snapshots.sort_by_key(|b| std::cmp::Reverse(b.1));

        workflow_snapshots
            .iter()
            .skip(keep_count)
            .for_each(|(id, _)| {
                snapshots.remove(id);
            });

        Ok(())
    }
}
