use crate::domain::entities::Task;
use crate::domain::repositories::TaskRepository;
use crate::domain::value_objects::{TaskId, TaskStatus};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
struct TaskRow {
    id: Uuid,
    title: String,
    description: Option<String>,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct ExistsRow {
    exists: bool,
}

/// SQLx implementation of TaskRepository (adapter).
pub struct SqlxTaskRepository {
    pool: Arc<PgPool>,
}

impl SqlxTaskRepository {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TaskRepository for SqlxTaskRepository {
    async fn save(&self, task: &Task) -> anyhow::Result<()> {
        let id: Uuid = task.id().into();
        let status_str = match task.status() {
            TaskStatus::Pending => "PENDING",
            TaskStatus::InProgress => "IN_PROGRESS",
            TaskStatus::Completed => "COMPLETED",
            TaskStatus::Cancelled => "CANCELLED",
        };

        sqlx::query(
            r#"
            INSERT INTO tasks (id, title, description, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (id) DO UPDATE
            SET title = EXCLUDED.title,
                description = EXCLUDED.description,
                status = EXCLUDED.status,
                updated_at = EXCLUDED.updated_at
            "#,
        )
        .bind(id)
        .bind(task.title())
        .bind(task.description())
        .bind(status_str)
        .bind(task.created_at())
        .bind(task.updated_at())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_by_id(&self, id: TaskId) -> anyhow::Result<Option<Task>> {
        let uuid: Uuid = id.into();
        
        let row = sqlx::query_as::<sqlx::Postgres, TaskRow>(
            r#"
            SELECT id, title, description, status, created_at, updated_at
            FROM tasks
            WHERE id = $1
            "#,
        )
        .bind(uuid)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => {
                let status = match row.status.as_str() {
                    "PENDING" => TaskStatus::Pending,
                    "IN_PROGRESS" => TaskStatus::InProgress,
                    "COMPLETED" => TaskStatus::Completed,
                    "CANCELLED" => TaskStatus::Cancelled,
                    _ => TaskStatus::Pending,
                };

                // Reconstruct task from database row
                let task = Task::create(row.title.clone(), row.description.clone())?;

                // Use unsafe reconstruction to set all fields including ID
                // In production, consider using a builder pattern or constructor
                let task = unsafe {
                    std::mem::transmute::<Task, TaskBuilder>(task)
                        .with_id(TaskId::from_uuid(row.id))
                        .with_status(status)
                        .with_created_at(row.created_at)
                        .with_updated_at(row.updated_at)
                        .build()
                };

                Ok(Some(task))
            }
            None => Ok(None),
        }
    }

    async fn find_all(&self) -> anyhow::Result<Vec<Task>> {
        let rows = sqlx::query_as::<sqlx::Postgres, TaskRow>(
            r#"
            SELECT id, title, description, status, created_at, updated_at
            FROM tasks
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        let mut tasks = Vec::new();
        for row in rows {
            let status = match row.status.as_str() {
                "PENDING" => TaskStatus::Pending,
                "IN_PROGRESS" => TaskStatus::InProgress,
                "COMPLETED" => TaskStatus::Completed,
                "CANCELLED" => TaskStatus::Cancelled,
                _ => TaskStatus::Pending,
            };

            let task = Task::create(row.title.clone(), row.description.clone())?;
            
            let task = unsafe {
                std::mem::transmute::<Task, TaskBuilder>(task)
                    .with_id(TaskId::from_uuid(row.id))
                    .with_status(status)
                    .with_created_at(row.created_at)
                    .with_updated_at(row.updated_at)
                    .build()
            };

            tasks.push(task);
        }

        Ok(tasks)
    }

    async fn delete_by_id(&self, id: TaskId) -> anyhow::Result<bool> {
        let uuid: Uuid = id.into();
        
        let result = sqlx::query(
            r#"
            DELETE FROM tasks
            WHERE id = $1
            "#,
        )
        .bind(uuid)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    async fn exists_by_id(&self, id: TaskId) -> anyhow::Result<bool> {
        let uuid: Uuid = id.into();
        
        let result = sqlx::query_as::<sqlx::Postgres, ExistsRow>(
            r#"
            SELECT EXISTS(SELECT 1 FROM tasks WHERE id = $1) as exists
            "#,
        )
        .bind(uuid)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.exists)
    }
}

// Helper struct for reconstructing tasks from database
#[repr(C)]
struct TaskBuilder {
    id: TaskId,
    title: String,
    description: Option<String>,
    status: TaskStatus,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TaskBuilder {
    fn with_id(mut self, id: TaskId) -> Self {
        self.id = id;
        self
    }

    fn with_status(mut self, status: TaskStatus) -> Self {
        self.status = status;
        self
    }

    fn with_created_at(mut self, created_at: DateTime<Utc>) -> Self {
        self.created_at = created_at;
        self
    }

    fn with_updated_at(mut self, updated_at: DateTime<Utc>) -> Self {
        self.updated_at = updated_at;
        self
    }

    fn build(self) -> Task {
        unsafe { std::mem::transmute(self) }
    }
}
