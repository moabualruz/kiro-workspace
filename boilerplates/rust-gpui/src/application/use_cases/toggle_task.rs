use crate::domain::TaskRepository;
use anyhow::{Context, Result};
use std::sync::Arc;
use uuid::Uuid;

/// Use case for toggling task completion status
pub struct ToggleTask {
    repository: Arc<dyn TaskRepository>,
}

impl ToggleTask {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, task_id: Uuid) -> Result<()> {
        let mut task = self
            .repository
            .find_by_id(task_id)?
            .context("Task not found")?;

        task.toggle_completion();
        self.repository.save(&task)?;

        Ok(())
    }
}
