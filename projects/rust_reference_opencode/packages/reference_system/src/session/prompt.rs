use std::path::Path;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::id::id::Identifier;
use crate::session::message_v2::MessageV2;
use crate::util::log::Log;
use crate::session::revert::SessionRevert;
use crate::session::Session;
use crate::agent::agent::Agent;
use crate::provider::provider::Provider;
use crate::session::compaction::SessionCompaction;
use crate::project::instance::Instance;
use crate::bus::Bus;
use crate::provider::transform::ProviderTransform;
use crate::session::system::SystemPrompt;
use crate::plugin::Plugin;
use crate::util::defer::defer;
use crate::tool::registry::ToolRegistry;
use crate::util::wildcard::Wildcard;
use crate::mcp::MCP;
use crate::lsp::LSP;
use crate::tool::read::ReadTool;
use crate::tool::ls::ListTool;
use crate::file::time::FileTime;
use crate::flag::flag::Flag;
use crate::command::Command;
use crate::config::markdown::ConfigMarkdown;
use crate::session::summary::SessionSummary;
use crate::util::fn_wrapper::fn_wrapper;
use crate::session::processor::SessionProcessor;
use crate::tool::task::TaskTool;
use crate::session::status::session_status::SessionStatus;
use crate::session::llm::LLM;
use crate::util::iife::iife;
use crate::shell::shell::Shell;
use tokio::sync::Mutex;
use std::sync::Arc;

pub mod SessionPrompt {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create(&serde_json::json!({"service": "session.prompt"}));
    }

    pub const OUTPUT_TOKEN_MAX: i64 = if let Some(max) = Flag::opencode_experimental_output_token_max() { max } else { 32_000 };

    const PROMPT_PLAN: &str = include_str!("prompt/plan.txt");
    const BUILD_SWITCH: &str = include_str!("prompt/build-switch.txt");
    const MAX_STEPS: &str = include_str!("prompt/max-steps.txt");

    #[derive(Debug, Clone)]
    pub struct SessionState {
        pub abort: tokio::sync::watch::Sender<bool>,
        pub callbacks: Vec<tokio::sync::oneshot::Sender<MessageV2::WithParts>>,
    }

    lazy_static::lazy_static! {
        static ref STATE: Arc<Mutex<HashMap<String, SessionState>>> = Arc::new(Mutex::new(HashMap::new()));
    }

    pub fn assert_not_busy(session_id: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let state = STATE.blocking_lock();
        if state.contains_key(session_id) {
            return Err(format!("Session {} is busy", session_id).into());
        }
        Ok(())
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PromptInput {
        pub session_id: String,
        pub message_id: Option<String>,
        pub model: Option<ModelRef>,
        pub agent: Option<String>,
        pub no_reply: Option<bool>,
        pub tools: Option<HashMap<String, bool>>,
        pub system: Option<String>,
        pub parts: Vec<PartInput>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModelRef {
        pub provider_id: String,
        pub model_id: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type")]
    pub enum PartInput {
        #[serde(rename = "text")]
        Text { id: Option<String>, text: String, synthetic: Option<bool>, ignored: Option<bool> },
        #[serde(rename = "file")]
        File { id: Option<String>, mime: String, filename: Option<String>, url: String, source: Option<serde_json::Value> },
        #[serde(rename = "agent")]
        Agent { id: Option<String>, name: String, source: Option<serde_json::Value> },
        #[serde(rename = "subtask")]
        Subtask { id: Option<String>, prompt: String, description: String, agent: String, command: Option<String> },
    }

    pub async fn prompt(input: &PromptInput) -> Result<MessageV2::WithParts, Box<dyn std::error::Error + Send + Sync>> {
        let session = Session::get(&input.session_id).await?;
        SessionRevert::cleanup(&session).await?;

        let message = create_user_message(input).await?;
        Session::touch(&input.session_id).await?;

        if input.no_reply == Some(true) {
            return Ok(message);
        }

        prompt_loop(&input.session_id).await
    }

    pub async fn resolve_prompt_parts(template: &str) -> Result<Vec<PartInput>, Box<dyn std::error::Error + Send + Sync>> {
        let mut parts: Vec<PartInput> = vec![
            PartInput::Text {
                id: None,
                text: template.to_string(),
                synthetic: None,
                ignored: None,
            },
        ];
        
        let files = ConfigMarkdown::files(template);
        let mut seen = std::collections::HashSet::new();
        
        for m in files {
            let name = &m[1];
            if seen.contains(name) {
                continue;
            }
            seen.insert(name.clone());
            
            let home = std::env::var("HOME").unwrap_or_default();
            let worktree = Instance::worktree().await?;
            
            let filepath = if name.starts_with("~/") {
                format!("{}/{}", home, &name[2..])
            } else {
                Path::new(&worktree).join(name).to_string_lossy().to_string()
            };

            let stats = tokio::fs::metadata(&filepath).await.ok();
            if stats.is_none() {
                if let Ok(agent) = Agent::get(name).await {
                    parts.push(PartInput::Agent {
                        id: None,
                        name: agent.name,
                        source: None,
                    });
                }
                continue;
            }

            let stats = stats.unwrap();
            if stats.is_dir() {
                parts.push(PartInput::File {
                    id: None,
                    url: format!("file://{}", filepath),
                    filename: Some(name.clone()),
                    mime: "application/x-directory".to_string(),
                    source: None,
                });
                continue;
            }

            parts.push(PartInput::File {
                id: None,
                url: format!("file://{}", filepath),
                filename: Some(name.clone()),
                mime: "text/plain".to_string(),
                source: None,
            });
        }
        
        Ok(parts)
    }

    fn start(session_id: &str) -> Option<tokio::sync::watch::Receiver<bool>> {
        let mut state = STATE.blocking_lock();
        if state.contains_key(session_id) {
            return None;
        }
        let (tx, rx) = tokio::sync::watch::channel(false);
        state.insert(session_id.to_string(), SessionState {
            abort: tx,
            callbacks: Vec::new(),
        });
        Some(rx)
    }

    pub fn cancel(session_id: &str) {
        LOG.info("cancel", &serde_json::json!({"sessionID": session_id}));
        let mut state = STATE.blocking_lock();
        if let Some(session_state) = state.remove(session_id) {
            let _ = session_state.abort.send(true);
            // Callbacks are dropped, which will cause them to error
        }
        let _ = SessionStatus::set(session_id.to_string(), SessionStatus::Info::Idle);
    }

    pub async fn prompt_loop(session_id: &str) -> Result<MessageV2::WithParts, Box<dyn std::error::Error + Send + Sync>> {
        let abort = match start(session_id) {
            Some(rx) => rx,
            None => {
                // Already running, wait for result
                let (tx, rx) = tokio::sync::oneshot::channel();
                {
                    let mut state = STATE.lock().await;
                    if let Some(session_state) = state.get_mut(session_id) {
                        session_state.callbacks.push(tx);
                    }
                }
                return rx.await.map_err(|_| "Session cancelled".into());
            }
        };

        // Ensure cleanup on exit
        let _cleanup = defer(|| cancel(session_id));

        let mut step = 0;
        loop {
            SessionStatus::set(session_id.to_string(), SessionStatus::Info::Busy).await?;
            LOG.info("loop", &serde_json::json!({"step": step, "sessionID": session_id}));
            
            if *abort.borrow() {
                break;
            }

            let msgs = MessageV2::filter_compacted(MessageV2::stream(session_id).await?).await?;

            let mut last_user: Option<MessageV2::User> = None;
            let mut last_assistant: Option<MessageV2::Assistant> = None;
            let mut last_finished: Option<MessageV2::Assistant> = None;
            let mut tasks: Vec<serde_json::Value> = Vec::new();

            for msg in msgs.iter().rev() {
                match &msg.info {
                    MessageV2::Info::User(u) if last_user.is_none() => {
                        last_user = Some(u.clone());
                    }
                    MessageV2::Info::Assistant(a) if last_assistant.is_none() => {
                        last_assistant = Some(a.clone());
                    }
                    MessageV2::Info::Assistant(a) if last_finished.is_none() && a.finish.is_some() => {
                        last_finished = Some(a.clone());
                    }
                    _ => {}
                }
                if last_user.is_some() && last_finished.is_some() {
                    break;
                }
                
                if last_finished.is_none() {
                    for part in &msg.parts {
                        match part {
                            MessageV2::Part::Compaction(_) | MessageV2::Part::Subtask(_) => {
                                tasks.push(serde_json::to_value(part)?);
                            }
                            _ => {}
                        }
                    }
                }
            }

            let last_user = last_user.ok_or("No user message found in stream")?;

            // Check if we should exit the loop
            if let Some(ref finished) = last_finished {
                if let Some(ref finish_reason) = finished.finish {
                    if !["tool-calls", "unknown"].contains(&finish_reason.as_str()) 
                        && last_user.base.id < finished.base.id {
                        LOG.info("exiting loop", &serde_json::json!({"sessionID": session_id}));
                        break;
                    }
                }
            }

            step += 1;
            
            if step == 1 {
                let session = Session::get(session_id).await?;
                // ensure_title call (async, non-blocking)
                let _ = ensure_title(&EnsureTitleInput {
                    session,
                    model_id: last_user.model.model_id.clone(),
                    provider_id: last_user.model.provider_id.clone(),
                    message: msgs.iter().find(|m| matches!(&m.info, MessageV2::Info::User(_))).cloned(),
                    history: msgs.clone(),
                }).await;
            }

            let model = Provider::get_model(last_user.model.provider_id.clone(), last_user.model.model_id.clone()).await?;
            let task = tasks.pop();

            // Handle subtask
            if let Some(ref task_val) = task {
                if task_val["type"] == "subtask" {
                    // Process subtask - simplified
                    continue;
                }
            }

            // Handle compaction
            if let Some(ref task_val) = task {
                if task_val["type"] == "compaction" {
                    let result = SessionCompaction::process(SessionCompaction::ProcessInput {
                        messages: msgs.clone(),
                        parent_id: last_user.base.id.clone(),
                        abort: tokio::sync::oneshot::channel().1,
                        session_id: session_id.to_string(),
                        auto: task_val["auto"].as_bool().unwrap_or(false),
                    }).await?;
                    if result == "stop" {
                        break;
                    }
                    continue;
                }
            }

            // Check for context overflow
            if let Some(ref finished) = last_finished {
                if finished.summary != Some(true) {
                    let overflow_input = SessionCompaction::IsOverflowInput {
                        tokens: SessionCompaction::AssistantTokens {
                            input: finished.tokens.input,
                            cache: SessionCompaction::CacheTokens {
                                read: finished.tokens.cache.read,
                            },
                            output: finished.tokens.output,
                        },
                        model: SessionCompaction::Model {
                            limit: SessionCompaction::ModelLimit {
                                context: model.limit.context,
                                output: model.limit.output,
                            },
                        },
                    };
                    if SessionCompaction::is_overflow(&overflow_input) {
                        SessionCompaction::create(SessionCompaction::CreateInput {
                            session_id: session_id.to_string(),
                            agent: last_user.agent.clone(),
                            model: SessionCompaction::ModelRef {
                                provider_id: last_user.model.provider_id.clone(),
                                model_id: last_user.model.model_id.clone(),
                            },
                            auto: true,
                        }).await?;
                        continue;
                    }
                }
            }

            // Normal processing
            let agent = Agent::get(&last_user.agent).await?;
            let max_steps = agent.max_steps.unwrap_or(i32::MAX);
            let is_last_step = step >= max_steps;
            
            let msgs = insert_reminders(&msgs, &agent);

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis() as i64;

            let mut processor = SessionProcessor::create(SessionProcessor::CreateInput {
                assistant_message: MessageV2::Assistant {
                    base: MessageV2::MessageBase {
                        id: Identifier::ascending("message"),
                        session_id: session_id.to_string(),
                    },
                    role: "assistant".to_string(),
                    time: MessageV2::AssistantTime {
                        created: now,
                        completed: None,
                    },
                    error: None,
                    parent_id: last_user.base.id.clone(),
                    model_id: model.id.clone(),
                    provider_id: model.provider_id.clone(),
                    mode: agent.name.clone(),
                    agent: agent.name.clone(),
                    path: MessageV2::AssistantPath {
                        cwd: Instance::directory().await?,
                        root: Instance::worktree().await?,
                    },
                    summary: None,
                    cost: 0.0,
                    tokens: MessageV2::AssistantTokens {
                        input: 0,
                        output: 0,
                        reasoning: 0,
                        cache: MessageV2::CacheTokens { read: 0, write: 0 },
                    },
                    finish: None,
                },
                session_id: session_id.to_string(),
                model: model.clone(),
                abort: abort.clone(),
            })?;

            let tools = resolve_tools(&ResolveToolsInput {
                agent: agent.clone(),
                model: model.clone(),
                session_id: session_id.to_string(),
                tools: last_user.tools.clone(),
            }).await?;

            if step == 1 {
                let _ = SessionSummary::summarize(&SessionSummary::SummarizeInput {
                    session_id: session_id.to_string(),
                    message_id: last_user.base.id.clone(),
                }).await;
            }

            let session_messages = msgs.clone();
            let _ = Plugin::trigger("experimental.chat.messages.transform", &serde_json::json!({}), &serde_json::json!({"messages": session_messages})).await;

            let mut messages = MessageV2::to_model_message(&session_messages);
            if is_last_step {
                messages.push(serde_json::json!({
                    "role": "assistant",
                    "content": MAX_STEPS
                }));
            }

            let system_env = SystemPrompt::environment().await?;
            let system_custom = SystemPrompt::custom().await?;
            let system: Vec<String> = system_env.into_iter().chain(system_custom.into_iter()).collect();

            let result = processor.process(LLM::StreamInput {
                user: last_user.clone(),
                agent: agent.clone(),
                abort: abort.clone(),
                session_id: session_id.to_string(),
                system,
                messages,
                tools,
                model: model.clone(),
                small: None,
                retries: None,
            }).await?;

            if result == "stop" {
                break;
            }
        }

        // Prune and return last message
        let _ = SessionCompaction::prune(&SessionCompaction::PruneInput {
            session_id: session_id.to_string(),
        }).await;

        let stream = MessageV2::stream(session_id).await?;
        for item in stream {
            if matches!(&item.info, MessageV2::Info::User(_)) {
                continue;
            }
            
            // Notify any waiting callbacks
            let mut state = STATE.lock().await;
            if let Some(session_state) = state.get_mut(session_id) {
                for callback in session_state.callbacks.drain(..) {
                    let _ = callback.send(item.clone());
                }
            }
            
            return Ok(item);
        }
        
        Err("Impossible".into())
    }

    async fn last_model(session_id: &str) -> Result<ModelRef, Box<dyn std::error::Error + Send + Sync>> {
        let stream = MessageV2::stream(session_id).await?;
        for item in stream {
            if let MessageV2::Info::User(u) = &item.info {
                return Ok(ModelRef {
                    provider_id: u.model.provider_id.clone(),
                    model_id: u.model.model_id.clone(),
                });
            }
        }
        let default = Provider::default_model().await?;
        Ok(ModelRef {
            provider_id: default.provider_id,
            model_id: default.id,
        })
    }

    #[derive(Debug, Clone)]
    pub struct ResolveToolsInput {
        pub agent: Agent::Info,
        pub model: Provider::Model,
        pub session_id: String,
        pub tools: Option<HashMap<String, bool>>,
    }

    async fn resolve_tools(input: &ResolveToolsInput) -> Result<HashMap<String, serde_json::Value>, Box<dyn std::error::Error + Send + Sync>> {
        let mut tools: HashMap<String, serde_json::Value> = HashMap::new();
        
        let mut enabled_tools = input.agent.tools.clone();
        let registry_enabled = ToolRegistry::enabled(&input.agent).await?;
        for (k, v) in registry_enabled.as_object().unwrap_or(&serde_json::Map::new()) {
            enabled_tools.insert(k.clone(), v.clone());
        }
        if let Some(ref user_tools) = input.tools {
            for (k, v) in user_tools {
                enabled_tools.insert(k.clone(), serde_json::Value::Bool(*v));
            }
        }

        let registry_tools = ToolRegistry::tools(&input.model.provider_id, &input.agent).await?;
        for item in registry_tools {
            if Wildcard::all(&item.id, &enabled_tools) == false {
                continue;
            }
            let schema = ProviderTransform::schema(&input.model, &item.parameters);
            tools.insert(item.id.clone(), serde_json::json!({
                "id": item.id,
                "description": item.description,
                "inputSchema": schema
            }));
        }

        // Add MCP tools
        let mcp_tools = MCP::tools().await?;
        for (key, item) in mcp_tools {
            if Wildcard::all(&key, &enabled_tools) == false {
                continue;
            }
            tools.insert(key, item);
        }

        Ok(tools)
    }

    async fn create_user_message(input: &PromptInput) -> Result<MessageV2::WithParts, Box<dyn std::error::Error + Send + Sync>> {
        let agent = Agent::get(input.agent.as_ref().unwrap_or(&Agent::default_agent().await?)).await?;
        
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis() as i64;
        
        let model = input.model.clone().or(agent.model.clone())
            .unwrap_or(last_model(&input.session_id).await?);

        let info = MessageV2::User {
            base: MessageV2::MessageBase {
                id: input.message_id.clone().unwrap_or_else(|| Identifier::ascending("message")),
                session_id: input.session_id.clone(),
            },
            role: "user".to_string(),
            time: MessageV2::UserTime { created: now },
            summary: None,
            agent: agent.name.clone(),
            model: MessageV2::UserModel {
                provider_id: model.provider_id.clone(),
                model_id: model.model_id.clone(),
            },
            system: input.system.clone(),
            tools: input.tools.clone(),
        };

        // Process parts
        let mut parts: Vec<MessageV2::Part> = Vec::new();
        for part in &input.parts {
            let processed = process_input_part(part, &info, &input.session_id).await?;
            parts.extend(processed);
        }

        // Trigger plugin
        let _ = Plugin::trigger(
            "chat.message",
            &serde_json::json!({
                "sessionID": input.session_id,
                "agent": input.agent,
                "model": input.model,
                "messageID": input.message_id
            }),
            &serde_json::json!({
                "message": info,
                "parts": parts
            }),
        ).await;

        Session::update_message(&serde_json::to_value(&info)?).await?;
        for part in &parts {
            Session::update_part(&serde_json::to_value(part)?).await?;
        }

        Ok(MessageV2::WithParts {
            info: MessageV2::Info::User(info),
            parts,
        })
    }

    async fn process_input_part(
        part: &PartInput,
        info: &MessageV2::User,
        session_id: &str,
    ) -> Result<Vec<MessageV2::Part>, Box<dyn std::error::Error + Send + Sync>> {
        match part {
            PartInput::Text { id, text, synthetic, ignored } => {
                Ok(vec![MessageV2::Part::Text(MessageV2::TextPart {
                    base: MessageV2::PartBase {
                        id: id.clone().unwrap_or_else(|| Identifier::ascending("part")),
                        session_id: session_id.to_string(),
                        message_id: info.base.id.clone(),
                    },
                    part_type: "text".to_string(),
                    text: text.clone(),
                    synthetic: *synthetic,
                    ignored: *ignored,
                    time: None,
                    metadata: None,
                })])
            }
            PartInput::File { id, mime, filename, url, source } => {
                // Simplified file handling
                Ok(vec![MessageV2::Part::File(MessageV2::FilePart {
                    base: MessageV2::PartBase {
                        id: id.clone().unwrap_or_else(|| Identifier::ascending("part")),
                        session_id: session_id.to_string(),
                        message_id: info.base.id.clone(),
                    },
                    part_type: "file".to_string(),
                    mime: mime.clone(),
                    filename: filename.clone(),
                    url: url.clone(),
                    source: source.clone().and_then(|s| serde_json::from_value(s).ok()),
                })])
            }
            PartInput::Agent { id, name, source } => {
                Ok(vec![MessageV2::Part::Agent(MessageV2::AgentPart {
                    base: MessageV2::PartBase {
                        id: id.clone().unwrap_or_else(|| Identifier::ascending("part")),
                        session_id: session_id.to_string(),
                        message_id: info.base.id.clone(),
                    },
                    part_type: "agent".to_string(),
                    name: name.clone(),
                    source: source.clone().and_then(|s| serde_json::from_value(s).ok()),
                })])
            }
            PartInput::Subtask { id, prompt, description, agent, command } => {
                Ok(vec![MessageV2::Part::Subtask(MessageV2::SubtaskPart {
                    base: MessageV2::PartBase {
                        id: id.clone().unwrap_or_else(|| Identifier::ascending("part")),
                        session_id: session_id.to_string(),
                        message_id: info.base.id.clone(),
                    },
                    part_type: "subtask".to_string(),
                    prompt: prompt.clone(),
                    description: description.clone(),
                    agent: agent.clone(),
                    command: command.clone(),
                })])
            }
        }
    }

    fn insert_reminders(messages: &[MessageV2::WithParts], agent: &Agent::Info) -> Vec<MessageV2::WithParts> {
        let mut messages = messages.to_vec();
        
        if let Some(user_msg) = messages.iter_mut().rev().find(|m| matches!(&m.info, MessageV2::Info::User(_))) {
            if let MessageV2::Info::User(ref user_info) = user_msg.info {
                if agent.name == "plan" {
                    user_msg.parts.push(MessageV2::Part::Text(MessageV2::TextPart {
                        base: MessageV2::PartBase {
                            id: Identifier::ascending("part"),
                            session_id: user_info.base.session_id.clone(),
                            message_id: user_info.base.id.clone(),
                        },
                        part_type: "text".to_string(),
                        text: PROMPT_PLAN.to_string(),
                        synthetic: Some(true),
                        ignored: None,
                        time: None,
                        metadata: None,
                    }));
                }

                let was_plan = messages.iter().any(|m| {
                    matches!(&m.info, MessageV2::Info::Assistant(a) if a.agent == "plan")
                });

                if was_plan && agent.name == "build" {
                    user_msg.parts.push(MessageV2::Part::Text(MessageV2::TextPart {
                        base: MessageV2::PartBase {
                            id: Identifier::ascending("part"),
                            session_id: user_info.base.session_id.clone(),
                            message_id: user_info.base.id.clone(),
                        },
                        part_type: "text".to_string(),
                        text: BUILD_SWITCH.to_string(),
                        synthetic: Some(true),
                        ignored: None,
                        time: None,
                        metadata: None,
                    }));
                }
            }
        }

        messages
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ShellInput {
        pub session_id: String,
        pub agent: String,
        pub model: Option<ModelRef>,
        pub command: String,
    }

    pub async fn shell(input: &ShellInput) -> Result<MessageV2::WithParts, Box<dyn std::error::Error + Send + Sync>> {
        let abort = start(&input.session_id).ok_or("Session is busy")?;
        let _cleanup = defer(|| cancel(&input.session_id));

        let session = Session::get(&input.session_id).await?;
        if session.revert.is_some() {
            SessionRevert::cleanup(&session).await?;
        }

        let agent = Agent::get(&input.agent).await?;
        let model = input.model.clone().or(agent.model.clone())
            .unwrap_or(last_model(&input.session_id).await?);

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_millis() as i64;

        // Create user message
        let user_msg = MessageV2::User {
            base: MessageV2::MessageBase {
                id: Identifier::ascending("message"),
                session_id: input.session_id.clone(),
            },
            role: "user".to_string(),
            time: MessageV2::UserTime { created: now },
            summary: None,
            agent: input.agent.clone(),
            model: MessageV2::UserModel {
                provider_id: model.provider_id.clone(),
                model_id: model.model_id.clone(),
            },
            system: None,
            tools: None,
        };
        Session::update_message(&serde_json::to_value(&user_msg)?).await?;

        // Create assistant message and tool part
        let assistant_msg = MessageV2::Assistant {
            base: MessageV2::MessageBase {
                id: Identifier::ascending("message"),
                session_id: input.session_id.clone(),
            },
            role: "assistant".to_string(),
            time: MessageV2::AssistantTime { created: now, completed: None },
            error: None,
            parent_id: user_msg.base.id.clone(),
            model_id: model.model_id.clone(),
            provider_id: model.provider_id.clone(),
            mode: input.agent.clone(),
            agent: input.agent.clone(),
            path: MessageV2::AssistantPath {
                cwd: Instance::directory().await?,
                root: Instance::worktree().await?,
            },
            summary: None,
            cost: 0.0,
            tokens: MessageV2::AssistantTokens {
                input: 0,
                output: 0,
                reasoning: 0,
                cache: MessageV2::CacheTokens { read: 0, write: 0 },
            },
            finish: None,
        };
        Session::update_message(&serde_json::to_value(&assistant_msg)?).await?;

        // Execute shell command
        let shell_path = Shell::preferred();
        let output = std::process::Command::new(&shell_path)
            .args(&["-c", &input.command])
            .current_dir(Instance::directory().await?)
            .output()?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let combined_output = format!("{}{}", stdout, stderr);

        let tool_part = MessageV2::ToolPart {
            base: MessageV2::PartBase {
                id: Identifier::ascending("part"),
                session_id: input.session_id.clone(),
                message_id: assistant_msg.base.id.clone(),
            },
            part_type: "tool".to_string(),
            call_id: ulid::Ulid::new().to_string(),
            tool: "bash".to_string(),
            state: MessageV2::ToolState::Completed(MessageV2::ToolStateCompleted {
                status: "completed".to_string(),
                input: [("command".to_string(), serde_json::Value::String(input.command.clone()))].into_iter().collect(),
                output: combined_output.clone(),
                title: String::new(),
                metadata: HashMap::new(),
                time: MessageV2::ToolStateCompletedTime {
                    start: now,
                    end: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)?
                        .as_millis() as i64,
                    compacted: None,
                },
                attachments: None,
            }),
            metadata: None,
        };
        Session::update_part(&serde_json::to_value(&tool_part)?).await?;

        Ok(MessageV2::WithParts {
            info: MessageV2::Info::Assistant(assistant_msg),
            parts: vec![MessageV2::Part::Tool(tool_part)],
        })
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CommandInput {
        pub message_id: Option<String>,
        pub session_id: String,
        pub agent: Option<String>,
        pub model: Option<String>,
        pub arguments: String,
        pub command: String,
    }

    pub async fn command(input: &CommandInput) -> Result<MessageV2::WithParts, Box<dyn std::error::Error + Send + Sync>> {
        LOG.info("command", &serde_json::to_value(input)?);
        let command = Command::get(&input.command).await?;
        let agent_name = command.agent.clone()
            .or(input.agent.clone())
            .unwrap_or(Agent::default_agent().await?);

        // Parse arguments
        let args: Vec<String> = input.arguments
            .split_whitespace()
            .map(|s| s.trim_matches(|c| c == '"' || c == '\'').to_string())
            .collect();

        // Replace placeholders in template
        let mut template = command.template.clone();
        for (i, arg) in args.iter().enumerate() {
            template = template.replace(&format!("${}", i + 1), arg);
        }
        template = template.replace("$ARGUMENTS", &input.arguments);

        // Execute shell commands if present
        let shell_matches = ConfigMarkdown::shell(&template);
        for (_, cmd) in shell_matches {
            let output = std::process::Command::new("sh")
                .args(&["-c", &cmd])
                .output()?;
            let result = String::from_utf8_lossy(&output.stdout).to_string();
            template = template.replacen(&format!("!`{}`", cmd), &result, 1);
        }
        template = template.trim().to_string();

        // Resolve model
        let model = if let Some(ref model_str) = command.model {
            Provider::parse_model(model_str)?
        } else if let Some(ref cmd_agent) = command.agent {
            let agent = Agent::get(cmd_agent).await?;
            agent.model.unwrap_or(last_model(&input.session_id).await?)
        } else if let Some(ref model_str) = input.model {
            Provider::parse_model(model_str)?
        } else {
            last_model(&input.session_id).await?
        };

        // Resolve parts
        let agent = Agent::get(&agent_name).await?;
        let parts = if (agent.mode == Some("subagent".to_string()) && command.subtask != Some(false)) || command.subtask == Some(true) {
            let prompt_parts = resolve_prompt_parts(&template).await?;
            let text = prompt_parts.iter().find_map(|p| {
                if let PartInput::Text { text, .. } = p {
                    Some(text.clone())
                } else {
                    None
                }
            }).unwrap_or_default();
            
            vec![PartInput::Subtask {
                id: None,
                agent: agent.name.clone(),
                description: command.description.unwrap_or_default(),
                command: Some(input.command.clone()),
                prompt: text,
            }]
        } else {
            resolve_prompt_parts(&template).await?
        };

        let result = prompt(&PromptInput {
            session_id: input.session_id.clone(),
            message_id: input.message_id.clone(),
            model: Some(model),
            agent: Some(agent_name.clone()),
            no_reply: None,
            tools: None,
            system: None,
            parts,
        }).await?;

        let result_id = match &result.info {
            MessageV2::Info::User(u) => u.base.id.clone(),
            MessageV2::Info::Assistant(a) => a.base.id.clone(),
        };

        Bus::publish("command.executed", &serde_json::json!({
            "name": input.command,
            "sessionID": input.session_id,
            "arguments": input.arguments,
            "messageID": result_id
        })).await?;

        Ok(result)
    }

    #[derive(Debug, Clone)]
    pub struct EnsureTitleInput {
        pub session: Session::Info,
        pub message: Option<MessageV2::WithParts>,
        pub history: Vec<MessageV2::WithParts>,
        pub provider_id: String,
        pub model_id: String,
    }

    async fn ensure_title(input: &EnsureTitleInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if input.session.parent_id.is_some() {
            return Ok(());
        }
        if !Session::is_default_title(&input.session.title) {
            return Ok(());
        }
        
        let non_synthetic_user_count = input.history.iter()
            .filter(|m| {
                if let MessageV2::Info::User(_) = &m.info {
                    !m.parts.iter().all(|p| {
                        if let MessageV2::Part::Text(t) = p {
                            t.synthetic == Some(true)
                        } else {
                            false
                        }
                    })
                } else {
                    false
                }
            })
            .count();
        
        if non_synthetic_user_count != 1 {
            return Ok(());
        }

        let agent = Agent::get("title").await?;
        
        let model = if let Some(ref m) = agent.model {
            Provider::get_model(m.provider_id.clone(), m.model_id.clone()).await?
        } else {
            Provider::get_small_model(&input.provider_id).await
                .unwrap_or(Provider::get_model(input.provider_id.clone(), input.model_id.clone()).await?)
        };

        if let Some(ref message) = input.message {
            let user_info = match &message.info {
                MessageV2::Info::User(u) => u.clone(),
                _ => return Ok(()),
            };

            let result = LLM::stream(LLM::StreamInput {
                agent: agent.clone(),
                user: user_info.clone(),
                system: vec![],
                small: Some(true),
                tools: HashMap::new(),
                model,
                abort: tokio::sync::watch::channel(false).1,
                session_id: input.session.id.clone(),
                retries: Some(2),
                messages: vec![
                    serde_json::json!({
                        "role": "user",
                        "content": "Generate a title for this conversation:\n"
                    }),
                ],
            }).await?;

            if let Some(text) = result.get("text").and_then(|t| t.as_str()) {
                // Clean thinking tags and get first non-empty line
                let cleaned = text
                    .replace(|c: char| c == '<' || c == '>', "")
                    .lines()
                    .map(|l| l.trim())
                    .find(|l| !l.is_empty())
                    .unwrap_or("")
                    .to_string();

                if !cleaned.is_empty() {
                    let title = if cleaned.len() > 100 {
                        format!("{}...", &cleaned[..97])
                    } else {
                        cleaned
                    };

                    Session::update(&input.session.id, |draft| {
                        draft.title = title;
                    }).await?;
                }
            }
        }

        Ok(())
    }
}
