//! Ollama provider implementation for local AI models
//!
//! This module provides integration with Ollama for running local AI models.
//! Ollama allows running large language models locally without internet connectivity.

use crate::core::abstractions::{
    ChatMessage, ChatRequest, ChatResponse, ChatStream, MessageRole, ModelInfo, Provider,
    ProviderError, ProviderResult, TokenUsage,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;

/// Ollama-specific error type
#[derive(Debug, Error)]
pub enum OllamaError {
    #[error("Ollama not running at {0}")]
    NotRunning(String),

    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Model loading failed: {0}")]
    LoadFailed(String),

    #[error("Context too large for model")]
    ContextTooLarge,

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Timeout")]
    Timeout,
}

impl OllamaError {
    /// Convert OllamaError to ProviderError
    pub fn to_provider_error(self) -> ProviderError {
        match self {
            OllamaError::NotRunning(url) => ProviderError::not_running(url),
            OllamaError::ModelNotFound(model) => ProviderError::model_not_found(model),
            OllamaError::LoadFailed(reason) => ProviderError::load_failed(reason),
            OllamaError::ContextTooLarge => ProviderError::context_too_large(),
            OllamaError::NetworkError(e) => ProviderError::network_error(e.to_string()),
            OllamaError::ConfigError(reason) => ProviderError::config_error(reason),
            OllamaError::ApiError(reason) => ProviderError::api_error(reason),
            OllamaError::SerializationError(e) => ProviderError::api_error(e.to_string()),
            OllamaError::Timeout => ProviderError::new("TIMEOUT", "Request timeout"),
        }
    }
}

/// Information about a local model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalModelInfo {
    /// Model name/identifier
    pub name: String,
    /// Model size in bytes
    pub size: u64,
    /// Last modified timestamp
    pub modified_at: String,
    /// Model digest (unique identifier)
    pub digest: String,
    /// Model details
    pub details: ModelDetails,
}

/// Details about a model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelDetails {
    /// Model format (e.g., "gguf")
    pub format: String,
    /// Model family (e.g., "llama")
    pub family: String,
    /// Parameter size (e.g., "7B", "13B")
    pub parameter_size: String,
    /// Quantization level (e.g., "Q4_0")
    pub quantization_level: String,
}

/// Response from Ollama API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaResponse {
    /// Model used
    pub model: String,
    /// Response text
    pub response: String,
    /// Whether the response is complete
    pub done: bool,
    /// Context tokens (for continuation)
    pub context: Option<Vec<i64>>,
    /// Total duration in nanoseconds
    pub total_duration: Option<u64>,
    /// Eval count
    pub eval_count: Option<u64>,
    /// Prompt eval count
    pub prompt_eval_count: Option<u64>,
}

/// Model cache with TTL
#[derive(Debug, Clone)]
pub struct ModelCache {
    /// Cached models
    pub models: Vec<LocalModelInfo>,
    /// When the cache was created
    pub cached_at: DateTime<Utc>,
    /// TTL in seconds
    pub ttl_seconds: u64,
}

impl ModelCache {
    /// Check if cache is still valid
    pub fn is_valid(&self) -> bool {
        let elapsed = Utc::now()
            .signed_duration_since(self.cached_at)
            .num_seconds() as u64;
        elapsed < self.ttl_seconds
    }
}

/// Progress information for model pull operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullProgress {
    /// Model name
    pub model: String,
    /// Status message
    pub status: String,
    /// Digest
    pub digest: String,
    /// Total bytes
    pub total: u64,
    /// Completed bytes
    pub completed: u64,
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaTokenUsage {
    /// Prompt tokens
    pub prompt_tokens: usize,
    /// Completion tokens
    pub completion_tokens: usize,
    /// Total tokens
    pub total_tokens: usize,
}

/// Configuration for Ollama provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaConfig {
    /// Ollama API base URL (default: http://localhost:11434)
    pub base_url: String,
    /// Request timeout in seconds (default: 30)
    pub timeout_secs: u64,
    /// Model cache TTL in seconds (default: 300)
    pub cache_ttl_secs: u64,
    /// Default model to use
    pub default_model: Option<String>,
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:11434".to_string(),
            timeout_secs: 30,
            cache_ttl_secs: 300,
            default_model: None,
        }
    }
}

/// Ollama provider implementation
pub struct OllamaProvider {
    config: OllamaConfig,
    client: reqwest::Client,
    model_cache: Arc<RwLock<Option<ModelCache>>>,
}

impl OllamaProvider {
    /// Create a new Ollama provider
    pub fn new(config: OllamaConfig) -> Result<Self, OllamaError> {
        let timeout = Duration::from_secs(config.timeout_secs);
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| OllamaError::ConfigError(e.to_string()))?;

        Ok(Self {
            config,
            client,
            model_cache: Arc::new(RwLock::new(None)),
        })
    }

    /// Create from default configuration
    pub fn default() -> Result<Self, OllamaError> {
        Self::new(OllamaConfig::default())
    }

    /// Load configuration from environment or config file
    pub fn from_config() -> Result<Self, OllamaError> {
        // Try to load from environment variables first
        let base_url = std::env::var("OLLAMA_BASE_URL")
            .unwrap_or_else(|_| "http://localhost:11434".to_string());

        let timeout_secs = std::env::var("OLLAMA_TIMEOUT_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(30);

        let cache_ttl_secs = std::env::var("OLLAMA_CACHE_TTL_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(300);

        let default_model = std::env::var("OLLAMA_DEFAULT_MODEL").ok();

        let config = OllamaConfig {
            base_url,
            timeout_secs,
            cache_ttl_secs,
            default_model,
        };

        Self::new(config)
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// List models from Ollama
    async fn list_models_from_api(&self) -> Result<Vec<LocalModelInfo>, OllamaError> {
        let url = format!("{}/api/tags", self.config.base_url);

        let response = self.client.get(&url).send().await.map_err(|e| {
            if e.is_timeout() {
                OllamaError::Timeout
            } else if e.is_connect() {
                OllamaError::NotRunning(self.config.base_url.clone())
            } else {
                OllamaError::NetworkError(e)
            }
        })?;

        if !response.status().is_success() {
            return Err(OllamaError::ApiError(format!(
                "API error: {}",
                response.status()
            )));
        }

        #[derive(Deserialize)]
        struct TagsResponse {
            models: Option<Vec<LocalModelInfo>>,
        }

        let data: TagsResponse = response.json().await?;
        Ok(data.models.unwrap_or_default())
    }

    /// Check Ollama health
    async fn check_health(&self) -> Result<bool, OllamaError> {
        let url = format!("{}/", self.config.base_url);

        match self.client.get(&url).send().await {
            Ok(response) => Ok(response.status().is_success()),
            Err(e) => {
                if e.is_timeout() {
                    Err(OllamaError::Timeout)
                } else if e.is_connect() {
                    Err(OllamaError::NotRunning(self.config.base_url.clone()))
                } else {
                    Err(OllamaError::NetworkError(e))
                }
            },
        }
    }

    /// Pull a model from the Ollama registry
    pub async fn pull_model(&self, model_name: &str) -> Result<(), OllamaError> {
        let url = format!("{}/api/pull", self.config.base_url);

        #[derive(Serialize)]
        struct PullRequest {
            name: String,
            stream: bool,
        }

        let body = PullRequest {
            name: model_name.to_string(),
            stream: false,
        };

        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    OllamaError::Timeout
                } else if e.is_connect() {
                    OllamaError::NotRunning(self.config.base_url.clone())
                } else {
                    OllamaError::NetworkError(e)
                }
            })?;

        if !response.status().is_success() {
            return Err(OllamaError::ApiError(format!(
                "Failed to pull model: {}",
                response.status()
            )));
        }

        // Invalidate cache after pulling a new model
        {
            let mut cache = self.model_cache.write();
            *cache = None;
        }

        Ok(())
    }

    /// Remove a model from local storage
    pub async fn remove_model(&self, model_name: &str) -> Result<(), OllamaError> {
        let url = format!("{}/api/delete", self.config.base_url);

        #[derive(Serialize)]
        struct DeleteRequest {
            name: String,
        }

        let body = DeleteRequest {
            name: model_name.to_string(),
        };

        let response = self
            .client
            .delete(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    OllamaError::Timeout
                } else if e.is_connect() {
                    OllamaError::NotRunning(self.config.base_url.clone())
                } else {
                    OllamaError::NetworkError(e)
                }
            })?;

        if !response.status().is_success() {
            return Err(OllamaError::ApiError(format!(
                "Failed to remove model: {}",
                response.status()
            )));
        }

        // Invalidate cache after removing a model
        {
            let mut cache = self.model_cache.write();
            *cache = None;
        }

        Ok(())
    }

    /// Update a model to the latest version
    pub async fn update_model(&self, model_name: &str) -> Result<(), OllamaError> {
        // In Ollama, updating is the same as pulling the latest version
        self.pull_model(model_name).await
    }
}

#[async_trait]
impl Provider for OllamaProvider {
    fn id(&self) -> &str {
        "ollama"
    }

    fn name(&self) -> &str {
        "Ollama (Local Models)"
    }

    async fn models(&self) -> ProviderResult<Vec<ModelInfo>> {
        // Check cache first
        {
            let cache = self.model_cache.read();
            if let Some(cached) = cache.as_ref() {
                if cached.is_valid() {
                    return Ok(cached
                        .models
                        .iter()
                        .map(|m| ModelInfo {
                            id: m.name.clone(),
                            name: m.name.clone(),
                            description: Some(format!(
                                "{} - {} parameters",
                                m.details.family, m.details.parameter_size
                            )),
                            context_size: 4096, // Default, could be model-specific
                            supports_streaming: true,
                            capabilities: vec!["text-generation".to_string()],
                        })
                        .collect());
                }
            }
        }

        // Fetch from API
        let models = self
            .list_models_from_api()
            .await
            .map_err(|e| e.to_provider_error())?;

        // Update cache
        {
            let mut cache = self.model_cache.write();
            *cache = Some(ModelCache {
                models: models.clone(),
                cached_at: Utc::now(),
                ttl_seconds: self.config.cache_ttl_secs,
            });
        }

        Ok(models
            .iter()
            .map(|m| ModelInfo {
                id: m.name.clone(),
                name: m.name.clone(),
                description: Some(format!(
                    "{} - {} parameters",
                    m.details.family, m.details.parameter_size
                )),
                context_size: 4096,
                supports_streaming: true,
                capabilities: vec!["text-generation".to_string()],
            })
            .collect())
    }

    async fn chat(&self, request: ChatRequest) -> ProviderResult<ChatResponse> {
        let url = format!("{}/api/chat", self.config.base_url);

        #[derive(Serialize)]
        struct ChatRequestBody {
            model: String,
            messages: Vec<ChatMessageBody>,
            stream: bool,
        }

        #[derive(Serialize)]
        struct ChatMessageBody {
            role: String,
            content: String,
        }

        let body = ChatRequestBody {
            model: request.model.clone(),
            messages: request
                .messages
                .iter()
                .map(|m| ChatMessageBody {
                    role: match m.role {
                        MessageRole::System => "system".to_string(),
                        MessageRole::User => "user".to_string(),
                        MessageRole::Assistant => "assistant".to_string(),
                    },
                    content: m.content.clone(),
                })
                .collect(),
            stream: false,
        };

        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ProviderError::new("TIMEOUT", "Request timeout")
                } else if e.is_connect() {
                    ProviderError::not_running(&self.config.base_url)
                } else {
                    ProviderError::network_error(e.to_string())
                }
            })?;

        if !response.status().is_success() {
            return Err(ProviderError::api_error(format!(
                "API error: {}",
                response.status()
            )));
        }

        let data: OllamaResponse = response
            .json()
            .await
            .map_err(|e| ProviderError::api_error(format!("Failed to parse response: {}", e)))?;

        Ok(ChatResponse {
            model: data.model,
            message: ChatMessage {
                role: MessageRole::Assistant,
                content: data.response,
            },
            usage: TokenUsage {
                prompt_tokens: data.prompt_eval_count.unwrap_or(0) as usize,
                completion_tokens: data.eval_count.unwrap_or(0) as usize,
                total_tokens: (data.prompt_eval_count.unwrap_or(0) + data.eval_count.unwrap_or(0))
                    as usize,
            },
            complete: data.done,
        })
    }

    async fn chat_stream(&self, _request: ChatRequest) -> ProviderResult<ChatStream> {
        // TODO: Implement streaming
        Err(ProviderError::new(
            "NOT_IMPLEMENTED",
            "Streaming not yet implemented",
        ))
    }

    async fn count_tokens(&self, _model: &str, text: &str) -> ProviderResult<usize> {
        // Simple estimation: ~4 characters per token on average
        Ok((text.len() / 4).max(1))
    }

    async fn health_check(&self) -> ProviderResult<bool> {
        self.check_health().await.map_err(|e| e.to_provider_error())
    }
}
