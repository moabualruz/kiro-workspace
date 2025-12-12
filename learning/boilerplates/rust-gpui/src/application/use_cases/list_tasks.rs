use crate::domain::{Task, TaskRepository};
use anyhow::Result;
use std::sync::Arc;

/// Use case for listing tasks
pub struct ListTasks {
    repository: Arc<dyn TaskRepository>,
}

impl ListTasks {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) -> Result<Vec<Task>> {
        self.repository.find_all()
    }

    pub fn execute_incomplete(&self) -> Result<Vec<Task>> {
        self.repository.find_incomplete()
    }

    pub fn execute_completed(&self) -> Result<Vec<Task>> {
        self.repository.find_completed()
    }
}
