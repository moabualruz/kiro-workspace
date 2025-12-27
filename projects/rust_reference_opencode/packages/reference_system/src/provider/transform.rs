// Translated from TypeScript: src/provider/transform.ts
// Message and provider transformation utilities

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use regex::Regex;

use super::models_dev::Modality;
use super::provider::{Interleaved, InterleavedField, Model};

/// Provider transform utilities
pub mod provider_transform {
    use super::*;

    /// Message role types
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "lowercase")]
    pub enum MessageRole {
        System,
        User,
        Assistant,
        Tool,
    }

    /// Content part types
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "kebab-case")]
    pub enum ContentPartType {
        Text,
        Image,
        File,
        ToolCall,
        ToolResult,
        Reasoning,
    }

    /// Text content part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TextPart {
        #[serde(rename = "type")]
        pub part_type: ContentPartType,
        pub text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider_options: Option<HashMap<String, JsonValue>>,
    }

    /// Image content part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ImagePart {
        #[serde(rename = "type")]
        pub part_type: ContentPartType,
        pub image: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider_options: Option<HashMap<String, JsonValue>>,
    }

    /// File content part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FilePart {
        #[serde(rename = "type")]
        pub part_type: ContentPartType,
        pub filename: Option<String>,
        pub media_type: String,
        pub data: Vec<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider_options: Option<HashMap<String, JsonValue>>,
    }

    /// Tool call content part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolCallPart {
        #[serde(rename = "type")]
        pub part_type: ContentPartType,
        pub tool_call_id: String,
        pub tool_name: String,
        pub args: JsonValue,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider_options: Option<HashMap<String, JsonValue>>,
    }

    /// Tool result content part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolResultPart {
        #[serde(rename = "type")]
        pub part_type: ContentPartType,
        pub tool_call_id: String,
        pub result: JsonValue,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider_options: Option<HashMap<String, JsonValue>>,
    }

    /// Reasoning content part
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ReasoningPart {
        #[serde(rename = "type")]
        pub part_type: ContentPartType,
        pub text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider_options: Option<HashMap<String, JsonValue>>,
    }

    /// Content part union
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(untagged)]
    pub enum ContentPart {
        Text(TextPart),
        Image(ImagePart),
        File(FilePart),
        ToolCall(ToolCallPart),
        ToolResult(ToolResultPart),
        Reasoning(ReasoningPart),
    }

    impl ContentPart {
        pub fn get_type(&self) -> ContentPartType {
            match self {
                ContentPart::Text(p) => p.part_type.clone(),
                ContentPart::Image(p) => p.part_type.clone(),
                ContentPart::File(p) => p.part_type.clone(),
                ContentPart::ToolCall(p) => p.part_type.clone(),
                ContentPart::ToolResult(p) => p.part_type.clone(),
                ContentPart::Reasoning(p) => p.part_type.clone(),
            }
        }

        pub fn get_provider_options_mut(&mut self) -> &mut Option<HashMap<String, JsonValue>> {
            match self {
                ContentPart::Text(p) => &mut p.provider_options,
                ContentPart::Image(p) => &mut p.provider_options,
                ContentPart::File(p) => &mut p.provider_options,
                ContentPart::ToolCall(p) => &mut p.provider_options,
                ContentPart::ToolResult(p) => &mut p.provider_options,
                ContentPart::Reasoning(p) => &mut p.provider_options,
            }
        }
    }

    /// Model message
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModelMessage {
        pub role: MessageRole,
        pub content: Vec<ContentPart>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider_options: Option<HashMap<String, JsonValue>>,
    }

    /// API call error for error transformation
    #[derive(Debug, Clone)]
    pub struct ApiCallError {
        pub message: String,
    }

    /// Convert MIME type to modality
    fn mime_to_modality(mime: &str) -> Option<Modality> {
        if mime.starts_with("image/") {
            Some(Modality::Image)
        } else if mime.starts_with("audio/") {
            Some(Modality::Audio)
        } else if mime.starts_with("video/") {
            Some(Modality::Video)
        } else if mime == "application/pdf" {
            Some(Modality::Pdf)
        } else {
            None
        }
    }

    /// Normalize tool call IDs for Claude models
    fn normalize_claude_tool_ids(msgs: Vec<ModelMessage>) -> Vec<ModelMessage> {
        let re = Regex::new(r"[^a-zA-Z0-9_-]").unwrap();
        
        msgs.into_iter().map(|mut msg| {
            if (msg.role == MessageRole::Assistant || msg.role == MessageRole::Tool) {
                msg.content = msg.content.into_iter().map(|mut part| {
                    match &mut part {
                        ContentPart::ToolCall(p) => {
                            p.tool_call_id = re.replace_all(&p.tool_call_id, "_").to_string();
                        }
                        ContentPart::ToolResult(p) => {
                            p.tool_call_id = re.replace_all(&p.tool_call_id, "_").to_string();
                        }
                        _ => {}
                    }
                    part
                }).collect();
            }
            msg
        }).collect()
    }

    /// Normalize tool call IDs for Mistral models (9 alphanumeric chars)
    fn normalize_mistral_tool_ids(msgs: Vec<ModelMessage>) -> Vec<ModelMessage> {
        let re = Regex::new(r"[^a-zA-Z0-9]").unwrap();
        let mut result = Vec::new();

        for (i, mut msg) in msgs.into_iter().enumerate() {
            if msg.role == MessageRole::Assistant || msg.role == MessageRole::Tool {
                msg.content = msg.content.into_iter().map(|mut part| {
                    match &mut part {
                        ContentPart::ToolCall(p) => {
                            let cleaned = re.replace_all(&p.tool_call_id, "").to_string();
                            let truncated: String = cleaned.chars().take(9).collect();
                            p.tool_call_id = format!("{:0<9}", truncated);
                        }
                        ContentPart::ToolResult(p) => {
                            let cleaned = re.replace_all(&p.tool_call_id, "").to_string();
                            let truncated: String = cleaned.chars().take(9).collect();
                            p.tool_call_id = format!("{:0<9}", truncated);
                        }
                        _ => {}
                    }
                    part
                }).collect();
            }

            result.push(msg);

            // Fix message sequence: tool messages cannot be followed by user messages
            // Check next message (if exists) after pushing current
            // This is handled in the loop by checking previous message
        }

        // Post-process to insert assistant messages between tool and user
        let mut fixed = Vec::new();
        for i in 0..result.len() {
            fixed.push(result[i].clone());
            
            if result[i].role == MessageRole::Tool {
                if let Some(next) = result.get(i + 1) {
                    if next.role == MessageRole::User {
                        fixed.push(ModelMessage {
                            role: MessageRole::Assistant,
                            content: vec![ContentPart::Text(TextPart {
                                part_type: ContentPartType::Text,
                                text: "Done.".to_string(),
                                provider_options: None,
                            })],
                            provider_options: None,
                        });
                    }
                }
            }
        }

        fixed
    }

    /// Handle interleaved reasoning content
    fn handle_interleaved_reasoning(msgs: Vec<ModelMessage>, field: &InterleavedField) -> Vec<ModelMessage> {
        if *field != InterleavedField::ReasoningContent {
            return msgs;
        }

        msgs.into_iter().map(|mut msg| {
            if msg.role == MessageRole::Assistant {
                let reasoning_parts: Vec<&ReasoningPart> = msg.content.iter()
                    .filter_map(|p| {
                        if let ContentPart::Reasoning(r) = p {
                            Some(r)
                        } else {
                            None
                        }
                    })
                    .collect();

                let reasoning_text: String = reasoning_parts.iter()
                    .map(|p| p.text.as_str())
                    .collect::<Vec<_>>()
                    .join("");

                // Filter out reasoning parts
                msg.content = msg.content.into_iter()
                    .filter(|p| !matches!(p, ContentPart::Reasoning(_)))
                    .collect();

                if !reasoning_text.is_empty() {
                    let mut provider_options = msg.provider_options.take().unwrap_or_default();
                    let openai_compat = provider_options
                        .entry("openaiCompatible".to_string())
                        .or_insert_with(|| serde_json::json!({}));
                    
                    if let Some(obj) = openai_compat.as_object_mut() {
                        obj.insert("reasoning_content".to_string(), serde_json::json!(reasoning_text));
                    }
                    
                    msg.provider_options = Some(provider_options);
                }
            }
            msg
        }).collect()
    }

    /// Normalize messages for specific models
    fn normalize_messages(msgs: Vec<ModelMessage>, model: &Model) -> Vec<ModelMessage> {
        // Claude normalization
        if model.api.id.contains("claude") {
            return normalize_claude_tool_ids(msgs);
        }

        // Mistral normalization
        if model.provider_id == "mistral" || model.api.id.to_lowercase().contains("mistral") {
            return normalize_mistral_tool_ids(msgs);
        }

        // Interleaved reasoning handling
        if let Interleaved::Config { field } = &model.capabilities.interleaved {
            return handle_interleaved_reasoning(msgs, field);
        }

        msgs
    }

    /// Apply caching hints for supported providers
    fn apply_caching(msgs: Vec<ModelMessage>, provider_id: &str) -> Vec<ModelMessage> {
        let system_msgs: Vec<usize> = msgs.iter()
            .enumerate()
            .filter(|(_, m)| m.role == MessageRole::System)
            .take(2)
            .map(|(i, _)| i)
            .collect();

        let non_system_msgs: Vec<usize> = msgs.iter()
            .enumerate()
            .filter(|(_, m)| m.role != MessageRole::System)
            .map(|(i, _)| i)
            .collect();

        let final_msgs: Vec<usize> = non_system_msgs.into_iter().rev().take(2).collect();

        let cache_indices: std::collections::HashSet<usize> = system_msgs.into_iter()
            .chain(final_msgs.into_iter())
            .collect();

        let cache_options: HashMap<String, JsonValue> = [
            ("anthropic".to_string(), serde_json::json!({ "cacheControl": { "type": "ephemeral" } })),
            ("openrouter".to_string(), serde_json::json!({ "cache_control": { "type": "ephemeral" } })),
            ("bedrock".to_string(), serde_json::json!({ "cachePoint": { "type": "ephemeral" } })),
            ("openaiCompatible".to_string(), serde_json::json!({ "cache_control": { "type": "ephemeral" } })),
        ].into_iter().collect();

        msgs.into_iter()
            .enumerate()
            .map(|(i, mut msg)| {
                if cache_indices.contains(&i) {
                    let should_use_content_options = provider_id != "anthropic" 
                        && !msg.content.is_empty();

                    if should_use_content_options {
                        if let Some(last_content) = msg.content.last_mut() {
                            let opts = last_content.get_provider_options_mut();
                            let mut merged = opts.take().unwrap_or_default();
                            for (k, v) in &cache_options {
                                merged.insert(k.clone(), v.clone());
                            }
                            *opts = Some(merged);
                        }
                    } else {
                        let mut merged = msg.provider_options.take().unwrap_or_default();
                        for (k, v) in &cache_options {
                            merged.insert(k.clone(), v.clone());
                        }
                        msg.provider_options = Some(merged);
                    }
                }
                msg
            })
            .collect()
    }

    /// Filter unsupported media parts
    fn unsupported_parts(msgs: Vec<ModelMessage>, model: &Model) -> Vec<ModelMessage> {
        msgs.into_iter().map(|mut msg| {
            if msg.role != MessageRole::User {
                return msg;
            }

            msg.content = msg.content.into_iter().map(|part| {
                match &part {
                    ContentPart::Image(img) => {
                        // Check for empty base64 image data
                        if img.image.starts_with("data:") {
                            let re = Regex::new(r"^data:([^;]+);base64,(.*)$").unwrap();
                            if let Some(caps) = re.captures(&img.image) {
                                if caps.get(2).map(|m| m.as_str().is_empty()).unwrap_or(true) {
                                    return ContentPart::Text(TextPart {
                                        part_type: ContentPartType::Text,
                                        text: "ERROR: Image file is empty or corrupted. Please provide a valid image.".to_string(),
                                        provider_options: None,
                                    });
                                }
                            }
                        }

                        let mime = img.image.split(';').next()
                            .map(|s| s.replace("data:", ""))
                            .unwrap_or_default();
                        
                        if let Some(modality) = mime_to_modality(&mime) {
                            let supported = match modality {
                                Modality::Text => model.capabilities.input.text,
                                Modality::Audio => model.capabilities.input.audio,
                                Modality::Image => model.capabilities.input.image,
                                Modality::Video => model.capabilities.input.video,
                                Modality::Pdf => model.capabilities.input.pdf,
                            };

                            if !supported {
                                return ContentPart::Text(TextPart {
                                    part_type: ContentPartType::Text,
                                    text: format!("ERROR: Cannot read image (this model does not support {:?} input). Inform the user.", modality),
                                    provider_options: None,
                                });
                            }
                        }
                        part
                    }
                    ContentPart::File(file) => {
                        if let Some(modality) = mime_to_modality(&file.media_type) {
                            let supported = match modality {
                                Modality::Text => model.capabilities.input.text,
                                Modality::Audio => model.capabilities.input.audio,
                                Modality::Image => model.capabilities.input.image,
                                Modality::Video => model.capabilities.input.video,
                                Modality::Pdf => model.capabilities.input.pdf,
                            };

                            if !supported {
                                let name = file.filename.as_ref()
                                    .map(|f| format!("\"{}\"", f))
                                    .unwrap_or_else(|| format!("{:?}", modality));
                                
                                return ContentPart::Text(TextPart {
                                    part_type: ContentPartType::Text,
                                    text: format!("ERROR: Cannot read {} (this model does not support {:?} input). Inform the user.", name, modality),
                                    provider_options: None,
                                });
                            }
                        }
                        part
                    }
                    _ => part,
                }
            }).collect();

            msg
        }).collect()
    }

    /// Transform messages for a specific model
    pub fn message(msgs: Vec<ModelMessage>, model: &Model) -> Vec<ModelMessage> {
        let msgs = unsupported_parts(msgs, model);
        let msgs = normalize_messages(msgs, model);

        // Apply caching for Anthropic-based models
        if model.provider_id == "anthropic"
            || model.api.id.contains("anthropic")
            || model.api.id.contains("claude")
            || model.api.npm == "@ai-sdk/anthropic"
        {
            return apply_caching(msgs, &model.provider_id);
        }

        msgs
    }

    /// Get temperature setting for model
    pub fn temperature(model: &Model) -> Option<f64> {
        let id = model.id.to_lowercase();
        
        if id.contains("qwen") {
            return Some(0.55);
        }
        if id.contains("claude") {
            return None;
        }
        if id.contains("gemini") {
            return Some(1.0);
        }
        if id.contains("glm-4.6") || id.contains("glm-4.7") {
            return Some(1.0);
        }
        if id.contains("minimax-m2") {
            return Some(1.0);
        }
        if id.contains("kimi-k2") {
            return if id.contains("thinking") { Some(1.0) } else { Some(0.6) };
        }

        None
    }

    /// Get top_p setting for model
    pub fn top_p(model: &Model) -> Option<f64> {
        let id = model.id.to_lowercase();

        if id.contains("qwen") {
            return Some(1.0);
        }
        if id.contains("minimax-m2") {
            return if id.contains("m2.1") { Some(0.9) } else { Some(0.95) };
        }
        if id.contains("gemini") {
            return Some(0.95);
        }

        None
    }

    /// Get top_k setting for model
    pub fn top_k(model: &Model) -> Option<i64> {
        let id = model.id.to_lowercase();

        if id.contains("minimax-m2") {
            return Some(20);
        }
        if id.contains("gemini") {
            return Some(64);
        }

        None
    }

    /// Get provider-specific options
    pub fn options(
        model: &Model,
        session_id: &str,
        provider_options: Option<&HashMap<String, JsonValue>>,
    ) -> HashMap<String, JsonValue> {
        let mut result = HashMap::new();

        if model.api.npm == "@openrouter/ai-sdk-provider" {
            result.insert("usage".to_string(), serde_json::json!({ "include": true }));
            if model.api.id.contains("gemini-3") {
                result.insert("reasoning".to_string(), serde_json::json!({ "effort": "high" }));
            }
        }

        if model.provider_id == "baseten"
            || (model.provider_id == "opencode"
                && ["kimi-k2-thinking", "glm-4.6"].contains(&model.api.id.as_str()))
        {
            result.insert("chat_template_args".to_string(), serde_json::json!({ "enable_thinking": true }));
        }

        if model.provider_id == "openai"
            || provider_options.map(|o| o.contains_key("setCacheKey")).unwrap_or(false)
        {
            result.insert("promptCacheKey".to_string(), serde_json::json!(session_id));
        }

        if model.api.npm == "@ai-sdk/google" || model.api.npm == "@ai-sdk/google-vertex" {
            let mut thinking_config = serde_json::json!({ "includeThoughts": true });
            if model.api.id.contains("gemini-3") {
                if let Some(obj) = thinking_config.as_object_mut() {
                    obj.insert("thinkingLevel".to_string(), serde_json::json!("high"));
                }
            }
            result.insert("thinkingConfig".to_string(), thinking_config);
        }

        if model.api.id.contains("gpt-5") && !model.api.id.contains("gpt-5-chat") {
            if model.provider_id.contains("codex") {
                result.insert("store".to_string(), serde_json::json!(false));
            }

            if !model.api.id.contains("codex") && !model.api.id.contains("gpt-5-pro") {
                result.insert("reasoningEffort".to_string(), serde_json::json!("medium"));
            }

            if model.api.id.ends_with("gpt-5.") && model.provider_id != "azure" {
                result.insert("textVerbosity".to_string(), serde_json::json!("low"));
            }

            if model.provider_id.starts_with("opencode") {
                result.insert("promptCacheKey".to_string(), serde_json::json!(session_id));
                result.insert("include".to_string(), serde_json::json!(["reasoning.encrypted_content"]));
                result.insert("reasoningSummary".to_string(), serde_json::json!("auto"));
            }
        }

        result
    }

    /// Get options for small/fast model usage
    pub fn small_options(model: &Model) -> HashMap<String, JsonValue> {
        let mut options = HashMap::new();

        if model.provider_id == "openai" || model.api.id.contains("gpt-5") {
            if model.api.id.contains("5.") {
                options.insert("reasoningEffort".to_string(), serde_json::json!("low"));
            } else {
                options.insert("reasoningEffort".to_string(), serde_json::json!("minimal"));
            }
        }

        if model.provider_id == "google" {
            options.insert("thinkingConfig".to_string(), serde_json::json!({ "thinkingBudget": 0 }));
        }

        options
    }

    /// Map options to provider-specific format
    pub fn provider_options(model: &Model, options: HashMap<String, JsonValue>) -> HashMap<String, JsonValue> {
        let key = match model.api.npm.as_str() {
            "@ai-sdk/openai" | "@ai-sdk/azure" => "openai",
            "@ai-sdk/amazon-bedrock" => "bedrock",
            "@ai-sdk/anthropic" => "anthropic",
            "@ai-sdk/google" => "google",
            "@ai-sdk/gateway" => "gateway",
            "@openrouter/ai-sdk-provider" => "openrouter",
            _ => &model.provider_id,
        };

        let mut result = HashMap::new();
        result.insert(key.to_string(), serde_json::json!(options));
        result
    }

    /// Calculate max output tokens
    pub fn max_output_tokens(
        npm: &str,
        options: &HashMap<String, JsonValue>,
        model_limit: i64,
        global_limit: i64,
    ) -> i64 {
        let model_cap = if model_limit > 0 { model_limit } else { global_limit };
        let standard_limit = std::cmp::min(model_cap, global_limit);

        if npm == "@ai-sdk/anthropic" {
            if let Some(thinking) = options.get("thinking") {
                let budget_tokens = thinking.get("budgetTokens")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let enabled = thinking.get("type")
                    .and_then(|v| v.as_str())
                    .map(|s| s == "enabled")
                    .unwrap_or(false);

                if enabled && budget_tokens > 0 {
                    if budget_tokens + standard_limit <= model_cap {
                        return standard_limit;
                    }
                    return model_cap - budget_tokens;
                }
            }
        }

        standard_limit
    }

    /// Sanitize JSON schema for specific providers
    pub fn schema(model: &Model, mut schema: JsonValue) -> JsonValue {
        // Convert integer enums to string enums for Google/Gemini
        if model.provider_id == "google" || model.api.id.contains("gemini") {
            schema = sanitize_gemini_schema(schema);
        }

        schema
    }

    /// Recursively sanitize schema for Gemini
    fn sanitize_gemini_schema(obj: JsonValue) -> JsonValue {
        match obj {
            JsonValue::Null => JsonValue::Null,
            JsonValue::Bool(b) => JsonValue::Bool(b),
            JsonValue::Number(n) => JsonValue::Number(n),
            JsonValue::String(s) => JsonValue::String(s),
            JsonValue::Array(arr) => {
                JsonValue::Array(arr.into_iter().map(sanitize_gemini_schema).collect())
            }
            JsonValue::Object(mut map) => {
                // Convert enum values to strings
                if let Some(JsonValue::Array(enum_vals)) = map.get("enum") {
                    let string_vals: Vec<JsonValue> = enum_vals.iter()
                        .map(|v| match v {
                            JsonValue::String(s) => JsonValue::String(s.clone()),
                            JsonValue::Number(n) => JsonValue::String(n.to_string()),
                            JsonValue::Bool(b) => JsonValue::String(b.to_string()),
                            other => other.clone(),
                        })
                        .collect();
                    map.insert("enum".to_string(), JsonValue::Array(string_vals));

                    // Change integer/number type to string if has enum
                    if let Some(JsonValue::String(type_str)) = map.get("type") {
                        if type_str == "integer" || type_str == "number" {
                            map.insert("type".to_string(), JsonValue::String("string".to_string()));
                        }
                    }
                }

                // Recursively process nested objects
                let result: serde_json::Map<String, JsonValue> = map.into_iter()
                    .map(|(k, v)| (k, sanitize_gemini_schema(v)))
                    .collect();

                let mut result_obj = JsonValue::Object(result);

                // Filter required array to only include existing properties
                if let JsonValue::Object(ref mut obj) = result_obj {
                    if obj.get("type").and_then(|v| v.as_str()) == Some("object") {
                        if let (Some(JsonValue::Object(props)), Some(JsonValue::Array(required))) = 
                            (obj.get("properties"), obj.get("required").cloned())
                        {
                            let filtered: Vec<JsonValue> = required.into_iter()
                                .filter(|r| {
                                    r.as_str().map(|s| props.contains_key(s)).unwrap_or(false)
                                })
                                .collect();
                            obj.insert("required".to_string(), JsonValue::Array(filtered));
                        }
                    }

                    // Ensure array type has items
                    if obj.get("type").and_then(|v| v.as_str()) == Some("array") {
                        if !obj.contains_key("items") {
                            obj.insert("items".to_string(), serde_json::json!({}));
                        }
                    }
                }

                result_obj
            }
        }
    }

    /// Transform error message for specific providers
    pub fn error(provider_id: &str, error: &ApiCallError) -> String {
        let mut message = error.message.clone();

        if provider_id == "github-copilot" && message.contains("The requested model is not supported") {
            message.push_str("\n\nMake sure the model is enabled in your copilot settings: https://github.com/settings/copilot/features");
        }

        message
    }
}

pub use provider_transform::*;
