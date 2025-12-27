// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/openai-responses-language-model.ts
// OpenAI Responses Language Model implementation
// NOTE: This is a 1700+ line file - simplified translation focusing on structure

use std::collections::HashMap;

use super::api_types::*;
use super::config::OpenAIConfig;
use super::error::APICallError;
use super::finish_reason::{map_openai_response_finish_reason, LanguageModelV2FinishReason, MapFinishReasonInput};
use super::settings::{get_responses_model_config, OpenAIResponsesModelId, OpenAIResponsesProviderOptions};

/// Top logprobs max value
const TOP_LOGPROBS_MAX: i32 = 20;

/// Logprob entry
#[derive(Debug, Clone)]
pub struct LogprobEntry {
    pub token: String,
    pub logprob: f64,
    pub top_logprobs: Vec<TopLogprob>,
}

#[derive(Debug, Clone)]
pub struct TopLogprob {
    pub token: String,
    pub logprob: f64,
}

/// Language model content types
#[derive(Debug, Clone)]
pub enum LanguageModelV2Content {
    Text {
        text: String,
        provider_metadata: Option<HashMap<String, serde_json::Value>>,
    },
    Reasoning {
        text: String,
        provider_metadata: Option<HashMap<String, serde_json::Value>>,
    },
    ToolCall {
        tool_call_id: String,
        tool_name: String,
        input: String,
        provider_executed: bool,
        provider_metadata: Option<HashMap<String, serde_json::Value>>,
    },
    ToolResult {
        tool_call_id: String,
        tool_name: String,
        result: serde_json::Value,
        provider_executed: bool,
    },
    Source {
        source_type: SourceType,
        id: String,
        url: Option<String>,
        title: Option<String>,
        media_type: Option<String>,
        filename: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub enum SourceType {
    Url,
    Document,
}

/// Usage information
#[derive(Debug, Clone, Default)]
pub struct LanguageModelV2Usage {
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub total_tokens: Option<i64>,
    pub reasoning_tokens: Option<i64>,
    pub cached_input_tokens: Option<i64>,
}

/// Call warning
#[derive(Debug, Clone)]
pub struct LanguageModelV2CallWarning {
    pub warning_type: String,
    pub setting: Option<String>,
    pub details: Option<String>,
}

/// Generate result
pub struct GenerateResult {
    pub content: Vec<LanguageModelV2Content>,
    pub finish_reason: LanguageModelV2FinishReason,
    pub usage: LanguageModelV2Usage,
    pub warnings: Vec<LanguageModelV2CallWarning>,
    pub provider_metadata: HashMap<String, serde_json::Value>,
    pub request: GenerateRequest,
    pub response: GenerateResponse,
}

#[derive(Debug, Clone)]
pub struct GenerateRequest {
    pub body: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct GenerateResponse {
    pub id: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub model_id: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

/// OpenAI Responses Language Model
pub struct OpenAIResponsesLanguageModel {
    pub specification_version: &'static str,
    pub model_id: OpenAIResponsesModelId,
    config: OpenAIConfig,
}

impl OpenAIResponsesLanguageModel {
    pub fn new(model_id: OpenAIResponsesModelId, config: OpenAIConfig) -> Self {
        Self {
            specification_version: "v2",
            model_id,
            config,
        }
    }

    /// Get the provider name
    pub fn provider(&self) -> &str {
        &self.config.provider
    }

    /// Supported URL patterns for media
    pub fn supported_urls(&self) -> HashMap<&'static str, Vec<regex::Regex>> {
        let mut map = HashMap::new();
        let url_pattern = regex::Regex::new(r"^https?://.*$").unwrap();
        map.insert("image/*", vec![url_pattern.clone()]);
        map.insert("application/pdf", vec![url_pattern]);
        map
    }

    /// Generate a response (simplified - actual implementation would be more complex)
    pub async fn do_generate(
        &self,
        options: GenerateOptions,
    ) -> Result<GenerateResult, APICallError> {
        let model_config = get_responses_model_config(&self.model_id);
        let mut warnings: Vec<LanguageModelV2CallWarning> = Vec::new();

        // Check unsupported settings
        if options.top_k.is_some() {
            warnings.push(LanguageModelV2CallWarning {
                warning_type: "unsupported-setting".to_string(),
                setting: Some("topK".to_string()),
                details: None,
            });
        }

        if options.seed.is_some() {
            warnings.push(LanguageModelV2CallWarning {
                warning_type: "unsupported-setting".to_string(),
                setting: Some("seed".to_string()),
                details: None,
            });
        }

        // Check reasoning model specific warnings
        if model_config.is_reasoning_model {
            if options.temperature.is_some() {
                warnings.push(LanguageModelV2CallWarning {
                    warning_type: "unsupported-setting".to_string(),
                    setting: Some("temperature".to_string()),
                    details: Some("temperature is not supported for reasoning models".to_string()),
                });
            }

            if options.top_p.is_some() {
                warnings.push(LanguageModelV2CallWarning {
                    warning_type: "unsupported-setting".to_string(),
                    setting: Some("topP".to_string()),
                    details: Some("topP is not supported for reasoning models".to_string()),
                });
            }
        }

        // Build request body
        let body = serde_json::json!({
            "model": self.model_id,
            "temperature": options.temperature,
            "top_p": options.top_p,
            "max_output_tokens": options.max_output_tokens,
        });

        // This would make the actual API call
        // For translation purposes, we return a placeholder result
        Ok(GenerateResult {
            content: Vec::new(),
            finish_reason: LanguageModelV2FinishReason::Stop,
            usage: LanguageModelV2Usage::default(),
            warnings,
            provider_metadata: HashMap::new(),
            request: GenerateRequest { body },
            response: GenerateResponse {
                id: String::new(),
                timestamp: chrono::Utc::now(),
                model_id: self.model_id.clone(),
                headers: HashMap::new(),
                body: None,
            },
        })
    }
}

/// Options for generate call
pub struct GenerateOptions {
    pub max_output_tokens: Option<i64>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub top_k: Option<i64>,
    pub seed: Option<i64>,
    pub presence_penalty: Option<f64>,
    pub frequency_penalty: Option<f64>,
    pub stop_sequences: Option<Vec<String>>,
    pub provider_options: Option<OpenAIResponsesProviderOptions>,
    pub tools: Option<Vec<serde_json::Value>>,
    pub tool_choice: Option<serde_json::Value>,
    pub response_format: Option<ResponseFormat>,
    pub headers: Option<HashMap<String, String>>,
    pub abort_signal: Option<tokio::sync::watch::Receiver<bool>>,
}

#[derive(Debug, Clone)]
pub struct ResponseFormat {
    pub format_type: String,
    pub schema: Option<serde_json::Value>,
    pub name: Option<String>,
    pub description: Option<String>,
}
