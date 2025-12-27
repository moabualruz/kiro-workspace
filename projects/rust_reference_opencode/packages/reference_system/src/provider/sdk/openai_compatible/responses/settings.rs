// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/openai-responses-settings.ts
// OpenAI Responses model settings

use serde::{Deserialize, Serialize};

/// OpenAI Responses model ID type
pub type OpenAIResponsesModelId = String;

/// Model configuration for responses API
#[derive(Debug, Clone)]
pub struct ResponsesModelConfig {
    /// Whether this is a reasoning model (o-series, gpt-5)
    pub is_reasoning_model: bool,
    
    /// How to handle system messages
    pub system_message_mode: SystemMessageMode,
    
    /// Whether auto-truncation is required
    pub required_auto_truncation: bool,
    
    /// Whether flex processing is supported
    pub supports_flex_processing: bool,
    
    /// Whether priority processing is supported
    pub supports_priority_processing: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SystemMessageMode {
    Remove,
    System,
    Developer,
}

/// Get model configuration based on model ID
pub fn get_responses_model_config(model_id: &str) -> ResponsesModelConfig {
    let supports_flex_processing = model_id.starts_with("o3")
        || model_id.starts_with("o4-mini")
        || (model_id.starts_with("gpt-5") && !model_id.starts_with("gpt-5-chat"));

    let supports_priority_processing = model_id.starts_with("gpt-4")
        || model_id.starts_with("gpt-5-mini")
        || (model_id.starts_with("gpt-5")
            && !model_id.starts_with("gpt-5-nano")
            && !model_id.starts_with("gpt-5-chat"))
        || model_id.starts_with("o3")
        || model_id.starts_with("o4-mini");

    let defaults = ResponsesModelConfig {
        is_reasoning_model: false,
        system_message_mode: SystemMessageMode::System,
        required_auto_truncation: false,
        supports_flex_processing,
        supports_priority_processing,
    };

    // gpt-5-chat models are non-reasoning
    if model_id.starts_with("gpt-5-chat") {
        return ResponsesModelConfig {
            is_reasoning_model: false,
            ..defaults
        };
    }

    // o series reasoning models
    if model_id.starts_with("o")
        || model_id.starts_with("gpt-5")
        || model_id.starts_with("codex-")
        || model_id.starts_with("computer-use")
    {
        if model_id.starts_with("o1-mini") || model_id.starts_with("o1-preview") {
            return ResponsesModelConfig {
                is_reasoning_model: true,
                system_message_mode: SystemMessageMode::Remove,
                ..defaults
            };
        }

        return ResponsesModelConfig {
            is_reasoning_model: true,
            system_message_mode: SystemMessageMode::Developer,
            ..defaults
        };
    }

    // gpt models (default)
    defaults
}

/// Provider options for OpenAI Responses API
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAIResponsesProviderOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<String>>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<LogprobsOption>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tool_calls: Option<i64>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parallel_tool_calls: Option<bool>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_response_id: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_cache_key: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_summary: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety_identifier: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<ServiceTier>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<bool>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict_json_schema: Option<bool>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_verbosity: Option<TextVerbosity>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LogprobsOption {
    Enabled(bool),
    TopN(i32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceTier {
    Auto,
    Flex,
    Priority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextVerbosity {
    Low,
    Medium,
    High,
}
