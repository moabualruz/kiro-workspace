# Ricecoder AI Providers - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The Providers module provides a unified abstraction layer for 75+ AI providers, enabling consistent interaction regardless of the underlying provider. Supports both remote APIs and local models.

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
- Central coordinator for all provider operations
- Manages provider lifecycle
- Handles fallback and retry logic

### ProviderRegistry
- Registers available providers
- Discovers providers at runtime
- Supports dynamic provider loading

### ModelRouter
- Routes tasks to optimal models
- Considers cost, speed, quality
- Learns from outcomes (Phase 2)

### CapabilityDetector
- Detects model capabilities (code, text, vision)
- Tracks context window sizes
- Monitors rate limits

### ContextCompactor
- Compacts context for token efficiency
- Uses embeddings and summaries
- Redacts sensitive content for remote models

### TokenCounter
- Provider-specific token counting
- Estimates cost before requests
- Tracks usage

### ApiKeyManager
- Secure key storage
- Environment variable support
- Key rotation support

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
    pub per_command: HashMap<String, String>,
}
```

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
        // 3. Redact sensitive content
        // 4. Prioritize relevant content
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Provider Interface Consistency
*For any* provider implementation, calling the same method with the same input SHALL produce consistent behavior (success or specific error type).
**Validates: Requirements 1.1, 1.2**

### Property 2: Token Counting Accuracy
*For any* content string and model, token count SHALL be within 5% of actual tokens used by the provider.
**Validates: Requirements 1.4**

### Property 3: Configuration Precedence
*For any* configuration key, project config SHALL override global config, and environment variables SHALL override both.
**Validates: Requirements 3.4, 3.5**

### Property 4: Context Compaction Preservation
*For any* context, compaction SHALL preserve semantic meaning while reducing token count.
**Validates: Requirements 7.1, 7.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("Provider not found: {0}")]
    NotFound(String),
    
    #[error("Authentication failed: {0}")]
    AuthError(String),
    
    #[error("Rate limited, retry after {0} seconds")]
    RateLimited(u64),
    
    #[error("Context too large: {0} tokens, max {1}")]
    ContextTooLarge(usize, usize),
    
    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),
    
    #[error("Provider error: {0}")]
    ProviderError(String),
}
```

## Testing Strategy

### Unit Tests
- Provider trait implementation tests
- Token counting accuracy tests
- Configuration loading tests

### Property-Based Tests
- Provider interface consistency
- Token counting accuracy
- Configuration precedence

### Integration Tests
- Real provider API tests (with mocks)
- Multi-provider fallback tests

---

## Dependencies

- `reqwest` - HTTP client
- `tokio` - Async runtime
- `serde` - Serialization
- `tiktoken-rs` - Token counting (OpenAI)
- `async-trait` - Async traits
