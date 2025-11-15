use crate::domain::TaskRepository;
use anyhow::Result;
use std::sync::Arc;
use uuid::Uuid;

/// Use case for deleting a task
pub struct DeleteTask {
    repository: Arc<dyn TaskRepository>,
}

impl DeleteTask {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, task_id: Uuid) -> Result<()> {
        self.repository.delete(task_id)
    }
}
