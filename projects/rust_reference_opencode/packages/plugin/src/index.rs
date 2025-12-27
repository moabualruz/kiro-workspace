use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::tool::ToolDefinition;

// Type imports from SDK (simplified - would need actual SDK types)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserMessage;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Auth;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config;

pub mod shell;
pub mod tool;

pub use tool::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderSource {
    Env,
    Config,
    Custom,
    Api,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderContext {
    pub source: ProviderSource,
    pub info: Provider,
    pub options: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct PluginInput {
    pub client: opencode_sdk::Client,
    pub project: Project,
    pub directory: String,
    pub worktree: String,
    pub shell: crate::shell::Shell,
}

pub type Plugin = fn(PluginInput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Hooks, Box<dyn std::error::Error + Send + Sync>>> + Send>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthPrompt {
    pub key: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validate: Option<String>, // Simplified - would need proper validation function
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>, // Simplified - would need proper condition function
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSelectPrompt {
    pub key: String,
    pub message: String,
    pub options: Vec<SelectOption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AuthPromptType {
    #[serde(rename = "text")]
    Text(AuthPrompt),
    #[serde(rename = "select")]
    Select(AuthSelectPrompt),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthOauthResult {
    pub url: String,
    pub instructions: String,
    pub method: AuthMethod,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method")]
pub enum AuthMethod {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "code")]
    Code,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AuthResult {
    #[serde(rename = "success")]
    Success {
        provider: Option<String>,
        #[serde(flatten)]
        data: AuthSuccessData,
    },
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AuthSuccessData {
    OAuth {
        refresh: String,
        access: String,
        expires: u64,
    },
    Api {
        key: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthHook {
    pub provider: String,
    pub methods: Vec<AuthMethodConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AuthMethodConfig {
    #[serde(rename = "oauth")]
    OAuth {
        label: String,
        #[serde(skip_serializing_if = "Vec::is_empty", default)]
        prompts: Vec<AuthPromptType>,
        authorize: fn(Option<HashMap<String, String>>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<AuthOauthResult, Box<dyn std::error::Error + Send + Sync>>> + Send>>,
    },
    #[serde(rename = "api")]
    Api {
        label: String,
        #[serde(skip_serializing_if = "Vec::is_empty", default)]
        prompts: Vec<AuthPromptType>,
        #[serde(skip_serializing_if = "Option::is_none")]
        authorize: Option<fn(Option<HashMap<String, String>>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<AuthResult, Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventInput {
    pub event: Event,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessageInput {
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRef {
    pub provider_id: String,
    pub model_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessageOutput {
    pub message: UserMessage,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatParamsInput {
    pub session_id: String,
    pub agent: String,
    pub model: Model,
    pub provider: ProviderContext,
    pub message: UserMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatParamsOutput {
    pub temperature: f64,
    pub top_p: f64,
    pub top_k: u32,
    pub options: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionOutput {
    pub status: PermissionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionStatus {
    Ask,
    Deny,
    Allow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExecuteInput {
    pub tool: String,
    pub session_id: String,
    pub call_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExecuteBeforeOutput {
    pub args: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExecuteAfterOutput {
    pub title: String,
    pub output: String,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessagesTransformOutput {
    pub messages: Vec<MessageInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageInfo {
    pub info: Message,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemTransformOutput {
    pub system: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionCompactingInput {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionCompactingOutput {
    pub context: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextCompleteInput {
    pub session_id: String,
    pub message_id: String,
    pub part_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextCompleteOutput {
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Hooks {
    pub event: Option<fn(EventInput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub config: Option<fn(Config) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub tool: Option<HashMap<String, ToolDefinition>>,
    pub auth: Option<AuthHook>,
    pub chat_message: Option<fn(ChatMessageInput, ChatMessageOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub chat_params: Option<fn(ChatParamsInput, &mut ChatParamsOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub permission_ask: Option<fn(Permission, &mut PermissionOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub tool_execute_before: Option<fn(ToolExecuteInput, &mut ToolExecuteBeforeOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub tool_execute_after: Option<fn(ToolExecuteInput, &mut ToolExecuteAfterOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub experimental_chat_messages_transform: Option<fn((), &mut MessagesTransformOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub experimental_chat_system_transform: Option<fn((), &mut SystemTransformOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub experimental_session_compacting: Option<fn(SessionCompactingInput, &mut SessionCompactingOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
    pub experimental_text_complete: Option<fn(TextCompleteInput, &mut TextCompleteOutput) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>>>,
}

export type AuthHook = {
  provider: string
  loader?: (auth: () => Promise<Auth>, provider: Provider) => Promise<Record<string, any>>
  methods: (
    | {
        type: "oauth"
        label: string
        prompts?: Array<
          | {
              type: "text"
              key: string
              message: string
              placeholder?: string
              validate?: (value: string) => string | undefined
              condition?: (inputs: Record<string, string>) => boolean
            }
          | {
              type: "select"
              key: string
              message: string
              options: Array<{
                label: string
                value: string
                hint?: string
              }>
              condition?: (inputs: Record<string, string>) => boolean
            }
        >
        authorize(inputs?: Record<string, string>): Promise<AuthOuathResult>
      }
    | {
        type: "api"
        label: string
        prompts?: Array<
          | {
              type: "text"
              key: string
              message: string
              placeholder?: string
              validate?: (value: string) => string | undefined
              condition?: (inputs: Record<string, string>) => boolean
            }
          | {
              type: "select"
              key: string
              message: string
              options: Array<{
                label: string
                value: string
                hint?: string
              }>
              condition?: (inputs: Record<string, string>) => boolean
            }
        >
        authorize?(inputs?: Record<string, string>): Promise<
          | {
              type: "success"
              key: string
              provider?: string
            }
          | {
              type: "failed"
            }
        >
      }
  )[]
}

export type AuthOuathResult = { url: string; instructions: string } & (
  | {
      method: "auto"
      callback(): Promise<
        | ({
            type: "success"
            provider?: string
          } & (
            | {
                refresh: string
                access: string
                expires: number
              }
            | { key: string }
          ))
        | {
            type: "failed"
          }
      >
    }
  | {
      method: "code"
      callback(code: string): Promise<
        | ({
            type: "success"
            provider?: string
          } & (
            | {
                refresh: string
                access: string
                expires: number
              }
            | { key: string }
          ))
        | {
            type: "failed"
          }
      >
    }
)

export interface Hooks {
  event?: (input: { event: Event }) => Promise<void>
  config?: (input: Config) => Promise<void>
  tool?: {
    [key: string]: ToolDefinition
  }
  auth?: AuthHook
  /**
   * Called when a new message is received
   */
  "chat.message"?: (
    input: { sessionID: string; agent?: string; model?: { providerID: string; modelID: string }; messageID?: string },
    output: { message: UserMessage; parts: Part[] },
  ) => Promise<void>
  /**
   * Modify parameters sent to LLM
   */
  "chat.params"?: (
    input: { sessionID: string; agent: string; model: Model; provider: ProviderContext; message: UserMessage },
    output: { temperature: number; topP: number; topK: number; options: Record<string, any> },
  ) => Promise<void>
  "permission.ask"?: (input: Permission, output: { status: "ask" | "deny" | "allow" }) => Promise<void>
  "tool.execute.before"?: (
    input: { tool: string; sessionID: string; callID: string },
    output: { args: any },
  ) => Promise<void>
  "tool.execute.after"?: (
    input: { tool: string; sessionID: string; callID: string },
    output: {
      title: string
      output: string
      metadata: any
    },
  ) => Promise<void>
  "experimental.chat.messages.transform"?: (
    input: {},
    output: {
      messages: {
        info: Message
        parts: Part[]
      }[]
    },
  ) => Promise<void>
  "experimental.chat.system.transform"?: (
    input: {},
    output: {
      system: string[]
    },
  ) => Promise<void>
  /**
   * Called before session compaction starts. Allows plugins to customize
   * the compaction prompt.
   *
   * - `context`: Additional context strings appended to the default prompt
   * - `prompt`: If set, replaces the default compaction prompt entirely
   */
  "experimental.session.compacting"?: (
    input: { sessionID: string },
    output: { context: string[]; prompt?: string },
  ) => Promise<void>
  "experimental.text.complete"?: (
    input: { sessionID: string; messageID: string; partID: string },
    output: { text: string },
  ) => Promise<void>
}
