use crate::domain::entities::Task;
use crate::domain::value_objects::TaskId;
use async_trait::async_trait;

/// Repository trait (port) for Task persistence.
#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn save(&self, task: &Task) -> anyhow::Result<()>;
    async fn find_by_id(&self, id: TaskId) -> anyhow::Result<Option<Task>>;
    async fn find_all(&self) -> anyhow::Result<Vec<Task>>;
    async fn delete_by_id(&self, id: TaskId) -> anyhow::Result<bool>;
    async fn exists_by_id(&self, id: TaskId) -> anyhow::Result<bool>;
}
