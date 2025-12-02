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
        
        let response = self
            .client
            .get(&url)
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
            }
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

        let data: OllamaResponse = response.json().await.map_err(|e| {
            ProviderError::api_error(format!("Failed to parse response: {}", e))
        })?;

        Ok(ChatResponse {
            model: data.model,
            message: ChatMessage {
                role: MessageRole::Assistant,
                content: data.response,
            },
            usage: TokenUsage {
                prompt_tokens: data.prompt_eval_count.unwrap_or(0) as usize,
                completion_tokens: data.eval_count.unwrap_or(0) as usize,
                total_tokens: (data.prompt_eval_count.unwrap_or(0)
                    + data.eval_count.unwrap_or(0)) as usize,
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
        self.check_health()
            .await
            .map_err(|e| e.to_provider_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ollama_config_default() {
        let config = OllamaConfig::default();
        assert_eq!(config.base_url, "http://localhost:11434");
        assert_eq!(config.timeout_secs, 30);
        assert_eq!(config.cache_ttl_secs, 300);
    }

    #[test]
    fn test_model_cache_validity() {
        let cache = ModelCache {
            models: vec![],
            cached_at: Utc::now(),
            ttl_seconds: 300,
        };
        assert!(cache.is_valid());
    }

    #[test]
    fn test_model_cache_expiration() {
        let cache = ModelCache {
            models: vec![],
            cached_at: Utc::now() - chrono::Duration::seconds(400),
            ttl_seconds: 300,
        };
        assert!(!cache.is_valid());
    }

    #[test]
    fn test_ollama_provider_creation() {
        let provider = OllamaProvider::default();
        assert!(provider.is_ok());
        let provider = provider.unwrap();
        assert_eq!(provider.id(), "ollama");
        assert_eq!(provider.name(), "Ollama (Local Models)");
    }

    #[tokio::test]
    async fn test_count_tokens() {
        let provider = OllamaProvider::default().unwrap();
        let count = provider.count_tokens("test", "hello world").await.unwrap();
        assert!(count > 0);
    }

    // Model management operation tests
    // Requirements: 4.1, 4.2, 4.3, 4.4

    #[test]
    fn test_pull_progress_struct() {
        let progress = PullProgress {
            model: "llama2".to_string(),
            status: "downloading".to_string(),
            digest: "abc123".to_string(),
            total: 1000,
            completed: 500,
        };
        assert_eq!(progress.model, "llama2");
        assert_eq!(progress.completed, 500);
        assert_eq!(progress.total, 1000);
    }

    #[test]
    fn test_pull_progress_serialization() {
        let progress = PullProgress {
            model: "llama2".to_string(),
            status: "downloading".to_string(),
            digest: "abc123".to_string(),
            total: 1000,
            completed: 500,
        };
        let json = serde_json::to_string(&progress).unwrap();
        let deserialized: PullProgress = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.model, progress.model);
        assert_eq!(deserialized.completed, progress.completed);
    }

    #[test]
    fn test_local_model_info_serialization() {
        let model = LocalModelInfo {
            name: "llama2".to_string(),
            size: 4_000_000_000,
            modified_at: "2025-01-01T00:00:00Z".to_string(),
            digest: "abc123".to_string(),
            details: ModelDetails {
                format: "gguf".to_string(),
                family: "llama".to_string(),
                parameter_size: "7B".to_string(),
                quantization_level: "Q4_0".to_string(),
            },
        };
        let json = serde_json::to_string(&model).unwrap();
        let deserialized: LocalModelInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.name, model.name);
        assert_eq!(deserialized.size, model.size);
    }

    #[test]
    fn test_model_details_structure() {
        let details = ModelDetails {
            format: "gguf".to_string(),
            family: "llama".to_string(),
            parameter_size: "7B".to_string(),
            quantization_level: "Q4_0".to_string(),
        };
        assert_eq!(details.format, "gguf");
        assert_eq!(details.family, "llama");
        assert_eq!(details.parameter_size, "7B");
        assert_eq!(details.quantization_level, "Q4_0");
    }

    #[test]
    fn test_ollama_error_conversion_to_provider_error() {
        let error = OllamaError::ModelNotFound("llama2".to_string());
        let provider_error = error.to_provider_error();
        assert_eq!(provider_error.code, "MODEL_NOT_FOUND");
    }

    #[test]
    fn test_ollama_error_not_running_conversion() {
        let error = OllamaError::NotRunning("http://localhost:11434".to_string());
        let provider_error = error.to_provider_error();
        assert_eq!(provider_error.code, "NOT_RUNNING");
    }

    #[test]
    fn test_ollama_error_load_failed_conversion() {
        let error = OllamaError::LoadFailed("model corrupted".to_string());
        let provider_error = error.to_provider_error();
        assert_eq!(provider_error.code, "LOAD_FAILED");
    }

    #[test]
    fn test_ollama_error_context_too_large_conversion() {
        let error = OllamaError::ContextTooLarge;
        let provider_error = error.to_provider_error();
        assert_eq!(provider_error.code, "CONTEXT_TOO_LARGE");
    }

    #[test]
    fn test_ollama_error_config_error_conversion() {
        let error = OllamaError::ConfigError("invalid url".to_string());
        let provider_error = error.to_provider_error();
        assert_eq!(provider_error.code, "CONFIG_ERROR");
    }

    #[test]
    fn test_ollama_error_api_error_conversion() {
        let error = OllamaError::ApiError("server error".to_string());
        let provider_error = error.to_provider_error();
        assert_eq!(provider_error.code, "API_ERROR");
    }

    #[test]
    fn test_ollama_error_timeout_conversion() {
        let error = OllamaError::Timeout;
        let provider_error = error.to_provider_error();
        assert_eq!(provider_error.code, "TIMEOUT");
    }

    #[test]
    fn test_model_cache_with_models() {
        let models = vec![LocalModelInfo {
            name: "llama2".to_string(),
            size: 4_000_000_000,
            modified_at: "2025-01-01T00:00:00Z".to_string(),
            digest: "abc123".to_string(),
            details: ModelDetails {
                format: "gguf".to_string(),
                family: "llama".to_string(),
                parameter_size: "7B".to_string(),
                quantization_level: "Q4_0".to_string(),
            },
        }];

        let cache = ModelCache {
            models,
            cached_at: Utc::now(),
            ttl_seconds: 300,
        };

        assert!(cache.is_valid());
        assert_eq!(cache.models.len(), 1);
        assert_eq!(cache.models[0].name, "llama2");
    }

    #[test]
    fn test_ollama_config_custom() {
        let config = OllamaConfig {
            base_url: "http://custom:8000".to_string(),
            timeout_secs: 60,
            cache_ttl_secs: 600,
            default_model: Some("custom-model".to_string()),
        };

        assert_eq!(config.base_url, "http://custom:8000");
        assert_eq!(config.timeout_secs, 60);
        assert_eq!(config.cache_ttl_secs, 600);
        assert_eq!(config.default_model, Some("custom-model".to_string()));
    }

    #[test]
    fn test_ollama_response_structure() {
        let response = OllamaResponse {
            model: "llama2".to_string(),
            response: "Hello, world!".to_string(),
            done: true,
            context: Some(vec![1, 2, 3]),
            total_duration: Some(1000000000),
            eval_count: Some(10),
            prompt_eval_count: Some(5),
        };

        assert_eq!(response.model, "llama2");
        assert_eq!(response.response, "Hello, world!");
        assert!(response.done);
        assert_eq!(response.eval_count, Some(10));
    }

    #[test]
    fn test_ollama_response_serialization() {
        let response = OllamaResponse {
            model: "llama2".to_string(),
            response: "Hello, world!".to_string(),
            done: true,
            context: Some(vec![1, 2, 3]),
            total_duration: Some(1000000000),
            eval_count: Some(10),
            prompt_eval_count: Some(5),
        };

        let json = serde_json::to_string(&response).unwrap();
        let deserialized: OllamaResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.model, response.model);
        assert_eq!(deserialized.response, response.response);
        assert_eq!(deserialized.done, response.done);
    }

    #[test]
    fn test_ollama_token_usage_structure() {
        let usage = OllamaTokenUsage {
            prompt_tokens: 10,
            completion_tokens: 20,
            total_tokens: 30,
        };

        assert_eq!(usage.prompt_tokens, 10);
        assert_eq!(usage.completion_tokens, 20);
        assert_eq!(usage.total_tokens, 30);
    }

    #[test]
    fn test_ollama_token_usage_serialization() {
        let usage = OllamaTokenUsage {
            prompt_tokens: 10,
            completion_tokens: 20,
            total_tokens: 30,
        };

        let json = serde_json::to_string(&usage).unwrap();
        let deserialized: OllamaTokenUsage = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.prompt_tokens, usage.prompt_tokens);
        assert_eq!(deserialized.completion_tokens, usage.completion_tokens);
        assert_eq!(deserialized.total_tokens, usage.total_tokens);
    }
}
