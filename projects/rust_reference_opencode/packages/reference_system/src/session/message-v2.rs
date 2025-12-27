use crate::bus::bus_event::{self, BusEvent, EventDefinition};
use crate::bus::Bus;
use serde::{Deserialize, Serialize};
use crate::session::message::Message;
use crate::id::id::Identifier;
use crate::lsp::LSP;
use crate::snapshot::Snapshot;
use crate::util::fn_wrapper::fn_wrapper;
use crate::storage::storage::Storage;
use crate::provider::transform::ProviderTransform;
use std::collections::HashMap;

pub mod MessageV2 {
    use super::*;

    // Error Types
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct OutputLengthError;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AbortedError {
        pub message: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AuthError {
        pub provider_id: String,
        pub message: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct APIError {
        pub message: String,
        pub status_code: Option<i32>,
        pub is_retryable: bool,
        pub response_headers: Option<HashMap<String, String>>,
        pub response_body: Option<String>,
        pub metadata: Option<HashMap<String, String>>,
    }

    // Part Base
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PartBase {
        pub id: String,
        pub session_id: String,
        pub message_id: String,
    }

    // Snapshot Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SnapshotPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "snapshot"
        pub snapshot: String,
    }

    // Patch Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PatchPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "patch"
        pub hash: String,
        pub files: Vec<String>,
    }

    // Time Range
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TimeRange {
        pub start: i64,
        pub end: Option<i64>,
    }

    // Text Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TextPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "text"
        pub text: String,
        pub synthetic: Option<bool>,
        pub ignored: Option<bool>,
        pub time: Option<TimeRange>,
        pub metadata: Option<HashMap<String, serde_json::Value>>,
    }

    // Reasoning Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ReasoningPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "reasoning"
        pub text: String,
        pub metadata: Option<HashMap<String, serde_json::Value>>,
        pub time: TimeRange,
    }

    // File Part Source Text
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FilePartSourceText {
        pub value: String,
        pub start: i32,
        pub end: i32,
    }

    // File Source
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FileSource {
        #[serde(rename = "type")]
        pub source_type: String, // "file"
        pub path: String,
        pub text: Option<FilePartSourceText>,
    }

    // Symbol Source
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SymbolSource {
        #[serde(rename = "type")]
        pub source_type: String, // "symbol"
        pub path: String,
        pub range: LSP::Range,
        pub name: String,
        pub kind: i32,
        pub text: Option<FilePartSourceText>,
    }

    // File Part Source (discriminated union)
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type")]
    pub enum FilePartSource {
        #[serde(rename = "file")]
        File(FileSource),
        #[serde(rename = "symbol")]
        Symbol(SymbolSource),
    }

    // File Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FilePart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "file"
        pub mime: String,
        pub filename: Option<String>,
        pub url: String,
        pub source: Option<FilePartSource>,
    }

    // Agent Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AgentPartSource {
        pub value: String,
        pub start: i32,
        pub end: i32,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AgentPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "agent"
        pub name: String,
        pub source: Option<AgentPartSource>,
    }

    // Compaction Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CompactionPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "compaction"
        pub auto: bool,
    }

    // Subtask Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SubtaskPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "subtask"
        pub prompt: String,
        pub description: String,
        pub agent: String,
        pub command: Option<String>,
    }

    // Retry Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RetryPartTime {
        pub created: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RetryPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "retry"
        pub attempt: i32,
        pub error: APIError,
        pub time: RetryPartTime,
    }

    // Step Start Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StepStartPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "step-start"
        pub snapshot: Option<String>,
    }

    // Step Finish Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CacheTokens {
        pub read: i64,
        pub write: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StepTokens {
        pub input: i64,
        pub output: i64,
        pub reasoning: i64,
        pub cache: CacheTokens,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StepFinishPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "step-finish"
        pub reason: String,
        pub snapshot: Option<String>,
        pub cost: f64,
        pub tokens: StepTokens,
    }

    // Tool States
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolStatePending {
        pub status: String, // "pending"
        pub input: HashMap<String, serde_json::Value>,
        pub raw: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolStateRunningTime {
        pub start: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolStateRunning {
        pub status: String, // "running"
        pub input: HashMap<String, serde_json::Value>,
        pub title: Option<String>,
        pub metadata: Option<HashMap<String, serde_json::Value>>,
        pub time: ToolStateRunningTime,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolStateCompletedTime {
        pub start: i64,
        pub end: i64,
        pub compacted: Option<i64>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolStateCompleted {
        pub status: String, // "completed"
        pub input: HashMap<String, serde_json::Value>,
        pub output: String,
        pub title: String,
        pub metadata: HashMap<String, serde_json::Value>,
        pub time: ToolStateCompletedTime,
        pub attachments: Option<Vec<FilePart>>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolStateErrorTime {
        pub start: i64,
        pub end: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolStateError {
        pub status: String, // "error"
        pub input: HashMap<String, serde_json::Value>,
        pub error: String,
        pub metadata: Option<HashMap<String, serde_json::Value>>,
        pub time: ToolStateErrorTime,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "status")]
    pub enum ToolState {
        #[serde(rename = "pending")]
        Pending(ToolStatePending),
        #[serde(rename = "running")]
        Running(ToolStateRunning),
        #[serde(rename = "completed")]
        Completed(ToolStateCompleted),
        #[serde(rename = "error")]
        Error(ToolStateError),
    }

    // Tool Part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolPart {
        #[serde(flatten)]
        pub base: PartBase,
        #[serde(rename = "type")]
        pub part_type: String, // "tool"
        pub call_id: String,
        pub tool: String,
        pub state: ToolState,
        pub metadata: Option<HashMap<String, serde_json::Value>>,
    }

    // Message Base
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MessageBase {
        pub id: String,
        pub session_id: String,
    }

    // User Message
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UserTime {
        pub created: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UserSummary {
        pub title: Option<String>,
        pub body: Option<String>,
        pub diffs: Vec<Snapshot::FileDiff>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UserModel {
        pub provider_id: String,
        pub model_id: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct User {
        #[serde(flatten)]
        pub base: MessageBase,
        pub role: String, // "user"
        pub time: UserTime,
        pub summary: Option<UserSummary>,
        pub agent: String,
        pub model: UserModel,
        pub system: Option<String>,
        pub tools: Option<HashMap<String, bool>>,
    }

    // Part (discriminated union)
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type")]
    pub enum Part {
        #[serde(rename = "text")]
        Text(TextPart),
        #[serde(rename = "subtask")]
        Subtask(SubtaskPart),
        #[serde(rename = "reasoning")]
        Reasoning(ReasoningPart),
        #[serde(rename = "file")]
        File(FilePart),
        #[serde(rename = "tool")]
        Tool(ToolPart),
        #[serde(rename = "step-start")]
        StepStart(StepStartPart),
        #[serde(rename = "step-finish")]
        StepFinish(StepFinishPart),
        #[serde(rename = "snapshot")]
        Snapshot(SnapshotPart),
        #[serde(rename = "patch")]
        Patch(PatchPart),
        #[serde(rename = "agent")]
        Agent(AgentPart),
        #[serde(rename = "retry")]
        Retry(RetryPart),
        #[serde(rename = "compaction")]
        Compaction(CompactionPart),
    }

    // Assistant Message
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AssistantTime {
        pub created: i64,
        pub completed: Option<i64>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "name")]
    pub enum AssistantError {
        ProviderAuthError(AuthError),
        Unknown(serde_json::Value),
        MessageOutputLengthError(OutputLengthError),
        MessageAbortedError(AbortedError),
        APIError(APIError),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AssistantPath {
        pub cwd: String,
        pub root: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AssistantTokens {
        pub input: i64,
        pub output: i64,
        pub reasoning: i64,
        pub cache: CacheTokens,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Assistant {
        #[serde(flatten)]
        pub base: MessageBase,
        pub role: String, // "assistant"
        pub time: AssistantTime,
        pub error: Option<AssistantError>,
        pub parent_id: String,
        pub model_id: String,
        pub provider_id: String,
        /// @deprecated
        pub mode: String,
        pub agent: String,
        pub path: AssistantPath,
        pub summary: Option<bool>,
        pub cost: f64,
        pub tokens: AssistantTokens,
        pub finish: Option<String>,
    }

    // Info (discriminated union)
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "role")]
    pub enum Info {
        #[serde(rename = "user")]
        User(User),
        #[serde(rename = "assistant")]
        Assistant(Assistant),
    }

    // Events
    pub mod Event {
        use super::*;

        lazy_static::lazy_static! {
            pub static ref Updated: EventDefinition = bus_event::define(
                "message.updated",
                serde_json::json!({
                    "info": {"$ref": "Message"}
                })
            );

            pub static ref Removed: EventDefinition = bus_event::define(
                "message.removed",
                serde_json::json!({
                    "sessionID": {"type": "string"},
                    "messageID": {"type": "string"}
                })
            );

            pub static ref PartUpdated: EventDefinition = bus_event::define(
                "message.part.updated",
                serde_json::json!({
                    "part": {"$ref": "Part"},
                    "delta": {"type": "string"}
                })
            );

            pub static ref PartRemoved: EventDefinition = bus_event::define(
                "message.part.removed",
                serde_json::json!({
                    "sessionID": {"type": "string"},
                    "messageID": {"type": "string"},
                    "partID": {"type": "string"}
                })
            );
        }
    }

    // With Parts
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WithParts {
        pub info: Info,
        pub parts: Vec<Part>,
    }

    // Type aliases for model messages
    pub type ModelMessage = serde_json::Value;
    pub type UIMessage = serde_json::Value;

    pub fn to_model_message(input: &[WithParts]) -> Vec<ModelMessage> {
        let mut result: Vec<UIMessage> = Vec::new();

        for msg in input {
            if msg.parts.is_empty() {
                continue;
            }

            match &msg.info {
                Info::User(user_info) => {
                    let mut user_message = serde_json::json!({
                        "id": user_info.base.id,
                        "role": "user",
                        "parts": []
                    });
                    let parts = user_message["parts"].as_array_mut().unwrap();

                    for part in &msg.parts {
                        match part {
                            Part::Text(text_part) => {
                                if text_part.ignored != Some(true) {
                                    parts.push(serde_json::json!({
                                        "type": "text",
                                        "text": text_part.text
                                    }));
                                }
                            }
                            Part::File(file_part) => {
                                if file_part.mime != "text/plain" && file_part.mime != "application/x-directory" {
                                    parts.push(serde_json::json!({
                                        "type": "file",
                                        "url": file_part.url,
                                        "mediaType": file_part.mime,
                                        "filename": file_part.filename
                                    }));
                                }
                            }
                            Part::Compaction(_) => {
                                parts.push(serde_json::json!({
                                    "type": "text",
                                    "text": "What did we do so far?"
                                }));
                            }
                            Part::Subtask(_) => {
                                parts.push(serde_json::json!({
                                    "type": "text",
                                    "text": "The following tool was executed by the user"
                                }));
                            }
                            _ => {}
                        }
                    }
                    result.push(user_message);
                }
                Info::Assistant(assistant_info) => {
                    // Skip if there's an error (with some conditions)
                    if assistant_info.error.is_some() {
                        let has_relevant_parts = msg.parts.iter().any(|part| {
                            !matches!(part, Part::StepStart(_) | Part::Reasoning(_))
                        });
                        if !matches!(&assistant_info.error, Some(AssistantError::MessageAbortedError(_))) || !has_relevant_parts {
                            continue;
                        }
                    }

                    let mut assistant_message = serde_json::json!({
                        "id": assistant_info.base.id,
                        "role": "assistant",
                        "parts": []
                    });
                    let parts = assistant_message["parts"].as_array_mut().unwrap();

                    for part in &msg.parts {
                        match part {
                            Part::Text(text_part) => {
                                parts.push(serde_json::json!({
                                    "type": "text",
                                    "text": text_part.text,
                                    "providerMetadata": text_part.metadata
                                }));
                            }
                            Part::StepStart(_) => {
                                parts.push(serde_json::json!({
                                    "type": "step-start"
                                }));
                            }
                            Part::Tool(tool_part) => {
                                match &tool_part.state {
                                    ToolState::Completed(completed) => {
                                        if let Some(attachments) = &completed.attachments {
                                            if !attachments.is_empty() {
                                                result.push(serde_json::json!({
                                                    "id": Identifier::ascending("message"),
                                                    "role": "user",
                                                    "parts": [
                                                        {
                                                            "type": "text",
                                                            "text": format!("Tool {} returned an attachment:", tool_part.tool)
                                                        }
                                                    ].into_iter().chain(
                                                        attachments.iter().map(|a| serde_json::json!({
                                                            "type": "file",
                                                            "url": a.url,
                                                            "mediaType": a.mime,
                                                            "filename": a.filename
                                                        }))
                                                    ).collect::<Vec<_>>()
                                                }));
                                            }
                                        }
                                        parts.push(serde_json::json!({
                                            "type": format!("tool-{}", tool_part.tool),
                                            "state": "output-available",
                                            "toolCallId": tool_part.call_id,
                                            "input": completed.input,
                                            "output": if completed.time.compacted.is_some() { 
                                                "[Old tool result content cleared]".to_string() 
                                            } else { 
                                                completed.output.clone() 
                                            },
                                            "callProviderMetadata": tool_part.metadata
                                        }));
                                    }
                                    ToolState::Error(error_state) => {
                                        parts.push(serde_json::json!({
                                            "type": format!("tool-{}", tool_part.tool),
                                            "state": "output-error",
                                            "toolCallId": tool_part.call_id,
                                            "input": error_state.input,
                                            "errorText": error_state.error,
                                            "callProviderMetadata": tool_part.metadata
                                        }));
                                    }
                                    _ => {}
                                }
                            }
                            Part::Reasoning(reasoning_part) => {
                                parts.push(serde_json::json!({
                                    "type": "reasoning",
                                    "text": reasoning_part.text,
                                    "providerMetadata": reasoning_part.metadata
                                }));
                            }
                            _ => {}
                        }
                    }
                    result.push(assistant_message);
                }
            }
        }

        // Filter and convert - simplified conversion
        result.into_iter().filter(|msg| {
            msg["parts"].as_array().map(|p| !p.is_empty()).unwrap_or(false)
        }).collect()
    }

    pub async fn stream(session_id: &str) -> Result<Vec<WithParts>, Box<dyn std::error::Error + Send + Sync>> {
        let list = Storage::list(&["message", session_id]).await?;
        let mut results = Vec::new();
        for i in (0..list.len()).rev() {
            let msg = get(&serde_json::json!({
                "sessionID": session_id,
                "messageID": list[i].2
            })).await?;
            results.push(msg);
        }
        Ok(results)
    }

    pub async fn parts(message_id: &str) -> Result<Vec<Part>, Box<dyn std::error::Error + Send + Sync>> {
        let mut result: Vec<Part> = Vec::new();
        let items = Storage::list(&["part", message_id]).await?;
        for item in items {
            let read: Part = Storage::read(&item).await?;
            result.push(read);
        }
        result.sort_by(|a, b| {
            let id_a = match a {
                Part::Text(p) => &p.base.id,
                Part::Subtask(p) => &p.base.id,
                Part::Reasoning(p) => &p.base.id,
                Part::File(p) => &p.base.id,
                Part::Tool(p) => &p.base.id,
                Part::StepStart(p) => &p.base.id,
                Part::StepFinish(p) => &p.base.id,
                Part::Snapshot(p) => &p.base.id,
                Part::Patch(p) => &p.base.id,
                Part::Agent(p) => &p.base.id,
                Part::Retry(p) => &p.base.id,
                Part::Compaction(p) => &p.base.id,
            };
            let id_b = match b {
                Part::Text(p) => &p.base.id,
                Part::Subtask(p) => &p.base.id,
                Part::Reasoning(p) => &p.base.id,
                Part::File(p) => &p.base.id,
                Part::Tool(p) => &p.base.id,
                Part::StepStart(p) => &p.base.id,
                Part::StepFinish(p) => &p.base.id,
                Part::Snapshot(p) => &p.base.id,
                Part::Patch(p) => &p.base.id,
                Part::Agent(p) => &p.base.id,
                Part::Retry(p) => &p.base.id,
                Part::Compaction(p) => &p.base.id,
            };
            id_a.cmp(id_b)
        });
        Ok(result)
    }

    pub async fn get(input: &serde_json::Value) -> Result<WithParts, Box<dyn std::error::Error + Send + Sync>> {
        let session_id = input["sessionID"].as_str().unwrap();
        let message_id = input["messageID"].as_str().unwrap();
        
        let info: Info = Storage::read(&["message", session_id, message_id]).await?;
        let message_parts = parts(message_id).await?;
        
        Ok(WithParts {
            info,
            parts: message_parts,
        })
    }

    pub async fn filter_compacted(messages: Vec<WithParts>) -> Result<Vec<WithParts>, Box<dyn std::error::Error + Send + Sync>> {
        let mut result: Vec<WithParts> = Vec::new();
        let mut completed = std::collections::HashSet::new();
        
        for msg in messages {
            result.push(msg.clone());
            match &msg.info {
                Info::User(user_info) => {
                    let has_compaction = msg.parts.iter().any(|part| matches!(part, Part::Compaction(_)));
                    if completed.contains(&user_info.base.id) && has_compaction {
                        break;
                    }
                }
                Info::Assistant(assistant_info) => {
                    if assistant_info.summary == Some(true) && assistant_info.finish.is_some() {
                        completed.insert(assistant_info.parent_id.clone());
                    }
                }
            }
        }
        result.reverse();
        Ok(result)
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FromErrorContext {
        pub provider_id: String,
    }

    pub fn from_error(e: &dyn std::error::Error, ctx: &FromErrorContext) -> serde_json::Value {
        let error_string = e.to_string();
        
        // Check for abort error
        if error_string.contains("AbortError") {
            return serde_json::json!({
                "name": "MessageAbortedError",
                "data": {
                    "message": error_string
                }
            });
        }
        
        // Check for connection reset
        if error_string.contains("ECONNRESET") {
            return serde_json::json!({
                "name": "APIError",
                "data": {
                    "message": "Connection reset by server",
                    "isRetryable": true,
                    "metadata": {
                        "message": error_string
                    }
                }
            });
        }
        
        // Default to unknown error
        serde_json::json!({
            "name": "Unknown",
            "data": {
                "message": error_string
            }
        })
    }
}
