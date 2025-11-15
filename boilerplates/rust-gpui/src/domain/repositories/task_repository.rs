use crate::domain::entities::Task;
use anyhow::Result;
use uuid::Uuid;

/// Repository interface for Task persistence
/// This is a port in hexagonal architecture
pub trait TaskRepository: Send + Sync {
    /// Save a task (create or update)
    fn save(&self, task: &Task) -> Result<()>;

    /// Find a task by ID
    fn find_by_id(&self, id: Uuid) -> Result<Option<Task>>;

    /// Find all tasks
    fn find_all(&self) -> Result<Vec<Task>>;

    /// Find all incomplete tasks
    fn find_incomplete(&self) -> Result<Vec<Task>>;

    /// Find all completed tasks
    fn find_completed(&self) -> Result<Vec<Task>>;

    /// Delete a task by ID
    fn delete(&self, id: Uuid) -> Result<()>;

    /// Delete all tasks
    fn delete_all(&self) -> Result<()>;
}
