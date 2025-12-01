# Ricecoder AI Providers - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The Providers module provides a unified abstraction layer for multiple AI providers, enabling consistent interaction regardless of the underlying provider. Alpha phase supports core providers (OpenAI, Anthropic, ollama, Google, GitHub Copilot) with extensible architecture for future providers. Beta phase will add Models.dev integration for 75+ providers, intelligent model routing, and capability detection. Includes context compaction for cost-effective remote model usage and secure API key management.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    Provider Manager                          │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Provider   │  │   Model     │  │    Capability       │ │
│  │  Registry   │  │   Router    │  │    Detector         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Context   │  │    Token    │  │    API Key          │ │
│  │  Compactor  │  │   Counter   │  │    Manager          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│                    Provider Implementations                  │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌──────────┐ │
│  │ OpenAI │ │Anthropic│ │ Ollama │ │ Google │ │ Models.dev│ │
│  └────────┘ └────────┘ └────────┘ └────────┘ └──────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### ProviderManager

Central coordinator for all provider operations. Manages provider lifecycle, handles fallback and retry logic, and orchestrates configuration loading and validation.

### ProviderRegistry

Registers available providers and discovers providers at runtime. Supports dynamic provider loading and extensible provider registration for future providers.

### ConfigurationManager

Loads and validates provider configuration from multiple sources with proper precedence:
1. Environment variables (highest priority)
2. Project config (`./.agent/config.yaml`)
3. Global config (`~/Documents/.ricecoder/config.yaml`)
4. Built-in defaults (lowest priority)

Supports per-command defaults (gen, refactor, review) and per-action defaults (analysis vs generation). Integrates with ricecoder-storage module for configuration management.

### ApiKeyManager

Manages secure API key storage and retrieval. Supports environment variable overrides, prevents key leakage in logs, and supports key rotation. Never stores keys in plain text.

### TokenCounter

Provides provider-specific token counting. Estimates cost before requests and tracks usage for billing and optimization.

### ContextCompactor

Compacts context for token efficiency using embeddings and summaries. Redacts sensitive content for remote models and prioritizes relevant content based on model type.

### ModelRouter (Beta)

Routes tasks to optimal models considering cost, speed, and quality. Learns from outcomes and provides fallback model selection. Tracks routing decisions and outcomes.

### CapabilityDetector (Beta)

Detects model capabilities (code, text, vision), tracks context window sizes, and monitors rate limits. Provides model performance reports and learns optimal model-task pairings.

## Provider Trait

```rust
#[async_trait]
pub trait Provider: Send + Sync {
    /// Provider identifier
    fn id(&self) -> &str;
    
    /// Human-readable name
    fn name(&self) -> &str;
    
    /// Available models
    fn models(&self) -> Vec<ModelInfo>;
    
    /// Send a chat completion request
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, ProviderError>;
    
    /// Stream a chat completion
    async fn chat_stream(&self, request: ChatRequest) -> Result<ChatStream, ProviderError>;
    
    /// Count tokens for content
    fn count_tokens(&self, content: &str, model: &str) -> Result<usize, ProviderError>;
    
    /// Check if provider is available
    async fn health_check(&self) -> Result<bool, ProviderError>;
}
```

## Data Models

```rust
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub context_window: usize,
    pub capabilities: Vec<Capability>,
    pub pricing: Option<Pricing>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Chat,
    Code,
    Vision,
    FunctionCalling,
    Streaming,
}

pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<usize>,
    pub stream: bool,
}

pub struct ChatResponse {
    pub content: String,
    pub model: String,
    pub usage: TokenUsage,
    pub finish_reason: FinishReason,
}

pub struct TokenUsage {
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub total_tokens: usize,
}

pub struct ProviderConfig {
    pub defaults: DefaultsConfig,
    pub providers: HashMap<String, ProviderSettings>,
}

pub struct DefaultsConfig {
    pub provider: String,
    pub model: String,
    pub per_command: HashMap<String, String>,  // gen, refactor, review
    pub per_action: HashMap<String, String>,   // analysis, generation
}

pub struct ProviderSettings {
    pub api_key: Option<String>,               // Can be overridden by env var
    pub base_url: Option<String>,              // For self-hosted or proxy
    pub timeout: Option<Duration>,
    pub retry_count: Option<usize>,
}

pub struct ApiKeyConfig {
    pub env_var: String,                       // Environment variable name
    pub secure_storage: bool,                  // Use system keyring if available
}
```

## Configuration Loading and Validation

Configuration is loaded in the following order (later overrides earlier):

1. **Environment variables** (highest priority): `RICECODER_PROVIDER_*`, `OPENAI_API_KEY`, etc.
2. **Project config**: `./.agent/config.yaml` (provider section)
3. **Global config**: `~/Documents/.ricecoder/config.yaml` (provider section)
4. **Built-in defaults** (lowest priority)

**Configuration Locations**:

- **Global**: `~/Documents/.ricecoder/providers/` - User-level provider configurations and API keys
- **Project**: `./.agent/config.yaml` - Project-specific provider settings
- **Environment**: `RICECODER_HOME` can override global storage location

Configuration validation ensures:
- All required API keys are present (from config or environment)
- Provider settings are valid
- Models are available for selected provider
- Context windows are reasonable
- Configuration is validated at startup to fail fast

## Context Compaction

```rust
pub struct ContextCompactor {
    embeddings_cache: EmbeddingsCache,
    summary_cache: SummaryCache,
}

impl ContextCompactor {
    /// Compact context for remote model
    pub async fn compact(&self, context: &Context, target_tokens: usize) -> CompactedContext {
        // 1. Use cached embeddings/summaries first
        // 2. Include raw files only when justified
        // 3. Redact sensitive content (PII, credentials)
        // 4. Prioritize relevant content based on embeddings
        // 5. Ensure semantic meaning is preserved
    }
}
```

## Provider Implementation Strategy

### Alpha Phase (Core Providers)

Implement direct integrations for:
- **OpenAI**: GPT-4, GPT-4o, GPT-3.5-turbo
- **Anthropic**: Claude 3, 3.5, 4 family
- **Ollama**: Local model support
- **Google**: Gemini models
- **GitHub Copilot**: Copilot API integration

### Beta Phase (Extended Providers)

- **Models.dev Integration**: Unified API for 75+ providers
- **Mistral, Groq, Together, Fireworks**: Via Models.dev or direct integration
- **Model Routing**: Intelligent model selection based on task requirements
- **Capability Detection**: Automatic capability and performance tracking

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Provider Interface Consistency

*For any* provider implementation, calling the same method with the same input SHALL produce consistent behavior (success or specific error type).

**Validates: Requirements 1.1, 1.2**

### Property 2: Token Counting Accuracy

*For any* content string and model, token count SHALL be within 5% of actual tokens used by the provider.

**Validates: Requirements 1.4**

### Property 3: Configuration Precedence

*For any* configuration key, environment variables SHALL override project config, which SHALL override global config.

**Validates: Requirements 3.4, 3.5**

### Property 4: Context Compaction Preservation

*For any* context, compaction SHALL preserve semantic meaning while reducing token count below target.

**Validates: Requirements 7.1, 7.2**

### Property 5: API Key Security

*For any* API key, it SHALL never appear in logs, error messages, or debug output.

**Validates: Requirements 4.3**

### Property 6: Provider Availability

*For any* configured provider, the system SHALL verify availability via health check before use.

**Validates: Requirements 1.1**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("Provider not found: {0}")]
    NotFound(String),
    
    #[error("Authentication failed")]
    AuthError,  // Never include key details in error message
    
    #[error("Rate limited, retry after {0} seconds")]
    RateLimited(u64),
    
    #[error("Context too large: {0} tokens, max {1}")]
    ContextTooLarge(usize, usize),
    
    #[error("Network error")]
    NetworkError,  // Log details separately, never expose to user
    
    #[error("Provider error: {0}")]
    ProviderError(String),
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Invalid model: {0}")]
    InvalidModel(String),
}
```

**Error Handling Strategy**:
- All errors are logged with full context (including sensitive details) server-side
- User-facing error messages are generic and never expose sensitive data
- Authentication errors never include key details
- Network errors are logged separately with full context
- Configuration errors are validated at startup to fail fast

## Testing Strategy

### Unit Tests

- Provider trait implementation tests
- Token counting accuracy tests
- Configuration loading and validation tests
- API key security tests (ensure no leakage)
- Error handling tests

### Property-Based Tests

- **Property 1**: Provider interface consistency across all providers
- **Property 2**: Token counting accuracy within 5% tolerance
- **Property 3**: Configuration precedence (env > project > global)
- **Property 4**: Context compaction preserves semantic meaning
- **Property 5**: API keys never appear in logs or errors
- **Property 6**: Provider availability verified before use

### Integration Tests

- Real provider API tests (with mocks for external services)
- Multi-provider fallback tests
- Configuration loading from files and environment
- Context compaction with real embeddings
- End-to-end chat completion flow

---

## Dependencies

- `reqwest` - HTTP client
- `tokio` - Async runtime
- `serde` - Serialization
- `tiktoken-rs` - Token counting (OpenAI)
- `async-trait` - Async traits
- `thiserror` - Error handling
- `tracing` - Structured logging (for security audit trails)
- `dotenv` - Environment variable loading
