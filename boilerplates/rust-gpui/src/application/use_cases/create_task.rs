use crate::domain::{Task, TaskRepository};
use anyhow::Result;
use std::sync::Arc;

/// Use case for creating a new task
pub struct CreateTask {
    repository: Arc<dyn TaskRepository>,
}

impl CreateTask {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, title: String, description: Option<String>) -> Result<Task> {
        let task = Task::new(title, description);
        self.repository.save(&task)?;
        Ok(task)
    }
}
