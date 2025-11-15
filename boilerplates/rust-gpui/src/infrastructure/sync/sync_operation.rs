use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Types of sync operations
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SyncOperationType {
    Create,
    Update,
    Delete,
}

/// Represents a pending sync operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOperation {
    id: Uuid,
    operation_type: SyncOperationType,
    entity_type: String,
    entity_id: Uuid,
    payload: String, // JSON serialized entity data
    created_at: DateTime<Utc>,
    retry_count: u32,
}

impl SyncOperation {
    pub fn new(
        operation_type: SyncOperationType,
        entity_type: String,
        entity_id: Uuid,
        payload: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            operation_type,
            entity_type,
            entity_id,
            payload,
            created_at: Utc::now(),
            retry_count: 0,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn operation_type(&self) -> &SyncOperationType {
        &self.operation_type
    }

    pub fn entity_type(&self) -> &str {
        &self.entity_type
    }

    pub fn entity_id(&self) -> Uuid {
        self.entity_id
    }

    pub fn payload(&self) -> &str {
        &self.payload
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn retry_count(&self) -> u32 {
        self.retry_count
    }

    pub fn increment_retry(&mut self) {
        self.retry_count += 1;
    }
}
