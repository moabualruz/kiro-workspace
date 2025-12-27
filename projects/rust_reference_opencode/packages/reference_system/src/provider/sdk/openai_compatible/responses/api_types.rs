// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/openai-responses-api-types.ts
// OpenAI Responses API type definitions

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::HashMap;

/// Input item types for OpenAI Responses API
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OpenAIResponsesInputItem {
    System(OpenAIResponsesSystemMessage),
    User(OpenAIResponsesUserMessage),
    Assistant(OpenAIResponsesAssistantMessage),
    FunctionCall(OpenAIResponsesFunctionCall),
    FunctionCallOutput(OpenAIResponsesFunctionCallOutput),
    ComputerCall(OpenAIResponsesComputerCall),
    LocalShellCall(OpenAIResponsesLocalShellCall),
    LocalShellCallOutput(OpenAIResponsesLocalShellCallOutput),
    Reasoning(OpenAIResponsesReasoning),
    ItemReference(OpenAIResponsesItemReference),
}

pub type OpenAIResponsesInput = Vec<OpenAIResponsesInputItem>;

/// Include options for response
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum OpenAIResponsesIncludeValue {
    #[serde(rename = "web_search_call.action.sources")]
    WebSearchCallActionSources,
    #[serde(rename = "code_interpreter_call.outputs")]
    CodeInterpreterCallOutputs,
    #[serde(rename = "computer_call_output.output.image_url")]
    ComputerCallOutputImageUrl,
    #[serde(rename = "file_search_call.results")]
    FileSearchCallResults,
    #[serde(rename = "message.input_image.image_url")]
    MessageInputImageUrl,
    #[serde(rename = "message.output_text.logprobs")]
    MessageOutputTextLogprobs,
    #[serde(rename = "reasoning.encrypted_content")]
    ReasoningEncryptedContent,
}

pub type OpenAIResponsesIncludeOptions = Option<Vec<OpenAIResponsesIncludeValue>>;

/// System message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesSystemMessage {
    pub role: SystemRole,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SystemRole {
    System,
    Developer,
}

/// User message content part types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum UserContentPart {
    #[serde(rename = "input_text")]
    InputText { text: String },
    #[serde(rename = "input_image")]
    InputImageUrl { image_url: String },
    #[serde(rename = "input_image")]
    InputImageFileId { file_id: String },
    #[serde(rename = "input_file")]
    InputFileUrl { file_url: String },
    #[serde(rename = "input_file")]
    InputFileData { filename: String, file_data: String },
    #[serde(rename = "input_file")]
    InputFileId { file_id: String },
}

/// User message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesUserMessage {
    pub role: String, // "user"
    pub content: Vec<UserContentPart>,
}

/// Assistant message content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantContentPart {
    #[serde(rename = "type")]
    pub part_type: String, // "output_text"
    pub text: String,
}

/// Assistant message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesAssistantMessage {
    pub role: String, // "assistant"
    pub content: Vec<AssistantContentPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Function call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesFunctionCall {
    #[serde(rename = "type")]
    pub call_type: String, // "function_call"
    pub call_id: String,
    pub name: String,
    pub arguments: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Function call output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesFunctionCallOutput {
    #[serde(rename = "type")]
    pub output_type: String, // "function_call_output"
    pub call_id: String,
    pub output: String,
}

/// Computer call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesComputerCall {
    #[serde(rename = "type")]
    pub call_type: String, // "computer_call"
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Local shell action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalShellAction {
    #[serde(rename = "type")]
    pub action_type: String, // "exec"
    pub command: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub working_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<HashMap<String, String>>,
}

/// Local shell call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesLocalShellCall {
    #[serde(rename = "type")]
    pub call_type: String, // "local_shell_call"
    pub id: String,
    pub call_id: String,
    pub action: LocalShellAction,
}

/// Local shell call output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesLocalShellCallOutput {
    #[serde(rename = "type")]
    pub output_type: String, // "local_shell_call_output"
    pub call_id: String,
    pub output: String,
}

/// Item reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesItemReference {
    #[serde(rename = "type")]
    pub ref_type: String, // "item_reference"
    pub id: String,
}

/// Reasoning summary part
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningSummaryPart {
    #[serde(rename = "type")]
    pub part_type: String, // "summary_text"
    pub text: String,
}

/// Reasoning output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIResponsesReasoning {
    #[serde(rename = "type")]
    pub reasoning_type: String, // "reasoning"
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_content: Option<String>,
    pub summary: Vec<ReasoningSummaryPart>,
}

// File search tool filter types

/// Comparison filter for file search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSearchComparisonFilter {
    pub key: String,
    #[serde(rename = "type")]
    pub filter_type: ComparisonOperator,
    pub value: FilterValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComparisonOperator {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FilterValue {
    String(String),
    Number(f64),
    Boolean(bool),
}

/// Compound filter for file search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSearchCompoundFilter {
    #[serde(rename = "type")]
    pub compound_type: CompoundOperator,
    pub filters: Vec<FileSearchFilter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompoundOperator {
    And,
    Or,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FileSearchFilter {
    Comparison(FileSearchComparisonFilter),
    Compound(FileSearchCompoundFilter),
}

// Tool types

/// OpenAI Responses tool types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum OpenAIResponsesTool {
    #[serde(rename = "function")]
    Function {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
        parameters: JsonValue,
        #[serde(skip_serializing_if = "Option::is_none")]
        strict: Option<bool>,
    },
    #[serde(rename = "web_search")]
    WebSearch {
        #[serde(skip_serializing_if = "Option::is_none")]
        filters: Option<WebSearchFilters>,
        #[serde(skip_serializing_if = "Option::is_none")]
        search_context_size: Option<SearchContextSize>,
        #[serde(skip_serializing_if = "Option::is_none")]
        user_location: Option<UserLocation>,
    },
    #[serde(rename = "web_search_preview")]
    WebSearchPreview {
        #[serde(skip_serializing_if = "Option::is_none")]
        search_context_size: Option<SearchContextSize>,
        #[serde(skip_serializing_if = "Option::is_none")]
        user_location: Option<UserLocation>,
    },
    #[serde(rename = "code_interpreter")]
    CodeInterpreter {
        container: CodeInterpreterContainer,
    },
    #[serde(rename = "file_search")]
    FileSearch {
        vector_store_ids: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        max_num_results: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ranking_options: Option<RankingOptions>,
        #[serde(skip_serializing_if = "Option::is_none")]
        filters: Option<FileSearchFilter>,
    },
    #[serde(rename = "image_generation")]
    ImageGeneration {
        #[serde(skip_serializing_if = "Option::is_none")]
        background: Option<ImageBackground>,
        #[serde(skip_serializing_if = "Option::is_none")]
        input_fidelity: Option<InputFidelity>,
        #[serde(skip_serializing_if = "Option::is_none")]
        input_image_mask: Option<ImageMask>,
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        moderation: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        output_compression: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        output_format: Option<OutputFormat>,
        #[serde(skip_serializing_if = "Option::is_none")]
        partial_images: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        quality: Option<ImageQuality>,
        #[serde(skip_serializing_if = "Option::is_none")]
        size: Option<ImageSize>,
    },
    #[serde(rename = "local_shell")]
    LocalShell {},
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSearchFilters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_domains: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchContextSize {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLocation {
    #[serde(rename = "type")]
    pub location_type: String, // "approximate"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CodeInterpreterContainer {
    Id(String),
    Auto {
        #[serde(rename = "type")]
        container_type: String, // "auto"
        #[serde(skip_serializing_if = "Option::is_none")]
        file_ids: Option<Vec<String>>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageBackground {
    Auto,
    Opaque,
    Transparent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InputFidelity {
    Low,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageMask {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Png,
    Jpeg,
    Webp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageQuality {
    Auto,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImageSize {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "1024x1024")]
    Size1024,
    #[serde(rename = "1024x1536")]
    Size1024x1536,
    #[serde(rename = "1536x1024")]
    Size1536x1024,
}
