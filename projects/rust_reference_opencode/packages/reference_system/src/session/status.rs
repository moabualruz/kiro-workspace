use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::bus::bus_event;
use crate::bus::Bus;
use crate::project::instance::Instance;

pub mod session_status {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type")]
    pub enum Info {
        #[serde(rename = "idle")]
        Idle,
        #[serde(rename = "retry")]
        Retry { attempt: u32, message: String, next: u64 },
        #[serde(rename = "busy")]
        Busy,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StatusEventData {
        pub session_id: String,
        pub status: Info,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct IdleEventData {
        pub session_id: String,
    }

    lazy_static::lazy_static! {
        static ref STATUS_EVENT: bus_event::EventDefinition = bus_event::define(
            "session.status",
            serde_json::json!({
                "sessionID": {"type": "string"},
                "status": {"$ref": "SessionStatus"}
            })
        );

        static ref IDLE_EVENT: bus_event::EventDefinition = bus_event::define(
            "session.idle",
            serde_json::json!({
                "sessionID": {"type": "string"}
            })
        );
    }

        let state = Instance::state().await?;
        let state_guard = state.lock().await;
        let statuses = state_guard.get("statuses")
            .and_then(|v| v.as_object())
            .unwrap_or(&serde_json::Map::new());

        Ok(statuses.get(session_id)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .or_else(|| Some(Info::Idle)))
    }

    pub async fn list() -> Result<HashMap<String, Info>, Box<dyn std::error::Error + Send + Sync>> {
        let state = Instance::state().await?;
        let state_guard = state.lock().await;
        let statuses = state_guard.get("statuses")
            .and_then(|v| v.as_object())
            .unwrap_or(&serde_json::Map::new());

        let mut result = HashMap::new();
        for (key, value) in statuses {
            if let Ok(status) = serde_json::from_value::<Info>(value.clone()) {
                result.insert(key.clone(), status);
            }
        }

        Ok(result)
    }

    pub async fn set(session_id: String, status: Info) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Publish status event
        Bus::publish("session.status", StatusEventData {
            session_id: session_id.clone(),
            status: status.clone(),
        }).await?;

        if matches!(status, Info::Idle) {
            // Publish deprecated idle event
            Bus::publish("session.idle", IdleEventData {
                session_id: session_id.clone(),
            }).await?;

            // Remove from state
            let state = Instance::state().await?;
            let mut state_guard = state.lock().await;
            if let Some(statuses) = state_guard.get_mut("statuses").and_then(|v| v.as_object_mut()) {
                statuses.remove(&session_id);
            }
        } else {
            // Update state
            let state = Instance::state().await?;
            let mut state_guard = state.lock().await;
            let statuses = state_guard.entry("statuses".to_string())
                .or_insert(serde_json::Value::Object(serde_json::Map::new()))
                .as_object_mut()
                .unwrap();

            statuses.insert(session_id, serde_json::to_value(&status)?);
        }

        Ok(())
    }

    pub async fn get(session_id: &str) -> Result<Option<Info>, Box<dyn std::error::Error + Send + Sync>> {
        let state = Instance::state().await?;
        let state_guard = state.lock().await;
        let statuses = state_guard.get("statuses")
            .and_then(|v| v.as_object())
            .unwrap_or(&serde_json::Map::new());

        Ok(statuses.get(session_id)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .or_else(|| Some(Info::Idle)))
    }
}
