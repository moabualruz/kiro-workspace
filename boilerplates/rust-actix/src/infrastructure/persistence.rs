use crate::domain::entities::Task;
use crate::domain::repositories::TaskRepository;
use crate::domain::value_objects::{TaskId, TaskStatus};
use crate::infrastructure::schema::tasks;
use crate::infrastructure::DbPool;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

#[derive(Queryable, Insertable, AsChangeset)]
#[diesel(table_name = tasks)]
struct TaskModel {
    id: Uuid,
    title: String,
    description: Option<String>,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TaskModel {
    fn to_domain(self) -> anyhow::Result<Task> {
        let status = TaskStatus::from_str(&self.status)
            .ok_or_else(|| anyhow::anyhow!("Invalid status: {}", self.status))?;

        Ok(Task::from_parts(
            TaskId::from_uuid(self.id),
            self.title,
            self.description,
            status,
            self.created_at,
            self.updated_at,
        ))
    }

    fn from_domain(task: &Task) -> Self {
        Self {
            id: task.id().into(),
            title: task.title().to_string(),
            description: task.description().map(|s| s.to_string()),
            status: task.status().as_str().to_string(),
            created_at: task.created_at(),
            updated_at: task.updated_at(),
        }
    }
}

pub struct DieselTaskRepository {
    pool: DbPool,
}

impl DieselTaskRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

impl TaskRepository for DieselTaskRepository {
    fn save(&self, task: &Task) -> anyhow::Result<()> {
        let mut conn = self.pool.get()?;
        let model = TaskModel::from_domain(task);

        diesel::insert_into(tasks::table)
            .values(&model)
            .on_conflict(tasks::id)
            .do_update()
            .set(&model)
            .execute(&mut conn)?;

        Ok(())
    }

    fn find_by_id(&self, id: TaskId) -> anyhow::Result<Option<Task>> {
        let mut conn = self.pool.get()?;
        let uuid: Uuid = id.into();

        let result = tasks::table
            .filter(tasks::id.eq(uuid))
            .first::<TaskModel>(&mut conn)
            .optional()?;

        match result {
            Some(model) => Ok(Some(model.to_domain()?)),
            None => Ok(None),
        }
    }

    fn find_all(&self) -> anyhow::Result<Vec<Task>> {
        let mut conn = self.pool.get()?;

        let models = tasks::table
            .order(tasks::created_at.desc())
            .load::<TaskModel>(&mut conn)?;

        models.into_iter().map(|m| m.to_domain()).collect()
    }

    fn delete_by_id(&self, id: TaskId) -> anyhow::Result<bool> {
        let mut conn = self.pool.get()?;
        let uuid: Uuid = id.into();

        let deleted = diesel::delete(tasks::table.filter(tasks::id.eq(uuid)))
            .execute(&mut conn)?;

        Ok(deleted > 0)
    }
}
