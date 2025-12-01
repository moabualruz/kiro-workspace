# Zen Provider Integration - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

**Parent Spec**: `.kiro/specs/ricecoder-providers/`

---

## Overview

Zen Provider Integration adds OpenCode's curated model provider to RiceCoder's provider system. Zen is implemented as a provider module within ricecoder-providers, following the same architecture as other providers (OpenAI, Anthropic, Ollama, Google). The Zen provider implements the Provider trait, enabling seamless integration with RiceCoder's provider registry, configuration system, and model routing.

**Inspired by**: OpenCode Zen (<https://opencode.ai/zen>)

**Implementation Location**: `ricecoder-providers/src/providers/zen.rs`

**Key Design Decisions**:

- **Provider Trait Implementation**: Zen implements the Provider trait from ricecoder-providers for consistency
- **Configuration Integration**: API keys stored via ricecoder-storage, configuration via ProviderManager
- **Model Caching**: Models cached with 5-minute TTL to reduce API calls
- **Health Checks**: Verify Zen API availability before use
- **Error Handling**: Explicit error types that integrate with Provider error handling

---

## Architecture

Zen is implemented as a provider module within ricecoder-providers:

```
ricecoder-providers/
├── src/
│   ├── lib.rs
│   ├── provider.rs (Provider trait)
│   ├── registry.rs (ProviderRegistry)
│   ├── config.rs (Configuration)
│   ├── providers/
│   │   ├── mod.rs
│   │   ├── openai.rs
│   │   ├── anthropic.rs
│   │   ├── ollama.rs
│   │   ├── google.rs
│   │   └── zen.rs          ← Zen provider implementation
│   ├── context_compactor.rs
│   └── token_counter.rs
```

**Integration Points**:

```
┌─────────────────────────────────────────────────────────┐
│              ProviderRegistry                            │
│  (Manages all providers including Zen)                  │
└────────────────────┬────────────────────────────────────┘
                     │
        ┌────────────┼────────────┐
        │            │            │
    ┌───▼──┐    ┌───▼──┐    ┌───▼──┐
    │OpenAI│    │Zen   │    │Others│
    └──────┘    └──────┘    └──────┘
        │            │            │
        └────────────┼────────────┘
                     │
        ┌────────────▼────────────┐
        │  ProviderManager        │
        │  (Orchestrates calls)   │
        └────────────────────────┘
```

---

## Components and Interfaces

### ZenProvider (implements Provider trait)

**Purpose**: Zen provider implementation that integrates with ricecoder-providers

**Responsibilities**:

- Implement Provider trait methods (id, name, models, chat, chat_stream, count_tokens, health_check)
- Manage Zen API client and authentication
- Cache model listings and health check results
- Handle errors and convert to Provider error types
- Support configuration via ProviderManager

**Key Methods** (from Provider trait):

- `id() -> &str` - Returns "zen"
- `name() -> &str` - Returns "OpenCode Zen"
- `models() -> Vec<ModelInfo>` - Get available models (cached)
- `chat(request: ChatRequest) -> Result<ChatResponse>` - Send chat request
- `chat_stream(request: ChatRequest) -> Result<ChatStream>` - Stream chat response
- `count_tokens(content: &str, model: &str) -> Result<usize>` - Count tokens
- `health_check() -> Result<bool>` - Verify Zen API availability

### Zen API Client

**Purpose**: Low-level communication with Zen API (opencode.ai)

**Responsibilities**:

- HTTP request/response handling
- Request marshaling (convert to Zen API format)
- Response unmarshaling (parse Zen API responses)
- Error handling (map Zen errors to local error types)
- Retry logic (exponential backoff for transient errors)
- Rate limiting (handle 429 responses with backoff)
- Authentication (include API key in requests)
- Fallback strategies (use cached data or approximations when API unavailable)

**Endpoints**:

- `GET /models` - List available models
- `POST /chat/completions` - Chat completion (non-streaming)
- `POST /chat/completions` with `stream: true` - Streaming chat completion
- `POST /token/count` - Count tokens for content
- `GET /health` - Health check endpoint

**Key Methods**:

- `list_models() -> Result<Vec<ZenModel>>` - Fetch available models
- `chat(request: ChatRequest) -> Result<ChatResponse>` - Non-streaming request
- `chat_stream(request: ChatRequest) -> Result<Stream<ChatDelta>>` - Streaming request
- `count_tokens(content: &str, model: &str) -> Result<usize>` - Count tokens
- `health_check() -> Result<()>` - Verify API availability
- `estimate_tokens(content: &str) -> usize` - Approximate token count (fallback)

### Configuration Integration

**Purpose**: Integrate Zen with ricecoder-providers configuration system

**Responsibilities**:

- Load Zen API key from ricecoder-storage or environment variables
- Validate API key format and connectivity
- Support per-command and per-action defaults
- Integrate with ProviderManager configuration loading

**Configuration Keys**:

- `providers.zen.api_key` - Zen API key (from env or storage)
- `providers.zen.enabled` - Enable/disable Zen provider
- `providers.zen.default_model` - Default model for Zen
- `providers.zen.timeout` - Request timeout (default: 30s)
- `providers.zen.retry_count` - Max retries (default: 3)

---

## Data Models

Zen uses data models from ricecoder-providers with Zen-specific extensions:

### ZenModel (extends ModelInfo from ricecoder-providers)

```rust
pub struct ZenModel {
    pub id: String,                          // Unique model identifier (e.g., "zen-gpt4")
    pub name: String,                        // Human-readable name
    pub provider: String,                    // "zen"
    pub capabilities: Vec<Capability>,       // Model capabilities (Chat, Code, Vision, etc.)
    pub context_window: usize,               // Maximum context window in tokens
    pub pricing: Option<Pricing>,            // Cost per 1k input/output tokens
}

pub struct Pricing {
    pub input_cost_per_1k: f64,              // Cost per 1000 input tokens
    pub output_cost_per_1k: f64,             // Cost per 1000 output tokens
}
```

### Zen API Response Models

```rust
pub struct ZenListModelsResponse {
    pub models: Vec<ZenModel>,               // Available models
    pub updated_at: DateTime<Utc>,           // When list was last updated
}

pub struct ZenChatRequest {
    pub model: String,                       // Model ID
    pub messages: Vec<Message>,              // Chat messages
    pub temperature: Option<f32>,            // Sampling temperature
    pub max_tokens: Option<usize>,           // Max tokens in response
    pub stream: bool,                        // Enable streaming
}

pub struct ZenChatResponse {
    pub id: String,                          // Response ID
    pub model: String,                       // Model used
    pub content: String,                     // Response content
    pub usage: TokenUsage,                   // Token usage
    pub finish_reason: String,               // Why response ended
}

pub struct TokenUsage {
    pub prompt_tokens: usize,                // Input tokens
    pub completion_tokens: usize,            // Output tokens
    pub total_tokens: usize,                 // Total tokens
}
```

### Error Types (integrate with ProviderError)

```rust
pub enum ZenError {
    AuthenticationFailed(String),            // Auth failed with reason
    InvalidApiKey,                           // API key format invalid
    ModelNotFound(String),                   // Model not found
    ApiError(String),                        // Zen API error
    NetworkError(String),                    // Network connectivity error
    RateLimited,                             // Rate limited by Zen API
    Timeout,                                 // Request timeout
}

// Converts to ProviderError for consistency with other providers
impl From<ZenError> for ProviderError { ... }
```

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Provider Trait Implementation

*For any* Zen provider instance, calling the same Provider trait method with the same input SHALL produce consistent behavior (success or specific error type).

**Validates: Requirements 1.1, 1.2**

**Rationale**: Ensures Zen provider behaves consistently with other providers. The Provider trait contract must be honored for all implementations.

### Property 2: Model Caching Correctness

*For any* model listing request, if cache is valid (TTL not expired), the system SHALL return cached models without calling Zen API. When API is unavailable and cache exists, cached models SHALL be returned; when cache is empty, error SHALL be returned.

**Validates: Requirements 2.2, 2.4, 2.5**

**Rationale**: Ensures efficient model discovery while maintaining correctness. Cached models should be used until TTL expires. Fallback to cache ensures graceful degradation when API is unavailable.

### Property 3: Token Counting Accuracy

*For any* content string and Zen model, token count from API SHALL be within 5% of actual tokens used by Zen API. When API is unavailable, approximation (4 characters ≈ 1 token) SHALL be used as fallback.

**Validates: Requirements 4.1, 4.2, 4.5**

**Rationale**: Ensures accurate cost estimation and context window management. Token counts must be reliable for planning. Fallback approximation ensures graceful degradation when API is unavailable.

### Property 4: Authentication Persistence

*For any* valid Zen API key, the system SHALL successfully authenticate all subsequent requests without requiring re-authentication, until the key is invalidated.

**Validates: Requirements 1.3, 1.4**

**Rationale**: Ensures users don't need to re-authenticate repeatedly. Once authenticated, the session remains valid for the key's lifetime.

### Property 5: Rate Limiting Handling

*For any* rate-limited response (HTTP 429), the system SHALL respect the Retry-After header if present and retry the request after the specified delay. If no Retry-After header, exponential backoff SHALL be used.

**Validates: Requirements 3.5**

**Rationale**: Ensures graceful handling of rate limiting. Respecting Retry-After header prevents overwhelming the API; exponential backoff provides sensible default behavior.

### Property 6: Health Check Reliability

*For any* health check request, the system SHALL accurately report Zen API availability (success if available, specific error if unavailable).

**Validates: Requirements 5.1, 5.2, 5.3, 5.4, 5.5**

**Rationale**: Ensures early detection of Zen API issues. Health checks must accurately reflect actual availability.

---

## Error Handling

Zen provider errors integrate with ricecoder-providers ProviderError type:

### Error Categories and Handling

**Authentication Errors**:

- Invalid API key → Return ProviderError::AuthError
- Missing API key → Return ProviderError::ConfigError
- Network error → Retry with backoff, then return ProviderError::NetworkError

**Model Errors**:

- Model not found → Return ProviderError::InvalidModel
- Model unavailable → Return ProviderError::ProviderError
- Rate limited → Return ProviderError::RateLimited

**Network Errors**:

- Timeout → Retry with backoff (max 3 retries, 30 second timeout), then return ProviderError::Timeout
- Connection refused → Return ProviderError::NetworkError
- DNS resolution failure → Return ProviderError::NetworkError

**Fallback Strategies**:

- Model listing unavailable → Use cached models if available, otherwise return error
- Token counting unavailable → Use approximation (4 characters ≈ 1 token) as fallback
- Health check unavailable → Assume API is down, return error

### Retry Strategy

- **Transient errors** (timeout, rate limit, 5xx): Exponential backoff (1s, 2s, 4s)
- **Rate limiting** (429): Respect Retry-After header if present; otherwise use exponential backoff
- **Permanent errors** (4xx except 429, invalid key): No retry, immediate error
- **Max retries**: 3 attempts per request
- **Total timeout**: 30 seconds per request

### Logging

- Log all authentication attempts (success and failure)
- Log API requests and responses (without sensitive data)
- Log errors with full context (server-side only)
- Never log API keys or sensitive data in any output

---

## Testing Strategy

### Unit Testing

- Test Zen provider trait implementation (all methods)
- Test API client request/response handling
- Test token counting accuracy
- Test error handling (auth, network, rate limit)
- Test model caching (TTL, refresh)
- Test health check logic
- Test configuration loading

### Property-Based Testing

- **Property 1**: Provider trait consistency - For any method call, behavior is consistent
- **Property 2**: Model caching - For any valid cache, cached models returned without API call; fallback to cache when API unavailable
- **Property 3**: Token counting accuracy - For any content, token count within 5% of actual; fallback to approximation when API unavailable
- **Property 4**: Authentication persistence - For any valid key, requests succeed without re-auth
- **Property 5**: Rate limiting handling - For any 429 response, retry with Retry-After or exponential backoff
- **Property 6**: Health check reliability - For any health check, result accurately reflects availability

### Integration Testing

- Test Zen provider registration with ProviderRegistry
- Test Zen provider with ProviderManager
- Test configuration loading from ricecoder-storage
- Test chat completion through Provider trait interface
- Test streaming responses
- Test error handling and recovery

## Performance Targets

- **Model listing**: < 500ms (cached)
- **Zen API requests**: < 30 seconds
- **Token counting**: < 100ms (cached)
- **Health checks**: < 5 seconds
- **Model caching**: 5 minute TTL
- **Health check caching**: 1 minute TTL

## Security Considerations

- **API Key Storage**: Stored securely via ricecoder-storage, never logged
- **HTTPS Only**: All Zen API communication uses TLS 1.2+
- **Input Validation**: All requests validated before sending to Zen API
- **Error Messages**: Never expose API keys, internal paths, or sensitive data
- **Audit Logging**: All authentication events logged for compliance

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-zen/requirements.md`
- **Providers Spec**: `.kiro/specs/ricecoder-providers/requirements.md`
- **Providers Design**: `.kiro/specs/ricecoder-providers/design.md`
- **Storage Spec**: `.kiro/specs/ricecoder-storage/design.md`
