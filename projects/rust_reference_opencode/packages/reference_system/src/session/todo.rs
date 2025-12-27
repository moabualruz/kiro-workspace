use serde::{Deserialize, Serialize};
use crate::bus::bus_event;
use crate::bus::Bus;
use crate::storage::storage;

pub mod todo {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Info {
        pub content: String,
        pub status: String,
        pub priority: String,
        pub id: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UpdateEventData {
        pub session_id: String,
        pub todos: Vec<Info>,
    }

    lazy_static::lazy_static! {
        static ref UPDATED_EVENT: bus_event::EventDefinition = bus_event::define(
            "todo.updated",
            serde_json::json!({
                "sessionID": {"type": "string"},
                "todos": {"type": "array", "items": {"$ref": "Todo"}}
            })
        );
    }

    pub async fn update(session_id: String, todos: Vec<Info>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        storage::write(&["todo", &session_id], &todos).await?;
        Bus::publish("todo.updated", UpdateEventData {
            session_id,
            todos,
        }).await?;
        Ok(())
    }

    pub async fn get(session_id: &str) -> Result<Vec<Info>, Box<dyn std::error::Error + Send + Sync>> {
        match storage::read::<Vec<Info>>(&["todo", session_id]).await {
            Ok(todos) => Ok(todos),
            Err(_) => Ok(vec![]),
        }
    }
}
