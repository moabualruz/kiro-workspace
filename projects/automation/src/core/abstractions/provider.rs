//! Provider abstraction for AI model providers
//!
//! Defines the trait-based abstraction for AI model providers (OpenAI, Anthropic, Ollama, etc.).
//! This allows high-level modules to depend on the abstraction rather than concrete implementations.

use async_trait::async_trait;
use futures::Stream;
use serde::{Deserialize, Serialize};
use std::pin::Pin;

/// Error type for provider operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderError {
    /// Error message
    pub message: String,
    /// Error code for categorization
    pub code: String,
}

impl ProviderError {
    /// Create a new provider error
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    /// Create a "not running" error
    pub fn not_running(provider: impl Into<String>) -> Self {
        Self::new(
            "NOT_RUNNING",
            format!("Provider not running: {}", provider.into()),
        )
    }

    /// Create a "model not found" error
    pub fn model_not_found(model: impl Into<String>) -> Self {
        Self::new(
            "MODEL_NOT_FOUND",
            format!("Model not found: {}", model.into()),
        )
    }

    /// Create a "load failed" error
    pub fn load_failed(reason: impl Into<String>) -> Self {
        Self::new(
            "LOAD_FAILED",
            format!("Model loading failed: {}", reason.into()),
        )
    }

    /// Create a "context too large" error
    pub fn context_too_large() -> Self {
        Self::new("CONTEXT_TOO_LARGE", "Context size exceeds model limit")
    }

    /// Create a network error
    pub fn network_error(reason: impl Into<String>) -> Self {
        Self::new("NETWORK_ERROR", format!("Network error: {}", reason.into()))
    }

    /// Create a configuration error
    pub fn config_error(reason: impl Into<String>) -> Self {
        Self::new(
            "CONFIG_ERROR",
            format!("Configuration error: {}", reason.into()),
        )
    }

    /// Create an API error
    pub fn api_error(reason: impl Into<String>) -> Self {
        Self::new("API_ERROR", format!("API error: {}", reason.into()))
    }
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for ProviderError {}

/// Result type for provider operations
pub type ProviderResult<T> = Result<T, ProviderError>;

/// Information about an available model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    /// Model identifier (e.g., "gpt-4", "claude-3", "llama2")
    pub id: String,
    /// Human-readable model name
    pub name: String,
    /// Model description
    pub description: Option<String>,
    /// Context window size in tokens
    pub context_size: usize,
    /// Whether the model supports streaming
    pub supports_streaming: bool,
    /// Model capabilities (e.g., "code-generation", "analysis")
    pub capabilities: Vec<String>,
}

/// Chat message role
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MessageRole {
    /// System message (instructions for the model)
    System,
    /// User message
    User,
    /// Assistant message
    Assistant,
}

/// A single message in a chat conversation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Message role
    pub role: MessageRole,
    /// Message content
    pub content: String,
}

/// Request for chat completion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    /// Model to use for completion
    pub model: String,
    /// Messages in the conversation
    pub messages: Vec<ChatMessage>,
    /// Temperature for sampling (0.0 to 2.0)
    pub temperature: Option<f32>,
    /// Maximum tokens to generate
    pub max_tokens: Option<usize>,
    /// Whether to stream the response
    pub stream: bool,
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    /// Number of tokens in the prompt
    pub prompt_tokens: usize,
    /// Number of tokens in the completion
    pub completion_tokens: usize,
    /// Total tokens used
    pub total_tokens: usize,
}

/// Response from chat completion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    /// Model used for completion
    pub model: String,
    /// Generated message
    pub message: ChatMessage,
    /// Token usage information
    pub usage: TokenUsage,
    /// Whether the response was complete
    pub complete: bool,
}

/// Type alias for streaming chat response
pub type ChatStream = Pin<Box<dyn Stream<Item = ProviderResult<String>> + Send>>;

/// Trait abstraction for AI model providers
///
/// This trait defines the contract for AI model providers, allowing high-level modules
/// to depend on this abstraction rather than concrete implementations.
///
/// # Example
///
/// ```ignore
/// use crate::core::abstractions::Provider;
/// use std::sync::Arc;
///
/// async fn list_available_models(
///     provider: Arc<dyn Provider>,
/// ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
///     let models = provider.models().await?;
///     Ok(models.iter().map(|m| m.id.clone()).collect())
/// }
/// ```
#[async_trait]
pub trait Provider: Send + Sync {
    /// Get provider identifier
    ///
    /// Returns a unique identifier for this provider (e.g., "openai", "anthropic", "ollama").
    fn id(&self) -> &str;

    /// Get provider name
    ///
    /// Returns a human-readable name for this provider.
    fn name(&self) -> &str;

    /// Get available models
    ///
    /// Returns a list of models available from this provider.
    ///
    /// # Returns
    ///
    /// Returns a vector of available models.
    ///
    /// # Errors
    ///
    /// Returns `ProviderError` if:
    /// - Provider is not available
    /// - Network error occurs
    /// - API error occurs
    async fn models(&self) -> ProviderResult<Vec<ModelInfo>>;

    /// Send a chat completion request
    ///
    /// Sends a chat request to the provider and returns the complete response.
    ///
    /// # Arguments
    ///
    /// * `request` - Chat request with messages and parameters
    ///
    /// # Returns
    ///
    /// Returns the chat response with generated message and token usage.
    ///
    /// # Errors
    ///
    /// Returns `ProviderError` if:
    /// - Model is not found
    /// - Provider is not available
    /// - Context is too large
    /// - Network error occurs
    /// - API error occurs
    async fn chat(&self, request: ChatRequest) -> ProviderResult<ChatResponse>;

    /// Send a streaming chat completion request
    ///
    /// Sends a chat request to the provider and returns a stream of response chunks.
    ///
    /// # Arguments
    ///
    /// * `request` - Chat request with messages and parameters
    ///
    /// # Returns
    ///
    /// Returns a stream of response chunks.
    ///
    /// # Errors
    ///
    /// Returns `ProviderError` if:
    /// - Model is not found
    /// - Provider is not available
    /// - Context is too large
    /// - Network error occurs
    /// - API error occurs
    async fn chat_stream(&self, request: ChatRequest) -> ProviderResult<ChatStream>;

    /// Count tokens in text
    ///
    /// Estimates the number of tokens that would be used for the given text
    /// with the specified model.
    ///
    /// # Arguments
    ///
    /// * `model` - Model to use for token counting
    /// * `text` - Text to count tokens for
    ///
    /// # Returns
    ///
    /// Returns the estimated token count.
    ///
    /// # Errors
    ///
    /// Returns `ProviderError` if:
    /// - Model is not found
    /// - Provider is not available
    async fn count_tokens(&self, model: &str, text: &str) -> ProviderResult<usize>;

    /// Check provider health
    ///
    /// Verifies that the provider is available and responding.
    ///
    /// # Returns
    ///
    /// Returns `true` if the provider is healthy, `false` otherwise.
    ///
    /// # Errors
    ///
    /// Returns `ProviderError` if a critical error occurs.
    async fn health_check(&self) -> ProviderResult<bool>;
}
