use crate::provider::provider::Provider;
use crate::util::log::Log;
use serde::{Deserialize, Serialize};
use crate::provider::transform::ProviderTransform;
use crate::config::config::Config;
use crate::project::instance::Instance;
use crate::agent::agent::Agent;
use crate::session::message_v2::MessageV2;
use crate::plugin::Plugin;
use crate::session::system::SystemPrompt;
use crate::tool::registry::ToolRegistry;
use crate::flag::flag::Flag;

// Placeholder types and functions
type ModelMessage = serde_json::Value;
type Tool = serde_json::Value;
type ToolSet = serde_json::Value;
type StreamTextResult<T, U> = serde_json::Value;

fn merge_deep(a: serde_json::Value, b: serde_json::Value) -> serde_json::Value {
    // Placeholder implementation
    a
}

async fn stream_text(_params: &serde_json::Value) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
    // Placeholder
    Ok(serde_json::Value::Null)
}

fn wrap_language_model(_params: &serde_json::Value) -> serde_json::Value {
    // Placeholder
    serde_json::Value::Null
}

pub mod LLM {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create(&serde_json::json!({"service": "llm"}));
    }

    pub const OUTPUT_TOKEN_MAX: i64 = if let Some(max) = Flag::opencode_experimental_output_token_max() { max } else { 32_000 };

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StreamInput {
        pub user: MessageV2::User,
        pub session_id: String,
        pub model: Provider::Model,
        pub agent: Agent::Info,
        pub system: Vec<String>,
        pub abort: tokio::sync::oneshot::Receiver<()>,
        pub messages: Vec<ModelMessage>,
        pub small: Option<bool>,
        pub tools: std::collections::HashMap<String, Tool>,
        pub retries: Option<i32>,
    }

    pub type StreamOutput = serde_json::Value; // Placeholder for StreamTextResult<ToolSet, serde_json::Value>

    pub async fn stream(input: StreamInput) -> Result<StreamOutput, Box<dyn std::error::Error + Send + Sync>> {
        let mut l = LOG.clone();
        // Assuming Log has tag method, simplified
        l.info("stream", &serde_json::json!({
            "modelID": input.model.id,
            "providerID": input.model.provider_id,
        }));
        let (language, cfg) = tokio::try_join!(
            Provider::get_language(&input.model),
            Config::get()
        )?;

        let mut system = SystemPrompt::header(&input.model.provider_id);
        let prompt_parts: Vec<String> = [
            if let Some(prompt) = &input.agent.prompt {
                vec![prompt.clone()]
            } else {
                SystemPrompt::provider(&input.model)
            },
            input.system,
            if let Some(sys) = &input.user.system {
                vec![sys.clone()]
            } else {
                vec![]
            },
        ].into_iter().flatten().filter(|x| !x.is_empty()).collect();
        system.push(prompt_parts.join("\n"));

        let header = system[0].clone();
        let original = system.clone();
        let mut system_ref = system;
        Plugin::trigger("experimental.chat.system.transform", &serde_json::json!({}), &serde_json::json!({"system": system_ref})).await?;
        if system_ref.is_empty() {
            system_ref = original;
        }
        // rejoin to maintain 2-part structure for caching if header unchanged
        if system_ref.len() > 2 && system_ref[0] == header {
            let rest: Vec<String> = system_ref[1..].to_vec();
            system_ref = vec![header, rest.join("\n")];
        }

        let provider = Provider::get_provider(&input.model.provider_id).await?;

        let params = Plugin::trigger(
            "chat.params",
            &serde_json::json!({
                "sessionID": input.session_id,
                "agent": input.agent,
                "model": input.model,
                "provider": provider,
                "message": input.user,
            }),
            &serde_json::json!({
                "temperature": if input.model.capabilities.temperature {
                    Some(input.agent.temperature.unwrap_or_else(|| ProviderTransform::temperature(&input.model)))
                } else {
                    None
                },
                "topP": input.agent.top_p.unwrap_or_else(|| ProviderTransform::top_p(&input.model)),
                "topK": ProviderTransform::top_k(&input.model),
                "options": {
                    let mut opts = ProviderTransform::options(&input.model, &input.session_id, &provider.options);
                    if input.small.unwrap_or(false) {
                        opts = merge_deep(opts, ProviderTransform::small_options(&input.model));
                    }
                    opts = merge_deep(opts, input.model.options.clone());
                    opts = merge_deep(opts, input.agent.options.clone());
                    opts
                },
            }),
        ).await?;

        l.info("params", &params);

        let max_output_tokens = ProviderTransform::max_output_tokens(
            &input.model.api.npm,
            &params["options"],
            input.model.limit.output,
            OUTPUT_TOKEN_MAX,
        );

        let tools = resolve_tools(&input).await?;

        // Simplified streamText call
        let result = stream_text(&serde_json::json!({
            "onError": |error| {
                l.error("stream error", &serde_json::json!({"error": error}));
            },
            "experimental_repairToolCall": |failed| async move {
                let lower = failed["toolCall"]["toolName"].as_str().unwrap().to_lowercase();
                if lower != failed["toolCall"]["toolName"].as_str().unwrap() && tools.contains_key(&lower) {
                    l.info("repairing tool call", &serde_json::json!({
                        "tool": failed["toolCall"]["toolName"],
                        "repaired": lower,
                    }));
                    let mut repaired = failed["toolCall"].clone();
                    repaired["toolName"] = serde_json::Value::String(lower);
                    repaired
                } else {
                    let mut repaired = failed["toolCall"].clone();
                    repaired["input"] = serde_json::Value::String(serde_json::json!({
                        "tool": failed["toolCall"]["toolName"],
                        "error": failed["error"]["message"],
                    }).to_string());
                    repaired["toolName"] = serde_json::Value::String("invalid".to_string());
                    repaired
                }
            },
            "temperature": params["temperature"],
            "topP": params["topP"],
            "topK": params["topK"],
            "providerOptions": ProviderTransform::provider_options(&input.model, &params["options"]),
            "activeTools": tools.keys().filter(|&k| k != "invalid").collect::<Vec<_>>(),
            "tools": tools,
            "maxOutputTokens": max_output_tokens,
            "abortSignal": input.abort,
            "headers": {
                let mut headers = std::collections::HashMap::new();
                if input.model.provider_id.starts_with("opencode") {
                    headers.insert("x-opencode-project".to_string(), serde_json::Value::String(Instance::project().id.clone()));
                    headers.insert("x-opencode-session".to_string(), serde_json::Value::String(input.session_id.clone()));
                    headers.insert("x-opencode-request".to_string(), serde_json::Value::String(input.user.id.clone()));
                    headers.insert("x-opencode-client".to_string(), serde_json::Value::String(Flag::opencode_client()));
                }
                for (k, v) in &input.model.headers {
                    headers.insert(k.clone(), v.clone());
                }
                headers
            },
            "maxRetries": input.retries.unwrap_or(0),
            "messages": {
                let mut msgs = system_ref.into_iter().map(|x| serde_json::json!({
                    "role": "system",
                    "content": x,
                })).collect::<Vec<_>>();
                msgs.extend(input.messages);
                msgs
            },
            "model": wrap_language_model(&serde_json::json!({
                "model": language,
                "middleware": [
                    {
                        "transformParams": |args| async move {
                            if args["type"] == "stream" {
                                args["params"]["prompt"] = ProviderTransform::message(&args["params"]["prompt"], &input.model);
                            }
                            args["params"].clone()
                        },
                    },
                ],
            })),
            "experimental_telemetry": {"isEnabled": cfg.experimental.as_ref().and_then(|e| e.open_telemetry).unwrap_or(false)},
        })).await?;

        Ok(result)
    }

    async fn resolve_tools(input: &StreamInput) -> Result<std::collections::HashMap<String, Tool>, Box<dyn std::error::Error + Send + Sync>> {
        let mut enabled = input.agent.tools.clone();
        enabled = merge_deep(enabled, ToolRegistry::enabled(&input.agent).await?);
        if let Some(user_tools) = &input.user.tools {
            enabled = merge_deep(enabled, user_tools.clone());
        }
        let mut tools = input.tools.clone();
        let keys_to_remove: Vec<String> = enabled.as_object().unwrap().iter()
            .filter(|(_, v)| v.as_bool() == Some(false))
            .map(|(k, _)| k.clone())
            .collect();
        for key in keys_to_remove {
            tools.remove(&key);
        }
        Ok(tools)
    }
}
