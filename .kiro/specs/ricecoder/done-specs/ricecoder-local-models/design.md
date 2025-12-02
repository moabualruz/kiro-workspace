# Local Models Provider - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

**Project**: Standalone RiceCoder (`projects/ricecoder/`)

**Parent Spec**:

- Active: `.kiro/specs/ricecoder-providers/` (if not archived)
- Archived: `.kiro/specs/ricecoder/done-specs/ricecoder-providers/`

---

## Overview

Local Models Provider adds offline-first AI capabilities to RiceCoder's provider system through Ollama integration. Local Models is implemented as a provider module within the standalone RiceCoder project's ricecoder-providers crate (`projects/ricecoder/crates/ricecoder-providers/`), following the same architecture as other providers (OpenAI, Anthropic, Zen, Google).

**Key Design Decisions**:

1. **Provider Trait Compliance**: OllamaProvider implements the Provider trait from ricecoder-providers, ensuring consistency with other providers and enabling seamless integration into the provider registry.

2. **Caching Strategy**: Model listings are cached with a 5-minute TTL to reduce API calls while maintaining freshness. When Ollama is unavailable, cached models are returned if available; otherwise, an explicit error is reported.

3. **Offline-First Approach**: The system gracefully degrades when Ollama is unavailable, using cached data when possible and providing clear error messages when not.

4. **Streaming Support**: Streaming chat completion is implemented using futures::Stream for non-blocking response handling.

5. **Retry Logic**: Exponential backoff retry logic handles transient network errors automatically.

## Architecture

Local Models is implemented as a provider module within ricecoder-providers:

```text
projects/ricecoder/crates/ricecoder-providers/
├── src/
│   ├── lib.rs
│   ├── provider.rs (Provider trait)
│   ├── models.rs (Data models)
│   ├── error.rs (Error types)
│   ├── providers/
│   │   ├── mod.rs
│   │   ├── openai.rs
│   │   ├── anthropic.rs
│   │   ├── zen.rs
│   │   ├── google.rs
│   │   ├── ollama.rs        ← Local Models provider implementation
│   │   └── ollama_config.rs ← Ollama configuration
│   └── ...
├── tests/
│   ├── ollama_provider.rs
│   ├── ollama_provider_configuration.rs
│   ├── ollama_provider_registration.rs
│   └── ...
```

## Components and Interfaces

### OllamaProvider (implements Provider trait)

**Purpose**: Ollama provider implementation that integrates with ricecoder-providers

**Responsibilities**:

- Implement Provider trait methods (id, name, models, chat, chat_stream, count_tokens, health_check)
- Manage Ollama API client and connection
- Cache model listings and health check results
- Handle errors and convert to Provider error types
- Support configuration via ProviderManager
- Register with ProviderRegistry on initialization

**Key Methods** (from Provider trait):

- `id() -> &str` - Returns "ollama"
- `name() -> &str` - Returns "Ollama (Local Models)"
- `models() -> Vec<ModelInfo>` - Get available models (cached); returns cached models if Ollama unavailable
- `chat(request: ChatRequest) -> Result<ChatResponse>` - Send chat request with token usage
- `chat_stream(request: ChatRequest) -> Result<ChatStream>` - Stream chat response from Ollama
- `count_tokens(content: &str, model: &str) -> Result<usize>` - Count tokens (estimate based on model)
- `health_check() -> Result<bool>` - Verify Ollama availability

**Registration Mechanism**:

- OllamaProvider is instantiated with configuration (Ollama URL, default model, etc.)
- Provider registers itself with ProviderRegistry using `registry.register("ollama", provider)`
- Registration happens during application initialization or when provider is explicitly enabled
- Provider can be discovered by ID ("ollama") or listed among all available providers

### Ollama API Client

**Purpose**: Low-level communication with Ollama API
**Responsibilities**:

- HTTP request/response handling
- Request marshaling (convert to Ollama API format)
- Response unmarshaling (parse Ollama API response)
- Error handling (map Ollama errors to local error types)
- Retry logic (exponential backoff for transient errors)
- Connection management (verify Ollama is running)

**Endpoints**:

- `GET /api/tags` - List available models
- `POST /api/chat` - Chat completion (non-streaming)
- `POST /api/chat` with `stream: true` - Streaming chat completion
- `GET /api/show` - Get model details
- `GET /` - Health check endpoint

### ModelCache

**Purpose**: Cache model listings with TTL to reduce API calls and support offline operation

**Responsibilities**:

- Store model listings in memory with expiration (5-minute default TTL)
- Invalidate cache on expiration
- Return cached models when available
- Refresh from Ollama when cache expires
- Handle cache misses gracefully (return cached data if available, or error if not)
- Support fallback behavior when Ollama is unavailable (return cached models if available)

**Fallback Behavior**:

When Ollama is unavailable:

1. If cache is valid (not expired), return cached models
2. If cache is expired but data exists, return stale cached models with warning
3. If no cache exists, return explicit error indicating Ollama is unavailable

### ModelManager

**Purpose**: Manage model lifecycle operations (pull, remove, update) - SHOULD priority

**Responsibilities** (Requirement 4 - SHOULD priority):

- Pull models from Ollama registry with progress reporting
- Remove models from local storage and free disk space
- Update models to newer versions
- Report progress during long operations via `PullProgress` struct
- Handle model metadata and sizes
- Maintain model metadata consistency after operations

**Note**: Model management operations are marked as SHOULD priority. Core chat functionality (Requirements 1-3) is prioritized first; model management is implemented as an enhancement.

## Data Models

```rust
pub struct LocalModelConfig {
    pub ollama_url: String,
    pub default_model: String,
    pub models: Vec<LocalModelSettings>,
    pub auto_pull: bool,
}

pub struct LocalModelSettings {
    pub name: String,
    pub context_size: usize,
    pub temperature: f32,
    pub system_prompt: Option<String>,
}

pub struct LocalModelInfo {
    pub name: String,
    pub size: u64,
    pub modified_at: DateTime<Utc>,
    pub digest: String,
    pub details: ModelDetails,
}

pub struct ModelDetails {
    pub format: String,
    pub family: String,
    pub parameter_size: String,
    pub quantization_level: String,
}

pub struct OllamaResponse {
    pub model: String,
    pub response: String,
    pub done: bool,
    pub context: Option<Vec<i64>>,
    pub total_duration: Option<u64>,
    pub eval_count: Option<u64>,
    pub token_usage: TokenUsage,  // Requirement 3.2: Include token usage in response
}

pub struct ModelCache {
    pub models: Vec<LocalModelInfo>,
    pub cached_at: DateTime<Utc>,
    pub ttl_seconds: u64,
}

pub struct PullProgress {
    pub model: String,
    pub status: String,
    pub digest: String,
    pub total: u64,
    pub completed: u64,
}

pub struct TokenUsage {
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub total_tokens: usize,
}
```

## Ollama Integration

```rust
pub struct OllamaClient {
    base_url: String,
    client: reqwest::Client,
}

impl OllamaClient {
    pub async fn list_models(&self) -> Result<Vec<LocalModelInfo>, OllamaError>;
    pub async fn pull_model(&self, name: &str) -> Result<PullProgress, OllamaError>;
    pub async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, OllamaError>;
    pub async fn chat_stream(&self, request: ChatRequest) -> Result<ChatStream, OllamaError>;
    pub async fn embeddings(&self, model: &str, text: &str) -> Result<Vec<f32>, OllamaError>;
    pub async fn health(&self) -> Result<bool, OllamaError>;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

**Requirement Coverage**: Each property below is derived from specific acceptance criteria in the requirements document. Properties are universally quantified (for all inputs of a certain type) and testable through property-based testing.

### Property 1: Provider Trait Implementation

*For any* OllamaProvider instance, all Provider trait methods SHALL be implemented and callable without panicking.
**Validates: Requirements 1.1, 1.2**

### Property 2: Model Listing Consistency

*For any* Ollama instance with available models, calling `models()` SHALL return all locally available models with accurate metadata (name, size, digest).
**Validates: Requirements 2.1, 2.3**

### Property 3: Model Cache Correctness

*For any* valid model cache within TTL, subsequent calls to `models()` SHALL return cached results without calling Ollama API.
**Validates: Requirements 2.2, 2.4**

### Property 4: Chat Request Routing

*For any* valid chat request to a loaded model, the system SHALL route the request through Ollama API and return a response with token usage information.
**Validates: Requirements 3.1, 3.2**

### Property 5: Streaming Response Handling

*For any* streaming chat request, the system SHALL stream responses from Ollama without buffering the entire response.
**Validates: Requirements 3.3**

### Property 6: Error Handling and Reporting

*For any* failed operation (model not found, Ollama unavailable, network error), the system SHALL return an explicit error with context and allow retry.
**Validates: Requirements 1.5, 3.4, 3.5**

### Property 7: Model Management Operations

*For any* model management operation (pull, remove, update), the system SHALL report progress and maintain model metadata consistency.
**Validates: Requirements 4.1, 4.2, 4.3, 4.4**

### Property 8: Offline Fallback Behavior

*For any* model listing request when Ollama is unavailable, the system SHALL return cached models if available, or return an explicit error if no cache exists.
**Validates: Requirements 2.5**

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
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
    
    #[error("Timeout after {0}ms")]
    Timeout(u64),
}
```

**Error Handling Strategy**:

- All errors are explicit and specific (no generic `String` errors in public APIs)
- Errors include context for debugging and user feedback
- Transient errors (network, timeouts) trigger retry logic with exponential backoff (max 3 retries)
- Permanent errors (model not found, invalid config) fail immediately
- All errors are converted to Provider error types for consistency with ricecoder-providers
- Requirement 1.5, 3.4, 3.5: Errors allow retry and provide clear context for user feedback

## Testing Strategy

### Unit Tests

- Ollama client tests with mocks
- Model cache tests (TTL, expiration, refresh)
- Configuration loading and validation tests
- Error handling for each error type
- Provider trait implementation tests

### Property-Based Tests

- **Property 1**: Provider trait implementation is consistent
- **Property 2**: Model listing returns all available models
- **Property 3**: Model cache returns cached results within TTL
- **Property 4**: Chat requests are routed correctly through Ollama API
- **Property 5**: Streaming responses are handled without buffering
- **Property 6**: Errors are explicit and include context
- **Property 7**: Model management operations maintain consistency

### Integration Tests

- Real Ollama integration (optional, requires Ollama running)
- Model pull and chat tests
- Provider registration with ProviderRegistry
- Configuration loading from ricecoder-storage

---

## Dependencies

- `reqwest` - HTTP client for Ollama API
- `tokio` - Async runtime
- `serde` - Serialization/deserialization
- `serde_json` - JSON parsing
- `futures` - Stream handling
- `thiserror` - Error type derivation
- `chrono` - DateTime handling for cache TTL
