use crate::domain::{Task, TaskRepository};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// SQLite implementation of TaskRepository
/// This is an adapter in hexagonal architecture
pub struct SqliteTaskRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteTaskRepository {
    /// Create a new repository with the given database path
    pub fn new(db_path: &str) -> Result<Self> {
        let connection = Connection::open(db_path)
            .context("Failed to open database connection")?;
        
        let repo = Self {
            connection: Arc::new(Mutex::new(connection)),
        };
        
        repo.initialize_schema()?;
        Ok(repo)
    }

    /// Create an in-memory repository (useful for testing)
    pub fn in_memory() -> Result<Self> {
        let connection = Connection::open_in_memory()
            .context("Failed to create in-memory database")?;
        
        let repo = Self {
            connection: Arc::new(Mutex::new(connection)),
        };
        
        repo.initialize_schema()?;
        Ok(repo)
    }

    /// Initialize database schema
    fn initialize_schema(&self) -> Result<()> {
        let conn = self.connection.lock().unwrap();
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                description TEXT,
                completed INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )
        .context("Failed to create tasks table")?;

        Ok(())
    }

    /// Convert database row to Task entity
    fn row_to_task(
        id: String,
        title: String,
        description: Option<String>,
        completed: i32,
        created_at: String,
        updated_at: String,
    ) -> Result<Task> {
        let id = Uuid::parse_str(&id).context("Invalid UUID")?;
        let created_at = DateTime::parse_from_rfc3339(&created_at)
            .context("Invalid created_at timestamp")?
            .with_timezone(&Utc);
        let updated_at = DateTime::parse_from_rfc3339(&updated_at)
            .context("Invalid updated_at timestamp")?
            .with_timezone(&Utc);

        Ok(Task::from_storage(
            id,
            title,
            description,
            completed != 0,
            created_at,
            updated_at,
        ))
    }
}

impl TaskRepository for SqliteTaskRepository {
    fn save(&self, task: &Task) -> Result<()> {
        let conn = self.connection.lock().unwrap();
        
        conn.execute(
            "INSERT OR REPLACE INTO tasks (id, title, description, completed, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                task.id().to_string(),
                task.title(),
                task.description(),
                task.is_completed() as i32,
                task.created_at().to_rfc3339(),
                task.updated_at().to_rfc3339(),
            ],
        )
        .context("Failed to save task")?;

        Ok(())
    }

    fn find_by_id(&self, id: Uuid) -> Result<Option<Task>> {
        let conn = self.connection.lock().unwrap();
        
        let mut stmt = conn
            .prepare("SELECT id, title, description, completed, created_at, updated_at FROM tasks WHERE id = ?1")
            .context("Failed to prepare statement")?;

        let mut rows = stmt
            .query(params![id.to_string()])
            .context("Failed to execute query")?;

        if let Some(row) = rows.next().context("Failed to fetch row")? {
            let task = Self::row_to_task(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            )?;
            Ok(Some(task))
        } else {
            Ok(None)
        }
    }

    fn find_all(&self) -> Result<Vec<Task>> {
        let conn = self.connection.lock().unwrap();
        
        let mut stmt = conn
            .prepare("SELECT id, title, description, completed, created_at, updated_at FROM tasks ORDER BY created_at DESC")
            .context("Failed to prepare statement")?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i32>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .context("Failed to execute query")?;

        let mut tasks = Vec::new();
        for row in rows {
            let (id, title, description, completed, created_at, updated_at) = row?;
            tasks.push(Self::row_to_task(id, title, description, completed, created_at, updated_at)?);
        }

        Ok(tasks)
    }

    fn find_incomplete(&self) -> Result<Vec<Task>> {
        let conn = self.connection.lock().unwrap();
        
        let mut stmt = conn
            .prepare("SELECT id, title, description, completed, created_at, updated_at FROM tasks WHERE completed = 0 ORDER BY created_at DESC")
            .context("Failed to prepare statement")?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i32>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .context("Failed to execute query")?;

        let mut tasks = Vec::new();
        for row in rows {
            let (id, title, description, completed, created_at, updated_at) = row?;
            tasks.push(Self::row_to_task(id, title, description, completed, created_at, updated_at)?);
        }

        Ok(tasks)
    }

    fn find_completed(&self) -> Result<Vec<Task>> {
        let conn = self.connection.lock().unwrap();
        
        let mut stmt = conn
            .prepare("SELECT id, title, description, completed, created_at, updated_at FROM tasks WHERE completed = 1 ORDER BY created_at DESC")
            .context("Failed to prepare statement")?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i32>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .context("Failed to execute query")?;

        let mut tasks = Vec::new();
        for row in rows {
            let (id, title, description, completed, created_at, updated_at) = row?;
            tasks.push(Self::row_to_task(id, title, description, completed, created_at, updated_at)?);
        }

        Ok(tasks)
    }

    fn delete(&self, id: Uuid) -> Result<()> {
        let conn = self.connection.lock().unwrap();
        
        conn.execute("DELETE FROM tasks WHERE id = ?1", params![id.to_string()])
            .context("Failed to delete task")?;

        Ok(())
    }

    fn delete_all(&self) -> Result<()> {
        let conn = self.connection.lock().unwrap();
        
        conn.execute("DELETE FROM tasks", [])
            .context("Failed to delete all tasks")?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_and_find() {
        let repo = SqliteTaskRepository::in_memory().unwrap();
        let task = Task::new("Test Task".to_string(), Some("Description".to_string()));
        
        repo.save(&task).unwrap();
        
        let found = repo.find_by_id(task.id()).unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().title(), "Test Task");
    }

    #[test]
    fn test_find_all() {
        let repo = SqliteTaskRepository::in_memory().unwrap();
        
        let task1 = Task::new("Task 1".to_string(), None);
        let task2 = Task::new("Task 2".to_string(), None);
        
        repo.save(&task1).unwrap();
        repo.save(&task2).unwrap();
        
        let tasks = repo.find_all().unwrap();
        assert_eq!(tasks.len(), 2);
    }

    #[test]
    fn test_find_incomplete() {
        let repo = SqliteTaskRepository::in_memory().unwrap();
        
        let mut task1 = Task::new("Task 1".to_string(), None);
        let task2 = Task::new("Task 2".to_string(), None);
        
        task1.complete();
        
        repo.save(&task1).unwrap();
        repo.save(&task2).unwrap();
        
        let incomplete = repo.find_incomplete().unwrap();
        assert_eq!(incomplete.len(), 1);
        assert_eq!(incomplete[0].title(), "Task 2");
    }

    #[test]
    fn test_delete() {
        let repo = SqliteTaskRepository::in_memory().unwrap();
        let task = Task::new("Test Task".to_string(), None);
        
        repo.save(&task).unwrap();
        repo.delete(task.id()).unwrap();
        
        let found = repo.find_by_id(task.id()).unwrap();
        assert!(found.is_none());
    }
}
