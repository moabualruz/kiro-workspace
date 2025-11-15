use super::sync_operation::{SyncOperation, SyncOperationType};
use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// Queue for managing pending sync operations
pub struct SyncQueue {
    connection: Arc<Mutex<Connection>>,
}

impl SyncQueue {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Result<Self> {
        let queue = Self { connection };
        queue.initialize_schema()?;
        Ok(queue)
    }

    fn initialize_schema(&self) -> Result<()> {
        let conn = self.connection.lock().unwrap();

        conn.execute(
            "CREATE TABLE IF NOT EXISTS sync_queue (
                id TEXT PRIMARY KEY,
                operation_type TEXT NOT NULL,
                entity_type TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                payload TEXT NOT NULL,
                created_at TEXT NOT NULL,
                retry_count INTEGER NOT NULL DEFAULT 0
            )",
            [],
        )
        .context("Failed to create sync_queue table")?;

        Ok(())
    }

    /// Add an operation to the queue
    pub fn enqueue(&self, operation: &SyncOperation) -> Result<()> {
        let conn = self.connection.lock().unwrap();

        conn.execute(
            "INSERT INTO sync_queue (id, operation_type, entity_type, entity_id, payload, created_at, retry_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                operation.id().to_string(),
                serde_json::to_string(operation.operation_type())?,
                operation.entity_type(),
                operation.entity_id().to_string(),
                operation.payload(),
                operation.created_at().to_rfc3339(),
                operation.retry_count(),
            ],
        )
        .context("Failed to enqueue sync operation")?;

        Ok(())
    }

    /// Get all pending operations
    pub fn get_pending(&self) -> Result<Vec<SyncOperation>> {
        let conn = self.connection.lock().unwrap();

        let mut stmt = conn
            .prepare("SELECT id, operation_type, entity_type, entity_id, payload, created_at, retry_count FROM sync_queue ORDER BY created_at ASC")
            .context("Failed to prepare statement")?;

        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, u32>(6)?,
                ))
            })
            .context("Failed to query sync queue")?;

        let mut operations = Vec::new();
        for row in rows {
            let (id, op_type, entity_type, entity_id, payload, created_at, retry_count) = row?;

            let id = Uuid::parse_str(&id)?;
            let operation_type: SyncOperationType = serde_json::from_str(&op_type)?;
            let entity_id = Uuid::parse_str(&entity_id)?;
            let created_at = chrono::DateTime::parse_from_rfc3339(&created_at)?
                .with_timezone(&chrono::Utc);

            let mut operation = SyncOperation::new(operation_type, entity_type, entity_id, payload);
            // Restore the original ID and metadata
            let operation = SyncOperation {
                id,
                operation_type: operation.operation_type().clone(),
                entity_type: operation.entity_type().to_string(),
                entity_id: operation.entity_id(),
                payload: operation.payload().to_string(),
                created_at,
                retry_count,
            };

            operations.push(operation);
        }

        Ok(operations)
    }

    /// Remove an operation from the queue
    pub fn dequeue(&self, operation_id: Uuid) -> Result<()> {
        let conn = self.connection.lock().unwrap();

        conn.execute(
            "DELETE FROM sync_queue WHERE id = ?1",
            params![operation_id.to_string()],
        )
        .context("Failed to dequeue sync operation")?;

        Ok(())
    }

    /// Update retry count for an operation
    pub fn update_retry_count(&self, operation_id: Uuid, retry_count: u32) -> Result<()> {
        let conn = self.connection.lock().unwrap();

        conn.execute(
            "UPDATE sync_queue SET retry_count = ?1 WHERE id = ?2",
            params![retry_count, operation_id.to_string()],
        )
        .context("Failed to update retry count")?;

        Ok(())
    }

    /// Get count of pending operations
    pub fn count(&self) -> Result<usize> {
        let conn = self.connection.lock().unwrap();

        let count: usize = conn
            .query_row("SELECT COUNT(*) FROM sync_queue", [], |row| row.get(0))
            .context("Failed to count sync queue")?;

        Ok(count)
    }

    /// Clear all operations (use with caution)
    pub fn clear(&self) -> Result<()> {
        let conn = self.connection.lock().unwrap();

        conn.execute("DELETE FROM sync_queue", [])
            .context("Failed to clear sync queue")?;

        Ok(())
    }
}
