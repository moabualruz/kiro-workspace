// Translated from TypeScript: src/provider/provider.ts
// Provider management and model resolution

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::auth::Auth;
use crate::config::Config;
use crate::env::Env;
use crate::flag::Flag;
use crate::plugin::Plugin;
use crate::project::instance::Instance;
use crate::util::error::NamedError;
use crate::util::log::Log;

use super::models_dev::ModelsDev;

/// Provider namespace - manages AI providers and their models
pub mod provider {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("provider");
    }

    /// Bundled provider SDKs (npm package names mapped to creators)
    /// In Rust, we don't have dynamic module loading like Node.js
    /// This is represented as a static list for reference
    pub static BUNDLED_PROVIDERS: &[&str] = &[
        "@ai-sdk/amazon-bedrock",
        "@ai-sdk/anthropic",
        "@ai-sdk/azure",
        "@ai-sdk/google",
        "@ai-sdk/google-vertex",
        "@ai-sdk/google-vertex/anthropic",
        "@ai-sdk/openai",
        "@ai-sdk/openai-compatible",
        "@openrouter/ai-sdk-provider",
        "@ai-sdk/xai",
        "@ai-sdk/mistral",
        "@ai-sdk/groq",
        "@ai-sdk/deepinfra",
        "@ai-sdk/cerebras",
        "@ai-sdk/cohere",
        "@ai-sdk/gateway",
        "@ai-sdk/togetherai",
        "@ai-sdk/perplexity",
        "@ai-sdk/github-copilot",
    ];

    /// Interleaved thinking field
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "snake_case")]
    pub enum InterleavedField {
        ReasoningContent,
        ReasoningDetails,
    }

    /// Interleaved thinking configuration
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(untagged)]
    pub enum Interleaved {
        Enabled(bool),
        Config { field: InterleavedField },
    }

    /// Model modality capabilities
    #[derive(Debug, Clone, Serialize, Deserialize, Default)]
    pub struct ModalityCapabilities {
        pub text: bool,
        pub audio: bool,
        pub image: bool,
        pub video: bool,
        pub pdf: bool,
    }

    /// Model capabilities
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Capabilities {
        pub temperature: bool,
        pub reasoning: bool,
        pub attachment: bool,
        pub toolcall: bool,
        pub input: ModalityCapabilities,
        pub output: ModalityCapabilities,
        pub interleaved: Interleaved,
    }

    /// Cache cost configuration
    #[derive(Debug, Clone, Serialize, Deserialize, Default)]
    pub struct CacheCost {
        pub read: f64,
        pub write: f64,
    }

    /// Cost for context over 200k tokens
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ExperimentalOver200kCost {
        pub input: f64,
        pub output: f64,
        pub cache: CacheCost,
    }

    /// Model cost configuration
    #[derive(Debug, Clone, Serialize, Deserialize, Default)]
    pub struct ModelCost {
        pub input: f64,
        pub output: f64,
        pub cache: CacheCost,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub experimental_over_200k: Option<ExperimentalOver200kCost>,
    }

    /// Model limits
    #[derive(Debug, Clone, Serialize, Deserialize, Default)]
    pub struct ModelLimit {
        pub context: i64,
        pub output: i64,
    }

    /// Model API configuration
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModelApi {
        pub id: String,
        pub url: String,
        pub npm: String,
    }

    /// Model status
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "lowercase")]
    pub enum ModelStatus {
        Alpha,
        Beta,
        Deprecated,
        Active,
    }

    impl Default for ModelStatus {
        fn default() -> Self {
            ModelStatus::Active
        }
    }

    /// Complete model definition
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Model {
        pub id: String,
        pub provider_id: String,
        pub api: ModelApi,
        pub name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub family: Option<String>,
        pub capabilities: Capabilities,
        pub cost: ModelCost,
        pub limit: ModelLimit,
        #[serde(default)]
        pub status: ModelStatus,
        #[serde(default)]
        pub options: HashMap<String, JsonValue>,
        #[serde(default)]
        pub headers: HashMap<String, String>,
        pub release_date: String,
    }

    /// Provider source type
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "lowercase")]
    pub enum ProviderSource {
        Env,
        Config,
        Custom,
        Api,
    }

    /// Provider information
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Info {
        pub id: String,
        pub name: String,
        pub source: ProviderSource,
        pub env: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub key: Option<String>,
        #[serde(default)]
        pub options: HashMap<String, JsonValue>,
        pub models: HashMap<String, Model>,
    }

    /// Custom loader result
    #[derive(Debug, Clone)]
    pub struct CustomLoaderResult {
        pub autoload: bool,
        pub options: HashMap<String, JsonValue>,
        // getModel would be a closure - represented differently in Rust
    }

    /// Convert ModelsDev.Model to Provider.Model
    fn from_models_dev_model(provider: &ModelsDev::Provider, model: &ModelsDev::Model) -> Model {
        let input_modalities = model.modalities.as_ref().map(|m| &m.input);
        let output_modalities = model.modalities.as_ref().map(|m| &m.output);

        Model {
            id: model.id.clone(),
            provider_id: provider.id.clone(),
            name: model.name.clone(),
            family: model.family.clone(),
            api: ModelApi {
                id: model.id.clone(),
                url: provider.api.clone().unwrap_or_default(),
                npm: model.provider.as_ref()
                    .map(|p| p.npm.clone())
                    .or_else(|| provider.npm.clone())
                    .unwrap_or_else(|| provider.id.clone()),
            },
            status: model.status.as_ref()
                .map(|s| match s {
                    ModelsDev::ModelStatus::Alpha => ModelStatus::Alpha,
                    ModelsDev::ModelStatus::Beta => ModelStatus::Beta,
                    ModelsDev::ModelStatus::Deprecated => ModelStatus::Deprecated,
                })
                .unwrap_or(ModelStatus::Active),
            headers: model.headers.clone().unwrap_or_default(),
            options: model.options.clone(),
            cost: ModelCost {
                input: model.cost.as_ref().map(|c| c.input).unwrap_or(0.0),
                output: model.cost.as_ref().map(|c| c.output).unwrap_or(0.0),
                cache: CacheCost {
                    read: model.cost.as_ref().and_then(|c| c.cache_read).unwrap_or(0.0),
                    write: model.cost.as_ref().and_then(|c| c.cache_write).unwrap_or(0.0),
                },
                experimental_over_200k: model.cost.as_ref()
                    .and_then(|c| c.context_over_200k.as_ref())
                    .map(|over| ExperimentalOver200kCost {
                        input: over.input,
                        output: over.output,
                        cache: CacheCost {
                            read: over.cache_read.unwrap_or(0.0),
                            write: over.cache_write.unwrap_or(0.0),
                        },
                    }),
            },
            limit: ModelLimit {
                context: model.limit.context,
                output: model.limit.output,
            },
            capabilities: Capabilities {
                temperature: model.temperature,
                reasoning: model.reasoning,
                attachment: model.attachment,
                toolcall: model.tool_call,
                input: ModalityCapabilities {
                    text: input_modalities.map(|m| m.contains(&ModelsDev::Modality::Text)).unwrap_or(false),
                    audio: input_modalities.map(|m| m.contains(&ModelsDev::Modality::Audio)).unwrap_or(false),
                    image: input_modalities.map(|m| m.contains(&ModelsDev::Modality::Image)).unwrap_or(false),
                    video: input_modalities.map(|m| m.contains(&ModelsDev::Modality::Video)).unwrap_or(false),
                    pdf: input_modalities.map(|m| m.contains(&ModelsDev::Modality::Pdf)).unwrap_or(false),
                },
                output: ModalityCapabilities {
                    text: output_modalities.map(|m| m.contains(&ModelsDev::Modality::Text)).unwrap_or(false),
                    audio: output_modalities.map(|m| m.contains(&ModelsDev::Modality::Audio)).unwrap_or(false),
                    image: output_modalities.map(|m| m.contains(&ModelsDev::Modality::Image)).unwrap_or(false),
                    video: output_modalities.map(|m| m.contains(&ModelsDev::Modality::Video)).unwrap_or(false),
                    pdf: output_modalities.map(|m| m.contains(&ModelsDev::Modality::Pdf)).unwrap_or(false),
                },
                interleaved: model.interleaved.as_ref()
                    .map(|i| match i {
                        ModelsDev::Interleaved::Enabled(b) => Interleaved::Enabled(*b),
                        ModelsDev::Interleaved::Config { field } => Interleaved::Config {
                            field: match field {
                                ModelsDev::InterleavedField::ReasoningContent => InterleavedField::ReasoningContent,
                                ModelsDev::InterleavedField::ReasoningDetails => InterleavedField::ReasoningDetails,
                            },
                        },
                    })
                    .unwrap_or(Interleaved::Enabled(false)),
            },
            release_date: model.release_date.clone(),
        }
    }

    /// Convert ModelsDev.Provider to Provider.Info
    pub fn from_models_dev_provider(provider: &ModelsDev::Provider) -> Info {
        let models: HashMap<String, Model> = provider.models
            .iter()
            .map(|(id, model)| (id.clone(), from_models_dev_model(provider, model)))
            .collect();

        Info {
            id: provider.id.clone(),
            source: ProviderSource::Custom,
            name: provider.name.clone(),
            env: provider.env.clone(),
            key: None,
            options: HashMap::new(),
            models,
        }
    }

    /// Provider state
    struct State {
        providers: HashMap<String, Info>,
        // sdk and modelLoaders would be runtime-specific in Rust
    }

    lazy_static::lazy_static! {
        static ref STATE: Arc<RwLock<Option<State>>> = Arc::new(RwLock::new(None));
    }

    /// Custom loader for Anthropic
    async fn anthropic_loader() -> CustomLoaderResult {
        let mut options = HashMap::new();
        let mut headers = HashMap::new();
        headers.insert(
            "anthropic-beta".to_string(),
            serde_json::json!("claude-code-20250219,interleaved-thinking-2025-05-14,fine-grained-tool-streaming-2025-05-14"),
        );
        options.insert("headers".to_string(), serde_json::json!(headers));

        CustomLoaderResult {
            autoload: false,
            options,
        }
    }

    /// Custom loader for OpenRouter
    async fn openrouter_loader() -> CustomLoaderResult {
        let mut options = HashMap::new();
        let mut headers = HashMap::new();
        headers.insert("HTTP-Referer".to_string(), serde_json::json!("https://opencode.ai/"));
        headers.insert("X-Title".to_string(), serde_json::json!("opencode"));
        options.insert("headers".to_string(), serde_json::json!(headers));

        CustomLoaderResult {
            autoload: false,
            options,
        }
    }

    /// Custom loader for Cerebras
    async fn cerebras_loader() -> CustomLoaderResult {
        let mut options = HashMap::new();
        let mut headers = HashMap::new();
        headers.insert("X-Cerebras-3rd-Party-Integration".to_string(), serde_json::json!("opencode"));
        options.insert("headers".to_string(), serde_json::json!(headers));

        CustomLoaderResult {
            autoload: false,
            options,
        }
    }

    /// Custom loader for Google Vertex
    async fn google_vertex_loader() -> CustomLoaderResult {
        let project = Env::get("GOOGLE_CLOUD_PROJECT")
            .or_else(|| Env::get("GCP_PROJECT"))
            .or_else(|| Env::get("GCLOUD_PROJECT"));
        
        let location = Env::get("GOOGLE_CLOUD_LOCATION")
            .or_else(|| Env::get("VERTEX_LOCATION"))
            .unwrap_or_else(|| "us-east5".to_string());

        if let Some(proj) = project {
            let mut options = HashMap::new();
            options.insert("project".to_string(), serde_json::json!(proj));
            options.insert("location".to_string(), serde_json::json!(location));

            CustomLoaderResult {
                autoload: true,
                options,
            }
        } else {
            CustomLoaderResult {
                autoload: false,
                options: HashMap::new(),
            }
        }
    }

    /// Custom loader for Amazon Bedrock
    async fn amazon_bedrock_loader() -> CustomLoaderResult {
        let aws_profile = Env::get("AWS_PROFILE");
        let aws_access_key_id = Env::get("AWS_ACCESS_KEY_ID");
        let aws_bearer_token = Env::get("AWS_BEARER_TOKEN_BEDROCK");
        let aws_region = Env::get("AWS_REGION").unwrap_or_else(|| "us-east-1".to_string());

        if aws_profile.is_none() && aws_access_key_id.is_none() && aws_bearer_token.is_none() {
            return CustomLoaderResult {
                autoload: false,
                options: HashMap::new(),
            };
        }

        let mut options = HashMap::new();
        options.insert("region".to_string(), serde_json::json!(aws_region));
        // credentialProvider would require AWS SDK integration

        CustomLoaderResult {
            autoload: true,
            options,
        }
    }

    /// Initialize provider state
    async fn init_state() -> Result<State, Box<dyn std::error::Error + Send + Sync>> {
        let _timer = LOG.time("state");
        
        let config = Config::get().await?;
        let models_dev = ModelsDev::get().await?;
        
        let mut database: HashMap<String, Info> = models_dev
            .iter()
            .map(|(id, provider)| (id.clone(), from_models_dev_provider(provider)))
            .collect();

        let disabled: HashSet<String> = config.disabled_providers
            .clone()
            .unwrap_or_default()
            .into_iter()
            .collect();

        let enabled: Option<HashSet<String>> = config.enabled_providers
            .clone()
            .map(|v| v.into_iter().collect());

        let is_provider_allowed = |provider_id: &str| -> bool {
            if let Some(ref enabled_set) = enabled {
                if !enabled_set.contains(provider_id) {
                    return false;
                }
            }
            !disabled.contains(provider_id)
        };

        let mut providers: HashMap<String, Info> = HashMap::new();

        LOG.info("init", &serde_json::json!({}));

        // Add GitHub Copilot Enterprise provider inheriting from GitHub Copilot
        if let Some(github_copilot) = database.get("github-copilot").cloned() {
            let mut enterprise = github_copilot.clone();
            enterprise.id = "github-copilot-enterprise".to_string();
            enterprise.name = "GitHub Copilot Enterprise".to_string();
            for (_, model) in enterprise.models.iter_mut() {
                model.provider_id = "github-copilot-enterprise".to_string();
            }
            database.insert("github-copilot-enterprise".to_string(), enterprise);
        }

        // Merge provider helper
        let merge_provider = |providers: &mut HashMap<String, Info>,
                              database: &HashMap<String, Info>,
                              provider_id: &str,
                              partial: PartialInfo| {
            if let Some(existing) = providers.get_mut(provider_id) {
                if let Some(source) = partial.source {
                    existing.source = source;
                }
                if let Some(key) = partial.key {
                    existing.key = Some(key);
                }
                if let Some(env) = partial.env {
                    existing.env = env;
                }
                if let Some(name) = partial.name {
                    existing.name = name;
                }
                for (k, v) in partial.options {
                    existing.options.insert(k, v);
                }
            } else if let Some(db_provider) = database.get(provider_id) {
                let mut new_provider = db_provider.clone();
                if let Some(source) = partial.source {
                    new_provider.source = source;
                }
                if let Some(key) = partial.key {
                    new_provider.key = Some(key);
                }
                if let Some(env) = partial.env {
                    new_provider.env = env;
                }
                if let Some(name) = partial.name {
                    new_provider.name = name;
                }
                for (k, v) in partial.options {
                    new_provider.options.insert(k, v);
                }
                providers.insert(provider_id.to_string(), new_provider);
            }
        };

        // Load from environment variables
        let env_vars = Env::all();
        for (provider_id, provider) in database.iter() {
            if disabled.contains(provider_id) {
                continue;
            }
            let api_key = provider.env.iter()
                .find_map(|key| env_vars.get(key).cloned());
            
            if let Some(key) = api_key {
                merge_provider(
                    &mut providers,
                    &database,
                    provider_id,
                    PartialInfo {
                        source: Some(ProviderSource::Env),
                        key: if provider.env.len() == 1 { Some(key) } else { None },
                        ..Default::default()
                    },
                );
            }
        }

        // Load from auth store
        let auth_entries = Auth::all().await?;
        for (provider_id, auth_value) in auth_entries {
            if disabled.contains(&provider_id) {
                continue;
            }
            if let crate::auth::AuthValue::Api { key } = auth_value {
                merge_provider(
                    &mut providers,
                    &database,
                    &provider_id,
                    PartialInfo {
                        source: Some(ProviderSource::Api),
                        key: Some(key),
                        ..Default::default()
                    },
                );
            }
        }

        // Apply custom loaders
        let custom_loaders: Vec<(&str, CustomLoaderResult)> = vec![
            ("anthropic", anthropic_loader().await),
            ("openrouter", openrouter_loader().await),
            ("cerebras", cerebras_loader().await),
            ("google-vertex", google_vertex_loader().await),
            ("amazon-bedrock", amazon_bedrock_loader().await),
        ];

        for (provider_id, result) in custom_loaders {
            if disabled.contains(provider_id) {
                continue;
            }
            if result.autoload || providers.contains_key(provider_id) {
                merge_provider(
                    &mut providers,
                    &database,
                    provider_id,
                    PartialInfo {
                        source: Some(ProviderSource::Custom),
                        options: result.options,
                        ..Default::default()
                    },
                );
            }
        }

        // Filter providers and models
        let mut to_remove = Vec::new();
        for (provider_id, provider) in providers.iter_mut() {
            if !is_provider_allowed(provider_id) {
                to_remove.push(provider_id.clone());
                continue;
            }

            // Update GitHub Copilot models npm
            if provider_id == "github-copilot" || provider_id == "github-copilot-enterprise" {
                for (_, model) in provider.models.iter_mut() {
                    model.api.npm = "@ai-sdk/github-copilot".to_string();
                }
            }

            // Filter out certain models
            let models_to_remove: Vec<String> = provider.models.iter()
                .filter(|(model_id, model)| {
                    // Remove gpt-5-chat-latest
                    if *model_id == "gpt-5-chat-latest" {
                        return true;
                    }
                    // Remove openrouter gpt-5-chat
                    if provider_id == "openrouter" && *model_id == "openai/gpt-5-chat" {
                        return true;
                    }
                    // Remove alpha models unless experimental flag is set
                    if model.status == ModelStatus::Alpha && !Flag::opencode_enable_experimental_models() {
                        return true;
                    }
                    false
                })
                .map(|(id, _)| id.clone())
                .collect();

            for model_id in models_to_remove {
                provider.models.remove(&model_id);
            }

            // Remove providers with no models
            if provider.models.is_empty() {
                to_remove.push(provider_id.clone());
                continue;
            }

            LOG.info("found", &serde_json::json!({ "providerID": provider_id }));
        }

        for provider_id in to_remove {
            providers.remove(&provider_id);
        }

        Ok(State { providers })
    }

    /// Partial provider info for merging
    #[derive(Default)]
    struct PartialInfo {
        source: Option<ProviderSource>,
        key: Option<String>,
        env: Option<Vec<String>>,
        name: Option<String>,
        options: HashMap<String, JsonValue>,
    }

    /// Get or initialize state
    async fn state() -> Result<Arc<RwLock<State>>, Box<dyn std::error::Error + Send + Sync>> {
        let mut guard = STATE.write().await;
        if guard.is_none() {
            *guard = Some(init_state().await?);
        }
        Ok(Arc::new(RwLock::new(guard.take().unwrap())))
    }

    /// List all available providers
    pub async fn list() -> Result<HashMap<String, Info>, Box<dyn std::error::Error + Send + Sync>> {
        let state = state().await?;
        let guard = state.read().await;
        Ok(guard.providers.clone())
    }

    /// Get a specific provider
    pub async fn get_provider(provider_id: &str) -> Result<Option<Info>, Box<dyn std::error::Error + Send + Sync>> {
        let state = state().await?;
        let guard = state.read().await;
        Ok(guard.providers.get(provider_id).cloned())
    }

    /// Get a specific model
    pub async fn get_model(
        provider_id: &str,
        model_id: &str,
    ) -> Result<Model, Box<dyn std::error::Error + Send + Sync>> {
        let state = state().await?;
        let guard = state.read().await;

        let provider = guard.providers.get(provider_id)
            .ok_or_else(|| {
                let available: Vec<&String> = guard.providers.keys().collect();
                let suggestions = fuzzy_match(provider_id, &available, 3);
                ModelNotFoundError::new(provider_id.to_string(), model_id.to_string(), suggestions)
            })?;

        let model = provider.models.get(model_id)
            .ok_or_else(|| {
                let available: Vec<&String> = provider.models.keys().collect();
                let suggestions = fuzzy_match(model_id, &available, 3);
                ModelNotFoundError::new(provider_id.to_string(), model_id.to_string(), suggestions)
            })?;

        Ok(model.clone())
    }

    /// Simple fuzzy matching for suggestions
    fn fuzzy_match(query: &str, candidates: &[&String], limit: usize) -> Vec<String> {
        let mut scored: Vec<(&String, i32)> = candidates
            .iter()
            .map(|c| {
                let score = if c.contains(query) { 100 } else { 0 }
                    + if c.starts_with(query) { 50 } else { 0 }
                    - (c.len() as i32 - query.len() as i32).abs();
                (*c, score)
            })
            .collect();
        
        scored.sort_by(|a, b| b.1.cmp(&a.1));
        scored.into_iter().take(limit).map(|(s, _)| s.clone()).collect()
    }

    /// Find closest matching model
    pub async fn closest(
        provider_id: &str,
        query: &[&str],
    ) -> Result<Option<(String, String)>, Box<dyn std::error::Error + Send + Sync>> {
        let state = state().await?;
        let guard = state.read().await;

        let provider = match guard.providers.get(provider_id) {
            Some(p) => p,
            None => return Ok(None),
        };

        for item in query {
            for model_id in provider.models.keys() {
                if model_id.contains(item) {
                    return Ok(Some((provider_id.to_string(), model_id.clone())));
                }
            }
        }

        Ok(None)
    }

    /// Get a small/fast model for the provider
    pub async fn get_small_model(
        provider_id: &str,
    ) -> Result<Option<Model>, Box<dyn std::error::Error + Send + Sync>> {
        let config = Config::get().await?;

        // Use configured small model if available
        if let Some(ref small_model) = config.small_model {
            let (prov_id, model_id) = parse_model(small_model);
            return Ok(Some(get_model(&prov_id, &model_id).await?));
        }

        let state = state().await?;
        let guard = state.read().await;

        if let Some(provider) = guard.providers.get(provider_id) {
            let mut priority = vec![
                "claude-haiku-4-5",
                "claude-haiku-4.5",
                "3-5-haiku",
                "3.5-haiku",
                "gemini-2.5-flash",
                "gpt-5-nano",
            ];

            // claude-haiku-4.5 is premium in github copilot
            if provider_id == "github-copilot" {
                priority.retain(|&m| m != "claude-haiku-4.5");
            }

            if provider_id.starts_with("opencode") {
                priority = vec!["gpt-5-nano"];
            }

            for item in priority {
                for (model_id, model) in &provider.models {
                    if model_id.contains(item) {
                        return Ok(Some(model.clone()));
                    }
                }
            }
        }

        // Fallback to opencode gpt-5-nano
        if let Some(opencode_provider) = guard.providers.get("opencode") {
            if let Some(model) = opencode_provider.models.get("gpt-5-nano") {
                return Ok(Some(model.clone()));
            }
        }

        Ok(None)
    }

    /// Model priority for sorting
    const PRIORITY: &[&str] = &["gpt-5", "claude-sonnet-4", "big-pickle", "gemini-3-pro"];

    /// Sort models by priority
    pub fn sort(models: Vec<Model>) -> Vec<Model> {
        let mut sorted = models;
        sorted.sort_by(|a, b| {
            let a_priority = PRIORITY.iter()
                .position(|&p| a.id.contains(p))
                .map(|i| -(i as i32))
                .unwrap_or(i32::MIN);
            let b_priority = PRIORITY.iter()
                .position(|&p| b.id.contains(p))
                .map(|i| -(i as i32))
                .unwrap_or(i32::MIN);

            match b_priority.cmp(&a_priority) {
                std::cmp::Ordering::Equal => {
                    let a_latest = if a.id.contains("latest") { 0 } else { 1 };
                    let b_latest = if b.id.contains("latest") { 0 } else { 1 };
                    match a_latest.cmp(&b_latest) {
                        std::cmp::Ordering::Equal => b.id.cmp(&a.id),
                        ord => ord,
                    }
                }
                ord => ord,
            }
        });
        sorted
    }

    /// Get default model
    pub async fn default_model() -> Result<(String, String), Box<dyn std::error::Error + Send + Sync>> {
        let config = Config::get().await?;

        if let Some(ref model) = config.model {
            return Ok(parse_model(model));
        }

        let providers = list().await?;
        let provider = providers.values()
            .find(|p| {
                config.provider.is_none() || 
                config.provider.as_ref().map(|cp| cp.contains_key(&p.id)).unwrap_or(true)
            })
            .ok_or_else(|| "no providers found".to_string())?;

        let models: Vec<Model> = provider.models.values().cloned().collect();
        let sorted = sort(models);
        let model = sorted.first()
            .ok_or_else(|| "no models found".to_string())?;

        Ok((provider.id.clone(), model.id.clone()))
    }

    /// Parse model string into provider ID and model ID
    pub fn parse_model(model: &str) -> (String, String) {
        let parts: Vec<&str> = model.splitn(2, '/').collect();
        if parts.len() == 2 {
            (parts[0].to_string(), parts[1].to_string())
        } else {
            (model.to_string(), String::new())
        }
    }

    // Error types

    /// Model not found error
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModelNotFoundError {
        pub provider_id: String,
        pub model_id: String,
        pub suggestions: Vec<String>,
    }

    impl ModelNotFoundError {
        pub fn new(provider_id: String, model_id: String, suggestions: Vec<String>) -> Self {
            Self { provider_id, model_id, suggestions }
        }
    }

    impl std::fmt::Display for ModelNotFoundError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(
                f,
                "ProviderModelNotFoundError: provider={}, model={}",
                self.provider_id, self.model_id
            )?;
            if !self.suggestions.is_empty() {
                write!(f, ", suggestions: {:?}", self.suggestions)?;
            }
            Ok(())
        }
    }

    impl std::error::Error for ModelNotFoundError {}

    impl NamedError for ModelNotFoundError {
        fn name() -> &'static str {
            "ProviderModelNotFoundError"
        }
    }

    /// Provider initialization error
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct InitError {
        pub provider_id: String,
    }

    impl InitError {
        pub fn new(provider_id: String) -> Self {
            Self { provider_id }
        }
    }

    impl std::fmt::Display for InitError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "ProviderInitError: provider={}", self.provider_id)
        }
    }

    impl std::error::Error for InitError {}

    impl NamedError for InitError {
        fn name() -> &'static str {
            "ProviderInitError"
        }
    }
}

pub use provider::*;

// Re-export ModelsDev types for use in conversions
mod ModelsDev {
    pub use super::super::models_dev::*;
}
