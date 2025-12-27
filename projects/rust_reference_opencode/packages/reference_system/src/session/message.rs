use serde::{Deserialize, Serialize};

pub mod Message {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct OutputLengthError;
    impl OutputLengthError {
        pub fn schema() -> serde_json::Value {
            serde_json::json!({})
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AuthError {
        pub provider_id: String,
        pub message: String,
    }
    impl AuthError {
        pub fn schema() -> serde_json::Value {
            serde_json::json!({
                "providerID": {"type": "string"},
                "message": {"type": "string"}
            })
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolCall {
        pub state: String, // "call"
        pub step: Option<i32>,
        pub tool_call_id: String,
        pub tool_name: String,
        pub args: serde_json::Value,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolPartialCall {
        pub state: String, // "partial-call"
        pub step: Option<i32>,
        pub tool_call_id: String,
        pub tool_name: String,
        pub args: serde_json::Value,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolResult {
        pub state: String, // "result"
        pub step: Option<i32>,
        pub tool_call_id: String,
        pub tool_name: String,
        pub args: serde_json::Value,
        pub result: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "state")]
    pub enum ToolInvocation {
        #[serde(rename = "call")]
        Call(ToolCall),
        #[serde(rename = "partial-call")]
        PartialCall(ToolPartialCall),
        #[serde(rename = "result")]
        Result(ToolResult),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TextPart {
        #[serde(rename = "type")]
        pub part_type: String, // "text"
        pub text: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ReasoningPart {
        #[serde(rename = "type")]
        pub part_type: String, // "reasoning"
        pub text: String,
        pub provider_metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolInvocationPart {
        #[serde(rename = "type")]
        pub part_type: String, // "tool-invocation"
        pub tool_invocation: ToolInvocation,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SourceUrlPart {
        #[serde(rename = "type")]
        pub part_type: String, // "source-url"
        pub source_id: String,
        pub url: String,
        pub title: Option<String>,
        pub provider_metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FilePart {
        #[serde(rename = "type")]
        pub part_type: String, // "file"
        pub media_type: String,
        pub filename: Option<String>,
        pub url: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StepStartPart {
        #[serde(rename = "type")]
        pub part_type: String, // "step-start"
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type")]
    pub enum MessagePart {
        #[serde(rename = "text")]
        Text(TextPart),
        #[serde(rename = "reasoning")]
        Reasoning(ReasoningPart),
        #[serde(rename = "tool-invocation")]
        ToolInvocation(ToolInvocationPart),
        #[serde(rename = "source-url")]
        SourceUrl(SourceUrlPart),
        #[serde(rename = "file")]
        File(FilePart),
        #[serde(rename = "step-start")]
        StepStart(StepStartPart),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TimeInfo {
        pub created: i64,
        pub completed: Option<i64>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "name")]
    pub enum MessageError {
        ProviderAuthError(AuthError),
        Unknown(serde_json::Value), // Placeholder for NamedError.Unknown
        MessageOutputLengthError(OutputLengthError),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolMetadata {
        pub title: String,
        pub snapshot: Option<String>,
        pub time: TimeRange,
        #[serde(flatten)]
        pub extra: std::collections::HashMap<String, serde_json::Value>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TimeRange {
        pub start: i64,
        pub end: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PathInfo {
        pub cwd: String,
        pub root: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CacheTokens {
        pub read: i64,
        pub write: i64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Tokens {
        pub input: i64,
        pub output: i64,
        pub reasoning: i64,
        pub cache: CacheTokens,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AssistantMetadata {
        pub system: Vec<String>,
        pub model_id: String,
        pub provider_id: String,
        pub path: PathInfo,
        pub cost: f64,
        pub summary: Option<bool>,
        pub tokens: Tokens,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MessageMetadata {
        pub time: TimeInfo,
        pub error: Option<MessageError>,
        pub session_id: String,
        pub tool: std::collections::HashMap<String, ToolMetadata>,
        pub assistant: Option<AssistantMetadata>,
        pub snapshot: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Info {
        pub id: String,
        pub role: Role,
        pub parts: Vec<MessagePart>,
        pub metadata: MessageMetadata,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum Role {
        #[serde(rename = "user")]
        User,
        #[serde(rename = "assistant")]
        Assistant,
    }
}
}
