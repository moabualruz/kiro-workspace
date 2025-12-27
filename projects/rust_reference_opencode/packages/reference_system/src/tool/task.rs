use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::broadcast;
use crate::tool::tool::*;
use crate::session::Session;
use crate::bus::Bus;
use crate::session::message_v2::MessageV2;
use crate::id::id::Identifier;
use crate::agent::agent::Agent;
use crate::session::prompt::SessionPrompt;
use crate::util::iife::iife;
use crate::util::defer::defer;
use crate::config::config::Config;

#[derive(Deserialize, Serialize)]
pub struct TaskParameters {
    pub description: String,
    pub prompt: String,
    pub subagent_type: String,
    pub session_id: Option<String>,
    pub command: Option<String>,
}

pub struct TaskTool;

impl ToolInfo for TaskTool {
    type Parameters = TaskParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "task"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let agents = Agent::list().await?
            .into_iter()
            .filter(|a| a.mode != "primary")
            .collect::<Vec<_>>();
        let agents_list = agents
            .iter()
            .map(|a| format!("- {}: {}", a.name, a.description.as_deref().unwrap_or("This subagent should only be called manually by the user.")))
            .collect::<Vec<_>>()
            .join("\n");
        let description = include_str!("task.txt").replace("{agents}", &agents_list);

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "description": {
                    "type": "string",
                    "description": "A short (3-5 words) description of the task"
                },
                "prompt": {
                    "type": "string",
                    "description": "The task for the agent to perform"
                },
                "subagent_type": {
                    "type": "string",
                    "description": "The type of specialized agent to use for this task"
                },
                "session_id": {
                    "type": "string",
                    "description": "Existing Task session to continue"
                },
                "command": {
                    "type": "string",
                    "description": "The command that triggered this task"
                }
            },
            "required": ["description", "prompt", "subagent_type"]
        });

        let execute = Box::new(|params: TaskParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                let agent = Agent::get(&params.subagent_type).await?
                    .ok_or_else(|| format!("Unknown agent type: {} is not a valid agent type", params.subagent_type))?;

                let session = iife(async {
                    if let Some(session_id) = &params.session_id {
                        if let Ok(found) = Session::get(session_id).await {
                            return found;
                        }
                    }

                    Session::create(&ctx.session_id, &format!("{} (@{} subagent)", params.description, agent.name)).await
                }).await?;

                let msg = MessageV2::get(&ctx.session_id, &ctx.message_id).await?;
                if msg.info.role != "assistant" {
                    return Err("Not an assistant message".into());
                }

                ctx.metadata(serde_json::json!({
                    "title": params.description,
                    "metadata": {
                        "sessionId": session.id
                    }
                }));

                let message_id = Identifier::ascending("message");
                let mut parts: HashMap<String, serde_json::Value> = HashMap::new();

                let (tx, mut rx) = broadcast::channel(100);
                let unsub_handle = tokio::spawn(async move {
                    while let Ok(evt) = rx.recv().await {
                        // Handle MessageV2.Event.PartUpdated
                        // This is complex, need to implement event handling
                    }
                });

                let model = agent.model.unwrap_or_else(|| serde_json::json!({
                    "modelID": msg.info.model_id,
                    "providerID": msg.info.provider_id
                }));

                let cancel_tx = tx.clone();
                let abort_handle = ctx.abort.subscribe();
                let cancel_task = tokio::spawn(async move {
                    let _ = abort_handle.recv().await;
                    SessionPrompt::cancel(&session.id).await;
                });

                let _defer_guard = defer(|| {
                    // Remove abort handler
                });

                let prompt_parts = SessionPrompt::resolve_prompt_parts(&params.prompt).await?;

                let config = Config::get().await?;
                let result = SessionPrompt::prompt(serde_json::json!({
                    "messageID": message_id,
                    "sessionID": session.id,
                    "model": model,
                    "agent": agent.name,
                    "tools": {
                        "todowrite": false,
                        "todoread": false,
                        "task": false,
                        // Add other tools...
                    },
                    "parts": prompt_parts
                })).await?;

                unsub_handle.abort();
                cancel_task.abort();

                let messages = Session::messages(&session.id).await?;
                let summary: Vec<serde_json::Value> = messages
                    .into_iter()
                    .filter(|msg| msg.info.role == "assistant")
                    .flat_map(|msg| msg.parts)
                    .filter(|part| part.part_type == "tool")
                    .map(|part| serde_json::json!({
                        "id": part.id,
                        "tool": part.tool,
                        "state": {
                            "status": part.state.status,
                            "title": if part.state.status == "completed" { part.state.title } else { serde_json::Value::Null }
                        }
                    }))
                    .collect();

                let text = result.parts
                    .iter()
                    .rev()
                    .find(|p| p.part_type == "text")
                    .and_then(|p| p.text.as_ref())
                    .unwrap_or("");

                let output = format!("{}\n\n<task_metadata>\nsession_id: {}\n</task_metadata>", text, session.id);

                Ok(ToolResult {
                    title: params.description,
                    metadata: serde_json::json!({
                        "summary": summary,
                        "sessionId": session.id
                    }),
                    output,
                    attachments: None,
                })
            }) as Pin<Box<dyn Future<Output = _> + Send>>
        });

        Ok(ToolDefinition {
            description,
            parameters: parameters_schema,
            execute,
            format_validation_error: None,
        })
    }
}
