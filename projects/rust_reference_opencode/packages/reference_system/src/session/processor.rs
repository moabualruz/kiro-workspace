use crate::session::message_v2::MessageV2;
use crate::util::log::Log;
use crate::id::id::Identifier;
use crate::session::Session;
use crate::agent::agent::Agent;
use crate::permission::Permission;
use crate::snapshot::Snapshot;
use crate::session::summary::SessionSummary;
use crate::bus::Bus;
use crate::session::retry::session_retry::SessionRetry;
use crate::session::status::session_status::SessionStatus;
use crate::plugin::Plugin;
use crate::provider::provider::Provider;
use crate::session::llm::LLM;
use crate::config::config::Config;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub mod SessionProcessor {
    use super::*;

    const DOOM_LOOP_THRESHOLD: usize = 3;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create(&serde_json::json!({"service": "session.processor"}));
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CreateInput {
        pub assistant_message: MessageV2::Assistant,
        pub session_id: String,
        pub model: Provider::Model,
        pub abort: tokio::sync::watch::Receiver<bool>,
    }

    pub struct Info {
        pub message: MessageV2::Assistant,
        toolcalls: HashMap<String, MessageV2::ToolPart>,
        snapshot: Option<String>,
        blocked: bool,
        attempt: u32,
        session_id: String,
        model: Provider::Model,
        abort: tokio::sync::watch::Receiver<bool>,
    }

    impl Info {
        pub fn part_from_tool_call(&self, tool_call_id: &str) -> Option<&MessageV2::ToolPart> {
            self.toolcalls.get(tool_call_id)
        }
    }

    pub fn create(input: CreateInput) -> Result<Info, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Info {
            message: input.assistant_message,
            toolcalls: HashMap::new(),
            snapshot: None,
            blocked: false,
            attempt: 0,
            session_id: input.session_id,
            model: input.model,
            abort: input.abort,
        })
    }

    impl Info {
        pub async fn process(&mut self, stream_input: LLM::StreamInput) -> Result<&'static str, Box<dyn std::error::Error + Send + Sync>> {
            LOG.info("process", &serde_json::json!({}));
            let config = Config::get().await?;
            let should_break = config.experimental.as_ref()
                .and_then(|e| e.continue_loop_on_deny)
                .unwrap_or(true) != true;

            loop {
                match self.process_stream(&stream_input).await {
                    Ok(_) => {}
                    Err(e) => {
                        LOG.error("process", &serde_json::json!({
                            "error": e.to_string()
                        }));
                        let error = MessageV2::from_error(e.as_ref(), &MessageV2::FromErrorContext {
                            provider_id: self.model.provider_id.clone(),
                        });
                        let retry = SessionRetry::retryable(&error);
                        if let Some(retry_msg) = retry {
                            self.attempt += 1;
                            let api_error = if error["name"] == "APIError" { Some(&error) } else { None };
                            let delay = SessionRetry::delay(self.attempt, api_error);
                            SessionStatus::set(self.session_id.clone(), SessionStatus::Info::Retry {
                                attempt: self.attempt,
                                message: retry_msg,
                                next: std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap()
                                    .as_millis() as u64 + delay,
                            }).await?;
                            let _ = SessionRetry::sleep_ms(delay, self.abort.clone()).await;
                            continue;
                        }
                        self.message.error = Some(serde_json::from_value(error.clone())?);
                        Bus::publish("session.error", &serde_json::json!({
                            "sessionID": self.message.base.session_id,
                            "error": self.message.error
                        })).await?;
                    }
                }

                // Handle snapshot patch after stream
                if let Some(ref snapshot) = self.snapshot {
                    let patch = Snapshot::patch(snapshot).await?;
                    if !patch.files.is_empty() {
                        Session::update_part(&serde_json::json!({
                            "id": Identifier::ascending("part"),
                            "messageID": self.message.base.id,
                            "sessionID": self.session_id,
                            "type": "patch",
                            "hash": patch.hash,
                            "files": patch.files
                        })).await?;
                    }
                    self.snapshot = None;
                }

                // Abort any pending tool calls
                let parts = MessageV2::parts(&self.message.base.id).await?;
                for part in parts {
                    if let MessageV2::Part::Tool(mut tool) = part {
                        if !matches!(tool.state, MessageV2::ToolState::Completed(_) | MessageV2::ToolState::Error(_)) {
                            let now = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_millis() as i64;
                            Session::update_part(&serde_json::json!({
                                ...tool,
                                "state": {
                                    "status": "error",
                                    "error": "Tool execution aborted",
                                    "input": {},
                                    "time": {
                                        "start": now,
                                        "end": now
                                    }
                                }
                            })).await?;
                        }
                    }
                }

                self.message.time.completed = Some(std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as i64);
                Session::update_message(&serde_json::to_value(&self.message)?).await?;

                if self.blocked {
                    return Ok("stop");
                }
                if self.message.error.is_some() {
                    return Ok("stop");
                }
                return Ok("continue");
            }
        }

        async fn process_stream(&mut self, stream_input: &LLM::StreamInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            let config = Config::get().await?;
            let should_break = config.experimental.as_ref()
                .and_then(|e| e.continue_loop_on_deny)
                .unwrap_or(true) != true;

            let mut current_text: Option<MessageV2::TextPart> = None;
            let mut reasoning_map: HashMap<String, MessageV2::ReasoningPart> = HashMap::new();
            
            let stream = LLM::stream(stream_input.clone()).await?;

            // Process stream events
            // Note: This is a simplified version. In real implementation,
            // you would iterate over the async stream of events
            let events = stream["fullStream"].as_array().unwrap_or(&vec![]);
            
            for value in events {
                // Check abort signal
                // self.abort.throwIfAborted() equivalent

                let event_type = value["type"].as_str().unwrap_or("");
                
                match event_type {
                    "start" => {
                        SessionStatus::set(self.session_id.clone(), SessionStatus::Info::Busy).await?;
                    }

                    "reasoning-start" => {
                        let id = value["id"].as_str().unwrap_or("").to_string();
                        if !reasoning_map.contains_key(&id) {
                            let now = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_millis() as i64;
                            reasoning_map.insert(id.clone(), MessageV2::ReasoningPart {
                                base: MessageV2::PartBase {
                                    id: Identifier::ascending("part"),
                                    session_id: self.message.base.session_id.clone(),
                                    message_id: self.message.base.id.clone(),
                                },
                                part_type: "reasoning".to_string(),
                                text: String::new(),
                                time: MessageV2::TimeRange {
                                    start: now,
                                    end: None,
                                },
                                metadata: value.get("providerMetadata")
                                    .and_then(|m| serde_json::from_value(m.clone()).ok()),
                            });
                        }
                    }

                    "reasoning-delta" => {
                        let id = value["id"].as_str().unwrap_or("").to_string();
                        if let Some(part) = reasoning_map.get_mut(&id) {
                            part.text += value["text"].as_str().unwrap_or("");
                            if let Some(metadata) = value.get("providerMetadata") {
                                part.metadata = serde_json::from_value(metadata.clone()).ok();
                            }
                            if !part.text.is_empty() {
                                Session::update_part(&serde_json::json!({
                                    "part": part,
                                    "delta": value["text"]
                                })).await?;
                            }
                        }
                    }

                    "reasoning-end" => {
                        let id = value["id"].as_str().unwrap_or("").to_string();
                        if let Some(mut part) = reasoning_map.remove(&id) {
                            part.text = part.text.trim_end().to_string();
                            let now = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_millis() as i64;
                            part.time.end = Some(now);
                            if let Some(metadata) = value.get("providerMetadata") {
                                part.metadata = serde_json::from_value(metadata.clone()).ok();
                            }
                            Session::update_part(&serde_json::to_value(&part)?).await?;
                        }
                    }

                    "tool-input-start" => {
                        let tool_id = value["id"].as_str().unwrap_or("").to_string();
                        let part_id = self.toolcalls.get(&tool_id)
                            .map(|t| t.base.id.clone())
                            .unwrap_or_else(|| Identifier::ascending("part"));
                        
                        let part = Session::update_part(&serde_json::json!({
                            "id": part_id,
                            "messageID": self.message.base.id,
                            "sessionID": self.message.base.session_id,
                            "type": "tool",
                            "tool": value["toolName"],
                            "callID": tool_id,
                            "state": {
                                "status": "pending",
                                "input": {},
                                "raw": ""
                            }
                        })).await?;
                        self.toolcalls.insert(tool_id, serde_json::from_value(part)?);
                    }

                    "tool-call" => {
                        let tool_call_id = value["toolCallId"].as_str().unwrap_or("").to_string();
                        if let Some(match_part) = self.toolcalls.get(&tool_call_id).cloned() {
                            let now = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_millis() as i64;
                            let part = Session::update_part(&serde_json::json!({
                                ...match_part,
                                "tool": value["toolName"],
                                "state": {
                                    "status": "running",
                                    "input": value["input"],
                                    "time": {
                                        "start": now
                                    }
                                },
                                "metadata": value["providerMetadata"]
                            })).await?;
                            self.toolcalls.insert(tool_call_id.clone(), serde_json::from_value(part)?);

                            // Check for doom loop
                            let parts = MessageV2::parts(&self.message.base.id).await?;
                            let last_three: Vec<_> = parts.iter().rev().take(DOOM_LOOP_THRESHOLD).collect();
                            
                            if last_three.len() == DOOM_LOOP_THRESHOLD {
                                let tool_name = value["toolName"].as_str().unwrap_or("");
                                let input_str = serde_json::to_string(&value["input"]).unwrap_or_default();
                                let all_same = last_three.iter().all(|p| {
                                    if let MessageV2::Part::Tool(t) = p {
                                        t.tool == tool_name &&
                                        !matches!(t.state, MessageV2::ToolState::Pending(_)) &&
                                        serde_json::to_string(&t.state).unwrap_or_default().contains(&input_str)
                                    } else {
                                        false
                                    }
                                });
                                
                                if all_same {
                                    let agent = Agent::get(&self.message.mode).await?;
                                    let permission = agent.permission;
                                    if permission.doom_loop == "ask" {
                                        Permission::ask(&serde_json::json!({
                                            "type": "doom_loop",
                                            "pattern": tool_name,
                                            "sessionID": self.message.base.session_id,
                                            "messageID": self.message.base.id,
                                            "callID": tool_call_id,
                                            "title": format!("Possible doom loop: \"{}\" called {} times with identical arguments", tool_name, DOOM_LOOP_THRESHOLD),
                                            "metadata": {
                                                "tool": tool_name,
                                                "input": value["input"]
                                            }
                                        })).await?;
                                    } else if permission.doom_loop == "deny" {
                                        return Err(format!("You seem to be stuck in a doom loop, please stop repeating the same action").into());
                                    }
                                }
                            }
                        }
                    }

                    "tool-result" => {
                        let tool_call_id = value["toolCallId"].as_str().unwrap_or("").to_string();
                        if let Some(match_part) = self.toolcalls.get(&tool_call_id) {
                            if matches!(match_part.state, MessageV2::ToolState::Running(_)) {
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap()
                                    .as_millis() as i64;
                                Session::update_part(&serde_json::json!({
                                    ...match_part,
                                    "state": {
                                        "status": "completed",
                                        "input": value["input"],
                                        "output": value["output"]["output"],
                                        "metadata": value["output"]["metadata"],
                                        "title": value["output"]["title"],
                                        "time": {
                                            "start": match_part.state.time.start,
                                            "end": now
                                        },
                                        "attachments": value["output"]["attachments"]
                                    }
                                })).await?;
                                self.toolcalls.remove(&tool_call_id);
                            }
                        }
                    }

                    "tool-error" => {
                        let tool_call_id = value["toolCallId"].as_str().unwrap_or("").to_string();
                        if let Some(match_part) = self.toolcalls.get(&tool_call_id) {
                            if matches!(match_part.state, MessageV2::ToolState::Running(_)) {
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap()
                                    .as_millis() as i64;
                                Session::update_part(&serde_json::json!({
                                    ...match_part,
                                    "state": {
                                        "status": "error",
                                        "input": value["input"],
                                        "error": value["error"].to_string(),
                                        "time": {
                                            "start": match_part.state.time.start,
                                            "end": now
                                        }
                                    }
                                })).await?;
                                
                                // Check if this is a permission rejection
                                if value["error"].to_string().contains("RejectedError") {
                                    self.blocked = should_break;
                                }
                                self.toolcalls.remove(&tool_call_id);
                            }
                        }
                    }

                    "error" => {
                        return Err(value["error"].to_string().into());
                    }

                    "start-step" => {
                        self.snapshot = Some(Snapshot::track().await?);
                        Session::update_part(&serde_json::json!({
                            "id": Identifier::ascending("part"),
                            "messageID": self.message.base.id,
                            "sessionID": self.session_id,
                            "snapshot": self.snapshot,
                            "type": "step-start"
                        })).await?;
                    }

                    "finish-step" => {
                        let usage = Session::get_usage(&serde_json::json!({
                            "model": self.model,
                            "usage": value["usage"],
                            "metadata": value["providerMetadata"]
                        }))?;
                        self.message.finish = value["finishReason"].as_str().map(|s| s.to_string());
                        self.message.cost += usage.cost;
                        self.message.tokens = usage.tokens;
                        
                        Session::update_part(&serde_json::json!({
                            "id": Identifier::ascending("part"),
                            "reason": value["finishReason"],
                            "snapshot": Snapshot::track().await?,
                            "messageID": self.message.base.id,
                            "sessionID": self.message.base.session_id,
                            "type": "step-finish",
                            "tokens": usage.tokens,
                            "cost": usage.cost
                        })).await?;
                        
                        Session::update_message(&serde_json::to_value(&self.message)?).await?;
                        
                        if let Some(ref snapshot) = self.snapshot {
                            let patch = Snapshot::patch(snapshot).await?;
                            if !patch.files.is_empty() {
                                Session::update_part(&serde_json::json!({
                                    "id": Identifier::ascending("part"),
                                    "messageID": self.message.base.id,
                                    "sessionID": self.session_id,
                                    "type": "patch",
                                    "hash": patch.hash,
                                    "files": patch.files
                                })).await?;
                            }
                            self.snapshot = None;
                        }
                        
                        SessionSummary::summarize(&SessionSummary::SummarizeInput {
                            session_id: self.session_id.clone(),
                            message_id: self.message.parent_id.clone(),
                        }).await?;
                    }

                    "text-start" => {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as i64;
                        current_text = Some(MessageV2::TextPart {
                            base: MessageV2::PartBase {
                                id: Identifier::ascending("part"),
                                session_id: self.message.base.session_id.clone(),
                                message_id: self.message.base.id.clone(),
                            },
                            part_type: "text".to_string(),
                            text: String::new(),
                            synthetic: None,
                            ignored: None,
                            time: Some(MessageV2::TimeRange {
                                start: now,
                                end: None,
                            }),
                            metadata: value.get("providerMetadata")
                                .and_then(|m| serde_json::from_value(m.clone()).ok()),
                        });
                    }

                    "text-delta" => {
                        if let Some(ref mut text) = current_text {
                            text.text += value["text"].as_str().unwrap_or("");
                            if let Some(metadata) = value.get("providerMetadata") {
                                text.metadata = serde_json::from_value(metadata.clone()).ok();
                            }
                            if !text.text.is_empty() {
                                Session::update_part(&serde_json::json!({
                                    "part": text,
                                    "delta": value["text"]
                                })).await?;
                            }
                        }
                    }

                    "text-end" => {
                        if let Some(ref mut text) = current_text {
                            text.text = text.text.trim_end().to_string();
                            let text_output = Plugin::trigger(
                                "experimental.text.complete",
                                &serde_json::json!({
                                    "sessionID": self.session_id,
                                    "messageID": self.message.base.id,
                                    "partID": text.base.id
                                }),
                                &serde_json::json!({"text": text.text}),
                            ).await?;
                            text.text = text_output["text"].as_str().unwrap_or(&text.text).to_string();
                            let now = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_millis() as i64;
                            text.time = Some(MessageV2::TimeRange {
                                start: now,
                                end: Some(now),
                            });
                            if let Some(metadata) = value.get("providerMetadata") {
                                text.metadata = serde_json::from_value(metadata.clone()).ok();
                            }
                            Session::update_part(&serde_json::to_value(&text)?).await?;
                        }
                        current_text = None;
                    }

                    "finish" => {}

                    _ => {
                        LOG.info("unhandled", value);
                    }
                }
            }

            Ok(())
        }
    }
}
