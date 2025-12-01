# Local Models Provider - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

**Parent Spec**: `.kiro/specs/ricecoder-providers/`

---

## Overview

Local Models Provider adds offline-first AI capabilities to RiceCoder's provider system through Ollama integration. Local Models is implemented as a provider module within ricecoder-providers, following the same architecture as other providers (OpenAI, Anthropic, Zen, Google).

## Architecture

Local Models is implemented as a provider module within ricecoder-providers:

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
│   │   ├── zen.rs
│   │   ├── google.rs
│   │   └── ollama.rs        ← Local Models provider implementation
│   ├── context_compactor.rs
│   └── token_counter.rs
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

**Key Methods** (from Provider trait):
- `id() -> &str` - Returns "ollama"
- `name() -> &str` - Returns "Ollama (Local Models)"
- `models() -> Vec<ModelInfo>` - Get available models (cached)
- `chat(request: ChatRequest) -> Result<ChatResponse>` - Send chat request
- `chat_stream(request: ChatRequest) -> Result<ChatStream>` - Stream chat response
- `count_tokens(content: &str, model: &str) -> Result<usize>` - Count tokens
- `health_check() -> Result<bool>` - Verify Ollama availability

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
- Checks Ollama availability
- Monitors model loading status
- Reports resource usage

### ModelLoader
- Pulls models from registry
- Manages model storage
- Handles model updates

### ContextManager
- Manages context window for local models
- Handles context truncation
- Optimizes for local inference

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

### Property 1: Offline Availability
*For any* loaded local model, chat requests SHALL succeed without network connectivity to external services.
**Validates: Requirements 1.1, 1.2**

### Property 2: Model Listing Consistency
*For any* Ollama instance, listing models SHALL return all locally available models with accurate metadata.
**Validates: Requirements 2.1, 2.2**

### Property 3: Graceful Degradation
*For any* Ollama unavailability, the system SHALL report clear error and suggest fallback options.
**Validates: Requirements 3.1, 3.2**

---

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
}
```

## Testing Strategy

### Unit Tests
- Ollama client tests with mocks
- Model registry tests
- Configuration tests

### Property-Based Tests
- Offline availability
- Model listing consistency
- Graceful degradation

### Integration Tests
- Real Ollama integration (optional)
- Model pull and chat tests

---

## Dependencies

- `reqwest` - HTTP client
- `tokio` - Async runtime
- `serde` - Serialization
- `futures` - Stream handling
