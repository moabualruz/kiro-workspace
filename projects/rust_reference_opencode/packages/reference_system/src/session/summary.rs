use crate::provider::provider::Provider;
use serde::{Deserialize, Serialize};
use crate::util::fn_wrapper::fn_wrapper;
use crate::session::Session;
use crate::session::message_v2::MessageV2;
use crate::id::id::Identifier;
use crate::snapshot::Snapshot;
use crate::util::log::Log;
use std::path::Path;
use crate::project::instance::Instance;
use crate::storage::storage::Storage;
use crate::bus::Bus;
use crate::session::llm::LLM;
use crate::agent::agent::Agent;
use std::collections::HashSet;

pub mod SessionSummary {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create(&serde_json::json!({"service": "session.summary"}));
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SummarizeInput {
        pub session_id: String,
        pub message_id: String,
    }

    pub async fn summarize(input: &SummarizeInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let all = Session::messages(&serde_json::json!({"sessionID": &input.session_id})).await?;
        
        // Run both summarizations in parallel
        let session_future = summarize_session(&input.session_id, &all);
        let message_future = summarize_message(&input.message_id, &all);
        
        tokio::try_join!(session_future, message_future)?;
        Ok(())
    }

    async fn summarize_session(session_id: &str, messages: &[MessageV2::WithParts]) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let worktree = Instance::worktree();
        let files: HashSet<String> = messages.iter()
            .flat_map(|x| &x.parts)
            .filter_map(|x| {
                if let MessageV2::Part::Patch(patch) = x {
                    Some(patch.files.clone())
                } else {
                    None
                }
            })
            .flatten()
            .map(|x| {
                Path::new(&x)
                    .strip_prefix(&worktree)
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or(x)
            })
            .collect();
        
        let diffs = compute_diff(messages).await?;
        let diffs: Vec<Snapshot::FileDiff> = diffs.into_iter()
            .filter(|x| files.contains(&x.file))
            .collect();
        
        Session::update(session_id, |draft| {
            draft.summary = Some(Session::Summary {
                additions: diffs.iter().map(|x| x.additions).sum(),
                deletions: diffs.iter().map(|x| x.deletions).sum(),
                files: diffs.len() as i64,
            });
        }).await?;
        
        Storage::write(&["session_diff", session_id], &diffs).await?;
        Bus::publish("session.diff", &serde_json::json!({
            "sessionID": session_id,
            "diff": diffs
        })).await?;
        
        Ok(())
    }

    async fn summarize_message(message_id: &str, messages: &[MessageV2::WithParts]) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let filtered_messages: Vec<MessageV2::WithParts> = messages.iter()
            .filter(|m| {
                let msg_id = match &m.info {
                    MessageV2::Info::User(u) => &u.base.id,
                    MessageV2::Info::Assistant(a) => &a.base.id,
                };
                msg_id == message_id || 
                    (matches!(&m.info, MessageV2::Info::Assistant(a) if &a.parent_id == message_id))
            })
            .cloned()
            .collect();
        
        let msg_with_parts = filtered_messages.iter()
            .find(|m| {
                let msg_id = match &m.info {
                    MessageV2::Info::User(u) => &u.base.id,
                    MessageV2::Info::Assistant(a) => &a.base.id,
                };
                msg_id == message_id
            })
            .cloned();
        
        if msg_with_parts.is_none() {
            return Ok(());
        }
        
        let msg_with_parts = msg_with_parts.unwrap();
        let mut user_msg = match msg_with_parts.info {
            MessageV2::Info::User(u) => u,
            _ => return Ok(()),
        };
        
        let diffs = compute_diff(&filtered_messages).await?;
        user_msg.summary = Some(MessageV2::UserSummary {
            title: user_msg.summary.as_ref().and_then(|s| s.title.clone()),
            body: user_msg.summary.as_ref().and_then(|s| s.body.clone()),
            diffs: diffs.clone(),
        });
        Session::update_message(&serde_json::to_value(&user_msg)?).await?;

        let assistant_msg = filtered_messages.iter()
            .find_map(|m| {
                if let MessageV2::Info::Assistant(a) = &m.info {
                    Some(a.clone())
                } else {
                    None
                }
            });
        
        if assistant_msg.is_none() {
            return Ok(());
        }
        let assistant_msg = assistant_msg.unwrap();
        
        let small = Provider::get_small_model(&assistant_msg.provider_id).await
            .unwrap_or(Provider::get_model(assistant_msg.provider_id.clone(), assistant_msg.model_id.clone()).await?);

        let text_part = msg_with_parts.parts.iter()
            .find_map(|p| {
                if let MessageV2::Part::Text(t) = p {
                    if t.synthetic != Some(true) {
                        return Some(t.clone());
                    }
                }
                None
            });
        
        if let Some(text_part) = text_part {
            if user_msg.summary.as_ref().and_then(|s| s.title.as_ref()).is_none() {
                let agent = Agent::get("title").await?;
                let model = if let Some(ref m) = agent.model {
                    Provider::get_model(m.provider_id.clone(), m.model_id.clone()).await?
                } else {
                    small.clone()
                };
                
                let stream = LLM::stream(LLM::StreamInput {
                    agent: agent.clone(),
                    user: user_msg.clone(),
                    tools: std::collections::HashMap::new(),
                    model,
                    small: Some(true),
                    messages: vec![serde_json::json!({
                        "role": "user",
                        "content": format!(
                            "The following is the text to summarize:\n<text>\n{}\n</text>",
                            text_part.text
                        )
                    })],
                    abort: tokio::sync::oneshot::channel().1,
                    session_id: user_msg.base.session_id.clone(),
                    system: vec![],
                    retries: Some(3),
                }).await?;
                
                let result = stream["text"].as_str().unwrap_or("").to_string();
                LOG.info("title", &serde_json::json!({"title": &result}));
                if let Some(ref mut summary) = user_msg.summary {
                    summary.title = Some(result);
                }
                Session::update_message(&serde_json::to_value(&user_msg)?).await?;
            }
        }

        // Check if there are step-finish parts with reason != "tool-calls"
        let has_final_step = filtered_messages.iter().any(|m| {
            matches!(&m.info, MessageV2::Info::Assistant(_)) &&
            m.parts.iter().any(|p| {
                if let MessageV2::Part::StepFinish(sf) = p {
                    sf.reason != "tool-calls"
                } else {
                    false
                }
            })
        });

        if has_final_step && !diffs.is_empty() {
            // Prune tool outputs for summary
            let mut pruned_messages = filtered_messages.clone();
            for msg in &mut pruned_messages {
                for part in &mut msg.parts {
                    if let MessageV2::Part::Tool(tool) = part {
                        if let MessageV2::ToolState::Completed(ref mut completed) = tool.state {
                            completed.output = "[TOOL OUTPUT PRUNED]".to_string();
                        }
                    }
                }
            }
            
            let summary_agent = Agent::get("summary").await?;
            let model = if let Some(ref m) = summary_agent.model {
                Provider::get_model(m.provider_id.clone(), m.model_id.clone()).await?
            } else {
                small
            };
            
            let mut messages_for_llm = MessageV2::to_model_message(&pruned_messages);
            messages_for_llm.push(serde_json::json!({
                "role": "user",
                "content": "Summarize the above conversation according to your system prompts."
            }));
            
            let stream = LLM::stream(LLM::StreamInput {
                agent: summary_agent,
                user: user_msg.clone(),
                tools: std::collections::HashMap::new(),
                model,
                small: Some(true),
                messages: messages_for_llm,
                abort: tokio::sync::oneshot::channel().1,
                session_id: user_msg.base.session_id.clone(),
                system: vec![],
                retries: Some(3),
            }).await?;
            
            let result = stream["text"].as_str().unwrap_or("").to_string();
            if !result.is_empty() {
                if let Some(ref mut summary) = user_msg.summary {
                    summary.body = Some(result);
                }
            }
            Session::update_message(&serde_json::to_value(&user_msg)?).await?;
        }
        
        Ok(())
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DiffInput {
        pub session_id: String,
        pub message_id: Option<String>,
    }

    pub async fn diff(input: &DiffInput) -> Result<Vec<Snapshot::FileDiff>, Box<dyn std::error::Error + Send + Sync>> {
        Storage::read::<Vec<Snapshot::FileDiff>>(&["session_diff", &input.session_id])
            .await
            .unwrap_or(vec![])
    }

    async fn compute_diff(messages: &[MessageV2::WithParts]) -> Result<Vec<Snapshot::FileDiff>, Box<dyn std::error::Error + Send + Sync>> {
        let mut from: Option<String> = None;
        let mut to: Option<String> = None;

        // scan assistant messages to find earliest from and latest to snapshot
        for item in messages {
            if from.is_none() {
                for part in &item.parts {
                    if let MessageV2::Part::StepStart(step_start) = part {
                        if let Some(ref snapshot) = step_start.snapshot {
                            from = Some(snapshot.clone());
                            break;
                        }
                    }
                }
            }

            for part in &item.parts {
                if let MessageV2::Part::StepFinish(step_finish) = part {
                    if let Some(ref snapshot) = step_finish.snapshot {
                        to = Some(snapshot.clone());
                        break;
                    }
                }
            }
        }

        if let (Some(from), Some(to)) = (from, to) {
            return Snapshot::diff_full(&from, &to).await;
        }
        Ok(vec![])
    }
}
