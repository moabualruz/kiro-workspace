use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::bus::bus_event::BusEvent;
use crate::bus::Bus;
use crate::util::log::Log;
use crate::id::id::identifier;
use crate::plugin::Plugin;
use crate::project::instance::Instance;
use crate::util::wildcard::Wildcard;

pub mod permission {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("permission");
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Info {
        pub id: String,
        pub permission_type: String,
        pub pattern: Option<Pattern>,
        pub session_id: String,
        pub message_id: String,
        pub call_id: Option<String>,
        pub title: String,
        pub metadata: HashMap<String, serde_json::Value>,
        pub time: TimeInfo,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TimeInfo {
        pub created: u64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum Pattern {
        Single(String),
        Multiple(Vec<String>),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PermissionEvent {
        pub session_id: String,
        pub permission_id: String,
        pub response: Response,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum Response {
        Once,
        Always,
        Reject,
    }

    #[derive(Debug)]
    pub struct PendingItem {
        pub info: Info,
        pub resolve: Box<dyn FnOnce() + Send + Sync>,
        pub reject: Box<dyn FnOnce(Box<dyn std::error::Error + Send + Sync>) + Send + Sync>,
    }

    #[derive(Debug)]
    pub struct PermissionState {
        pub pending: HashMap<String, HashMap<String, PendingItem>>,
        pub approved: HashMap<String, HashMap<String, bool>>,
    }

    impl PermissionState {
        pub fn new() -> Self {
            PermissionState {
                pending: HashMap::new(),
                approved: HashMap::new(),
            }
        }
    }

    fn to_keys(pattern: Option<&Pattern>, permission_type: &str) -> Vec<String> {
        match pattern {
            None => vec![permission_type.to_string()],
            Some(Pattern::Single(s)) => vec![s.clone()],
            Some(Pattern::Multiple(v)) => v.clone(),
        }
    }

    fn covered(keys: &[String], approved: &HashMap<String, bool>) -> bool {
        keys.iter().all(|k| {
            approved.keys().any(|p| Wildcard::matches(k, p))
        })
    }

    pub async fn ask(input: AskInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        LOG.info("asking", serde_json::json!({
            "sessionID": input.session_id,
            "messageID": input.message_id,
            "toolCallID": input.call_id,
            "pattern": input.pattern
        }));

        // Get state
        let state = Instance::state().await?;
        let mut state_guard = state.lock().await;

        let approved_for_session = state_guard.approved.get(&input.session_id)
            .cloned()
            .unwrap_or_default();

        let keys = to_keys(input.pattern.as_ref(), &input.permission_type);
        if covered(&keys, &approved_for_session) {
            return Ok(());
        }

        let info = Info {
            id: identifier::ascending("permission", None)?,
            permission_type: input.permission_type,
            pattern: input.pattern,
            session_id: input.session_id.clone(),
            message_id: input.message_id,
            call_id: input.call_id,
            title: input.title,
            metadata: input.metadata,
            time: TimeInfo {
                created: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)?
                    .as_millis() as u64,
            },
        };

        // Check plugin response
        let plugin_result = Plugin::trigger("permission.ask", serde_json::json!({
            "status": "ask"
        })).await?;

        if let Some(status) = plugin_result.get("status").and_then(|s| s.as_str()) {
            match status {
                "deny" => {
                    return Err(RejectedError::new(
                        info.session_id,
                        info.id,
                        info.call_id,
                        info.metadata,
                        None,
                    ).into());
                }
                "allow" => {
                    return Ok(());
                }
                _ => {}
            }
        }

        // Add to pending
        let session_pending = state_guard.pending
            .entry(input.session_id.clone())
            .or_insert_with(HashMap::new);

        let (tx, rx) = tokio::sync::oneshot::channel();

        session_pending.insert(info.id.clone(), PendingItem {
            info: info.clone(),
            resolve: Box::new(move || {
                let _ = tx.send(Ok(()));
            }),
            reject: Box::new(move |err| {
                let _ = tx.send(Err(err));
            }),
        });

        // Publish event
        Bus::publish("permission.updated", serde_json::json!(info)).await?;

        // Wait for response
        rx.await?
    }

    pub fn respond(input: RespondInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        LOG.info("response", serde_json::json!(input));

        // Get state
        let state = Instance::state().await?;
        let mut state_guard = state.lock().await;

        if let Some(session_pending) = state_guard.pending.get_mut(&input.session_id) {
            if let Some(item) = session_pending.remove(&input.permission_id) {
                // Publish reply event
                Bus::publish("permission.replied", serde_json::json!({
                    "sessionID": input.session_id,
                    "permissionID": input.permission_id,
                    "response": serde_json::to_string(&input.response)?
                })).await?;

                match input.response {
                    Response::Reject => {
                        (item.reject)(Box::new(RejectedError::new(
                            input.session_id,
                            input.permission_id,
                            item.info.call_id,
                            item.info.metadata,
                            None,
                        )));
                    }
                    Response::Once => {
                        (item.resolve)();
                    }
                    Response::Always => {
                        (item.resolve)();

                        // Add to approved
                        let session_approved = state_guard.approved
                            .entry(input.session_id.clone())
                            .or_insert_with(HashMap::new);

                        let approve_keys = to_keys(item.info.pattern.as_ref(), &item.info.permission_type);
                        for key in approve_keys {
                            session_approved.insert(key, true);
                        }

                        // Check other pending items
                        if let Some(items) = session_pending.clone().iter() {
                            for (id, pending_item) in items {
                                let item_keys = to_keys(pending_item.info.pattern.as_ref(), &pending_item.info.permission_type);
                                if covered(&item_keys, session_approved) {
                                    respond(RespondInput {
                                        session_id: pending_item.info.session_id.clone(),
                                        permission_id: id.clone(),
                                        response: Response::Always,
                                    })?;
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    #[derive(Debug)]
    pub struct RejectedError {
        pub session_id: String,
        pub permission_id: String,
        pub tool_call_id: Option<String>,
        pub metadata: HashMap<String, serde_json::Value>,
        pub reason: Option<String>,
    }

    impl RejectedError {
        pub fn new(
            session_id: String,
            permission_id: String,
            tool_call_id: Option<String>,
            metadata: HashMap<String, serde_json::Value>,
            reason: Option<String>,
        ) -> Self {
            RejectedError {
                session_id,
                permission_id,
                tool_call_id,
                metadata,
                reason,
            }
        }
    }

    impl std::fmt::Display for RejectedError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.reason.as_deref().unwrap_or(
                "The user rejected permission to use this specific tool call. You may try again with different parameters."
            ))
        }
    }

    impl std::error::Error for RejectedError {}

    #[derive(Debug)]
    pub struct AskInput {
        pub permission_type: String,
        pub title: String,
        pub pattern: Option<Pattern>,
        pub call_id: Option<String>,
        pub session_id: String,
        pub message_id: String,
        pub metadata: HashMap<String, serde_json::Value>,
    }

    #[derive(Debug)]
    pub struct RespondInput {
        pub session_id: String,
        pub permission_id: String,
        pub response: Response,
    }
}
