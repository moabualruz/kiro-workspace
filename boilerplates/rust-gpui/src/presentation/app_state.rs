use crate::domain::Task;
use crate::infrastructure::{NetworkState, SyncStatus};
use std::sync::{Arc, RwLock};

/// Application state shared across views
#[derive(Clone)]
pub struct AppState {
    tasks: Arc<RwLock<Vec<Task>>>,
    sync_status: Arc<RwLock<Option<SyncStatus>>>,
    network_state: Arc<RwLock<NetworkState>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(RwLock::new(Vec::new())),
            sync_status: Arc::new(RwLock::new(None)),
            network_state: Arc::new(RwLock::new(NetworkState::Unknown)),
        }
    }

    /// Get all tasks
    pub fn get_tasks(&self) -> Vec<Task> {
        self.tasks.read().unwrap().clone()
    }

    /// Set tasks
    pub fn set_tasks(&self, tasks: Vec<Task>) {
        *self.tasks.write().unwrap() = tasks;
    }

    /// Add a task
    pub fn add_task(&self, task: Task) {
        self.tasks.write().unwrap().push(task);
    }

    /// Update a task
    pub fn update_task(&self, updated_task: Task) {
        let mut tasks = self.tasks.write().unwrap();
        if let Some(task) = tasks.iter_mut().find(|t| t.id() == updated_task.id()) {
            *task = updated_task;
        }
    }

    /// Remove a task
    pub fn remove_task(&self, task_id: uuid::Uuid) {
        let mut tasks = self.tasks.write().unwrap();
        tasks.retain(|t| t.id() != task_id);
    }

    /// Get sync status
    pub fn get_sync_status(&self) -> Option<SyncStatus> {
        self.sync_status.read().unwrap().clone()
    }

    /// Set sync status
    pub fn set_sync_status(&self, status: SyncStatus) {
        *self.sync_status.write().unwrap() = Some(status);
    }

    /// Get network state
    pub fn get_network_state(&self) -> NetworkState {
        *self.network_state.read().unwrap()
    }

    /// Set network state
    pub fn set_network_state(&self, state: NetworkState) {
        *self.network_state.write().unwrap() = state;
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
