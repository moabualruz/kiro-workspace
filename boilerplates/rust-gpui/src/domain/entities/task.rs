use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Task entity representing a task in the domain
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    id: Uuid,
    title: String,
    description: Option<String>,
    completed: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Task {
    /// Create a new task
    pub fn new(title: String, description: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title,
            description,
            completed: false,
            created_at: now,
            updated_at: now,
        }
    }

    /// Create a task with existing data (for loading from storage)
    pub fn from_storage(
        id: Uuid,
        title: String,
        description: Option<String>,
        completed: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            title,
            description,
            completed,
            created_at,
            updated_at,
        }
    }

    /// Get task ID
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Get task title
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Get task description
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Check if task is completed
    pub fn is_completed(&self) -> bool {
        self.completed
    }

    /// Get creation timestamp
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// Get last update timestamp
    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    /// Update task title
    pub fn update_title(&mut self, title: String) {
        self.title = title;
        self.updated_at = Utc::now();
    }

    /// Update task description
    pub fn update_description(&mut self, description: Option<String>) {
        self.description = description;
        self.updated_at = Utc::now();
    }

    /// Mark task as completed
    pub fn complete(&mut self) {
        if !self.completed {
            self.completed = true;
            self.updated_at = Utc::now();
        }
    }

    /// Mark task as incomplete
    pub fn uncomplete(&mut self) {
        if self.completed {
            self.completed = false;
            self.updated_at = Utc::now();
        }
    }

    /// Toggle completion status
    pub fn toggle_completion(&mut self) {
        self.completed = !self.completed;
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_task() {
        let task = Task::new("Test Task".to_string(), Some("Description".to_string()));
        assert_eq!(task.title(), "Test Task");
        assert_eq!(task.description(), Some("Description"));
        assert!(!task.is_completed());
    }

    #[test]
    fn test_toggle_completion() {
        let mut task = Task::new("Test".to_string(), None);
        assert!(!task.is_completed());
        
        task.toggle_completion();
        assert!(task.is_completed());
        
        task.toggle_completion();
        assert!(!task.is_completed());
    }

    #[test]
    fn test_update_title() {
        let mut task = Task::new("Old Title".to_string(), None);
        let old_updated_at = task.updated_at();
        
        std::thread::sleep(std::time::Duration::from_millis(10));
        task.update_title("New Title".to_string());
        
        assert_eq!(task.title(), "New Title");
        assert!(task.updated_at() > old_updated_at);
    }
}
