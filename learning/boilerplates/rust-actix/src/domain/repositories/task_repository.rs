use crate::domain::entities::Task;
use crate::domain::value_objects::TaskId;

/// Repository trait (port) for Task persistence.
pub trait TaskRepository: Send + Sync {
    fn save(&self, task: &Task) -> anyhow::Result<()>;
    fn find_by_id(&self, id: TaskId) -> anyhow::Result<Option<Task>>;
    fn find_all(&self) -> anyhow::Result<Vec<Task>>;
    fn delete_by_id(&self, id: TaskId) -> anyhow::Result<bool>;
}
