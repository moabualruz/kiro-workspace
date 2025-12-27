use crate::bus::bus_event::{self, BusEvent, EventDefinition};
use crate::bus::Bus;
use crate::session::Session;
use crate::id::id::Identifier;
use crate::project::instance::Instance;
use crate::provider::provider::Provider;
use crate::session::message_v2::MessageV2;
use serde::{Deserialize, Serialize};
use crate::session::prompt::SessionPrompt;
use crate::flag::flag::Flag;
use crate::util::token::Token;
use crate::util::log::Log;
use crate::session::processor::SessionProcessor;
use crate::util::fn::fn_wrapper;
use crate::agent::agent::Agent;
use crate::plugin::Plugin;
use std::collections::HashMap;

pub mod SessionCompaction {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create(&serde_json::json!({"service": "session.compaction"}));
    }

    pub mod Event {
        use super::*;
        pub const Compacted: EventDefinition = bus_event::define(
            "session.compacted",
            serde_json::json!({
                "sessionID": {"type": "string"}
            }),
        );
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AssistantTokens {
        pub input: i64,
        pub cache: CacheTokens,
        pub output: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CacheTokens {
        pub read: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModelLimit {
        pub context: i64,
        pub output: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Model {
        pub limit: ModelLimit,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct IsOverflowInput {
        pub tokens: AssistantTokens,
        pub model: Model,
    }

    pub fn is_overflow(input: &IsOverflowInput) -> bool {
        if Flag::opencode_disable_autocompact() {
            return false;
        }
        let context = input.model.limit.context;
        if context == 0 {
            return false;
        }
        let count = input.tokens.input + input.tokens.cache.read + input.tokens.output;
        let output = std::cmp::min(input.model.limit.output, SessionPrompt::OUTPUT_TOKEN_MAX).unwrap_or(SessionPrompt::OUTPUT_TOKEN_MAX);
        let usable = context - output;
        count > usable
    }

    pub const PRUNE_MINIMUM: i64 = 20_000;
    pub const PRUNE_PROTECT: i64 = 40_000;

    const PRUNE_PROTECTED_TOOLS: [&str; 1] = ["skill"];

    // goes backwards through parts until there are 40_000 tokens worth of tool
    // calls. then erases output of previous tool calls. idea is to throw away old
    // tool calls that are no longer relevant.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PruneInput {
        pub session_id: String,
    }

    pub async fn prune(input: &PruneInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if Flag::opencode_disable_prune() {
            return Ok(());
        }
        LOG.info("pruning");
        let msgs = Session::messages(&serde_json::json!({"sessionID": &input.session_id})).await?;
        let mut total = 0i64;
        let mut pruned = 0i64;
        let mut to_prune = Vec::new();
        let mut turns = 0;

        'loop_label: for msg_index in (0..msgs.len()).rev() {
            let msg = &msgs[msg_index];
            if msg.info.role == "user" {
                turns += 1;
            }
            if turns < 2 {
                continue;
            }
            if msg.info.role == "assistant" && msg.info.summary {
                break 'loop_label;
            }
            for part_index in (0..msg.parts.len()).rev() {
                let part = &msg.parts[part_index];
                if part.part_type == "tool" && part.state.status == "completed" {
                    if PRUNE_PROTECTED_TOOLS.contains(&part.tool.as_str()) {
                        continue;
                    }

                    if part.state.time.compacted.is_some() {
                        break 'loop_label;
                    }
                    let estimate = Token::estimate(&part.state.output);
                    total += estimate;
                    if total > PRUNE_PROTECT {
                        pruned += estimate;
                        to_prune.push(part.clone());
                    }
                }
            }
        }
        LOG.info("found", &serde_json::json!({"pruned": pruned, "total": total}));
        if pruned > PRUNE_MINIMUM {
            for part in to_prune {
                if part.state.status == "completed" {
                    // part.state.time.compacted = Some(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis() as i64);
                    Session::update_part(&part).await?;
                }
            }
            LOG.info("pruned", &serde_json::json!({"count": to_prune.len()}));
        }
        Ok(())
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ProcessInput {
        pub parent_id: String,
        pub messages: Vec<MessageV2::WithParts>,
        pub session_id: String,
        pub abort: tokio::sync::oneshot::Receiver<()>, // Simplified abort signal
        pub auto: bool,
    }

    pub async fn process(input: ProcessInput) -> Result<&'static str, Box<dyn std::error::Error + Send + Sync>> {
        let user_message = input.messages.iter().rev().find(|m| m.info.id == input.parent_id).unwrap().info.clone(); // as MessageV2::User
        let agent = Agent::get("compaction").await?;
        let model = if let Some(model_ref) = &agent.model {
            Provider::get_model(model_ref.provider_id.clone(), model_ref.model_id.clone()).await?
        } else {
            Provider::get_model(user_message.model.provider_id.clone(), user_message.model.model_id.clone()).await?
        };
        let msg = Session::update_message(&serde_json::json!({
            "id": Identifier::ascending("message"),
            "role": "assistant",
            "parentID": input.parent_id,
            "sessionID": input.session_id,
            "mode": "compaction",
            "agent": "compaction",
            "summary": true,
            "path": {
                "cwd": Instance::directory(),
                "root": Instance::worktree(),
            },
            "cost": 0,
            "tokens": {
                "output": 0,
                "input": 0,
                "reasoning": 0,
                "cache": { "read": 0, "write": 0 },
            },
            "modelID": model.id,
            "providerID": model.provider_id,
            "time": {
                "created": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis() as i64,
            },
        })).await?; // as MessageV2::Assistant
        let processor = SessionProcessor::create(&serde_json::json!({
            "assistantMessage": msg,
            "sessionID": input.session_id,
            "model": model,
            "abort": input.abort,
        }))?;
        // Allow plugins to inject context or replace compaction prompt
        let compacting = Plugin::trigger(
            "experimental.session.compacting",
            &serde_json::json!({"sessionID": input.session_id}),
            &serde_json::json!({"context": [], "prompt": serde_json::Value::Null}),
        ).await?;
        let default_prompt = "Provide a detailed prompt for continuing our conversation above. Focus on information that would be helpful for continuing the conversation, including what we did, what we're doing, which files we're working on, and what we're going to do next considering new session will not have access to our conversation.";
        let prompt_text = compacting.prompt.as_ref().unwrap_or(&serde_json::Value::String(default_prompt.to_string())).as_str().unwrap_or(default_prompt);
        let result = processor.process(&serde_json::json!({
            "user": user_message,
            "agent": agent,
            "abort": input.abort,
            "sessionID": input.session_id,
            "tools": {},
            "system": [],
            "messages": [
                MessageV2::to_model_message(&input.messages),
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "text",
                            "text": prompt_text,
                        },
                    ],
                },
            ],
            "model": model,
        })).await?;

        if result == "continue" && input.auto {
            let continue_msg = Session::update_message(&serde_json::json!({
                "id": Identifier::ascending("message"),
                "role": "user",
                "sessionID": input.session_id,
                "time": {
                    "created": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis() as i64,
                },
                "agent": user_message.agent,
                "model": user_message.model,
            })).await?;
            Session::update_part(&serde_json::json!({
                "id": Identifier::ascending("part"),
                "messageID": continue_msg.id,
                "sessionID": input.session_id,
                "type": "text",
                "synthetic": true,
                "text": "Continue if you have next steps",
                "time": {
                    "start": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis() as i64,
                    "end": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis() as i64,
                },
            })).await?;
        }
        if processor.message.error.is_some() {
            return Ok("stop");
        }
        Bus::publish(&Event::Compacted, &serde_json::json!({"sessionID": input.session_id}));
        Ok("continue")
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CreateInput {
        pub session_id: String,
        pub agent: String,
        pub model: ModelRef,
        pub auto: bool,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModelRef {
        pub provider_id: String,
        pub model_id: String,
    }

    pub async fn create(input: CreateInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let msg = Session::update_message(&serde_json::json!({
            "id": Identifier::ascending("message"),
            "role": "user",
            "model": input.model,
            "sessionID": input.session_id,
            "agent": input.agent,
            "time": {
                "created": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis() as i64,
            },
        })).await?;
        Session::update_part(&serde_json::json!({
            "id": Identifier::ascending("part"),
            "messageID": msg.id,
            "sessionID": msg.session_id,
            "type": "compaction",
            "auto": input.auto,
        })).await?;
        Ok(())
    }
}
