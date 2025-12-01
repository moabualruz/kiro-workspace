# Ricecoder Completion - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: MVP

---

## Overview

The Completion module provides AI-powered code completion with tab completion, inline suggestions, ghost text, and multi-line completion support.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                  Completion Manager                          │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ Completion  │  │   Context   │  │    Suggestion       │ │
│  │   Engine    │  │   Builder   │  │    Ranker           │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Ghost     │  │   Cache     │  │    Debouncer        │ │
│  │   Text      │  │   Manager   │  │                     │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### CompletionManager
- Central coordinator for completion
- Manages completion lifecycle
- Handles completion requests

### CompletionEngine
- Generates completions using AI
- Supports multiple providers
- Handles streaming

### ContextBuilder
- Builds context for completion
- Includes relevant code
- Manages token budget

### SuggestionRanker
- Ranks completion suggestions
- Considers relevance
- Considers recency

### GhostText
- Renders ghost text suggestions
- Handles acceptance
- Handles rejection

### CacheManager
- Caches completions
- Handles invalidation
- Improves performance

### Debouncer
- Debounces completion requests
- Reduces API calls
- Improves responsiveness

## Data Models

```rust
pub struct CompletionRequest {
    pub file: PathBuf,
    pub position: Position,
    pub prefix: String,
    pub suffix: String,
    pub language: String,
    pub context: CompletionContext,
}

pub struct CompletionContext {
    pub files: Vec<FileContext>,
    pub symbols: Vec<Symbol>,
    pub imports: Vec<String>,
    pub max_tokens: usize,
}

pub struct CompletionResponse {
    pub suggestions: Vec<Suggestion>,
    pub is_incomplete: bool,
    pub metadata: CompletionMetadata,
}

pub struct Suggestion {
    pub text: String,
    pub display_text: String,
    pub kind: SuggestionKind,
    pub range: Range,
    pub score: f32,
    pub documentation: Option<String>,
}

pub enum SuggestionKind {
    Text,
    Method,
    Function,
    Constructor,
    Field,
    Variable,
    Class,
    Interface,
    Module,
    Property,
    Unit,
    Value,
    Enum,
    Keyword,
    Snippet,
    Color,
    File,
    Reference,
    Folder,
    EnumMember,
    Constant,
    Struct,
    Event,
    Operator,
    TypeParameter,
}

pub struct CompletionMetadata {
    pub provider: String,
    pub model: String,
    pub tokens_used: usize,
    pub latency: Duration,
    pub cached: bool,
}

pub struct GhostTextConfig {
    pub enabled: bool,
    pub delay: Duration,
    pub max_lines: usize,
    pub style: GhostTextStyle,
}

pub struct GhostTextStyle {
    pub color: String,
    pub opacity: f32,
    pub italic: bool,
}

pub struct CompletionConfig {
    pub enabled: bool,
    pub provider: String,
    pub model: String,
    pub debounce_ms: u64,
    pub max_suggestions: usize,
    pub ghost_text: GhostTextConfig,
}
```

## Completion Flow

```rust
impl CompletionManager {
    pub async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse, CompletionError> {
        // 1. Check cache
        if let Some(cached) = self.cache.get(&request) {
            return Ok(cached);
        }
        
        // 2. Build context
        let context = self.context_builder.build(&request)?;
        
        // 3. Generate completions
        let suggestions = self.engine.complete(&request, &context).await?;
        
        // 4. Rank suggestions
        let ranked = self.ranker.rank(suggestions);
        
        // 5. Cache result
        let response = CompletionResponse {
            suggestions: ranked,
            is_incomplete: false,
            metadata: CompletionMetadata::default(),
        };
        self.cache.set(&request, &response);
        
        Ok(response)
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Completion Relevance
*For any* completion request, suggestions SHALL be syntactically valid for the given position.
**Validates: Requirements 1.1, 1.2**

### Property 2: Cache Consistency
*For any* cached completion, the cache SHALL be invalidated when the file changes.
**Validates: Requirements 2.1, 2.2**

### Property 3: Debounce Effectiveness
*For any* rapid sequence of requests, only the final request SHALL trigger completion.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum CompletionError {
    #[error("Context building failed: {0}")]
    ContextError(String),
    
    #[error("Completion failed: {0}")]
    CompletionFailed(String),
    
    #[error("Provider error: {0}")]
    ProviderError(#[from] ProviderError),
    
    #[error("Timeout")]
    Timeout,
}
```

## Testing Strategy

### Unit Tests
- Context building tests
- Suggestion ranking tests
- Cache tests

### Property-Based Tests
- Completion relevance
- Cache consistency
- Debounce effectiveness

### Integration Tests
- Full completion flow
- Provider integration

---

## Dependencies

- `ricecoder-providers` - AI providers
- `ricecoder-lsp` - LSP integration
- `tokio` - Async runtime
