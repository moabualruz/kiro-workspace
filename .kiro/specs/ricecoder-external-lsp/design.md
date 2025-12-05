# External LSP Integration - Design

**Status**: Phase 4 - Beta Polishing (End of Phase)

**Date**: December 4, 2025

**Architecture**: Language-Agnostic, Configuration-Driven, Process-Managed

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

---

## Overview

This design describes the integration of external LSP servers into ricecoder to provide real semantic intelligence. The architecture uses a proxy pattern where ricecoder acts as an LSP client to external servers while maintaining its own LSP server interface for editors.

The system supports **unlimited LSP servers** through configuration-driven output mapping. Any LSP server implementing the Language Server Protocol can be configured, and non-standard response formats can be handled through transformation rules that map LSP output to ricecoder's internal models.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         Ricecoder LSP Proxy                              │
├─────────────────────────────────────────────────────────────────────────┤
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────────────┐ │
│  │  LSP Server     │  │  Request        │  │  Response               │ │
│  │  Registry       │  │  Router         │  │  Merger                 │ │
│  │  (Config)       │  │  (Language)     │  │  (External + Internal)  │ │
│  └────────┬────────┘  └────────┬────────┘  └────────────┬────────────┘ │
│           │                    │                        │              │
│  ┌────────▼────────────────────▼────────────────────────▼────────────┐ │
│  │                    External LSP Client Pool                        │ │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐             │ │
│  │  │ rust-analyzer│  │  tsserver    │  │   pylsp      │  ...        │ │
│  │  │   Client     │  │   Client     │  │   Client     │             │ │
│  │  └──────────────┘  └──────────────┘  └──────────────┘             │ │
│  └───────────────────────────────────────────────────────────────────┘ │
│                                                                         │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                    Process Manager                               │   │
│  │  - Spawn/terminate LSP server processes                         │   │
│  │  - Health monitoring and auto-restart                           │   │
│  │  - Resource management (memory, CPU limits)                     │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                                                                         │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │                    Fallback Provider                             │   │
│  │  - Internal completion (existing ricecoder-completion)          │   │
│  │  - Internal diagnostics (existing ricecoder-lsp)                │   │
│  │  - Used when external LSP unavailable                           │   │
│  └─────────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Module Organization

```
projects/ricecoder/crates/ricecoder-external-lsp/
├── src/
│   ├── lib.rs                    # Re-exports public types
│   ├── types.rs                  # Core data structures
│   ├── proxy.rs                  # LSP proxy implementation
│   ├── client/
│   │   ├── mod.rs               # Re-exports
│   │   ├── connection.rs        # LSP client connection
│   │   ├── protocol.rs          # JSON-RPC protocol handling
│   │   └── capabilities.rs      # Capability negotiation
│   ├── process/
│   │   ├── mod.rs               # Re-exports
│   │   ├── manager.rs           # Process lifecycle management
│   │   ├── health.rs            # Health checking
│   │   └── pool.rs              # Client pool management
│   ├── registry/
│   │   ├── mod.rs               # Re-exports
│   │   ├── config.rs            # Registry configuration
│   │   ├── discovery.rs         # LSP server discovery
│   │   └── defaults.rs          # Default server configurations
│   ├── mapping/
│   │   ├── mod.rs               # Re-exports
│   │   ├── transformer.rs       # Output transformation engine
│   │   ├── json_path.rs         # JSON path expression parser
│   │   ├── completion.rs        # Completion mapping
│   │   ├── diagnostics.rs       # Diagnostics mapping
│   │   └── hover.rs             # Hover mapping
│   ├── merger/
│   │   ├── mod.rs               # Re-exports
│   │   ├── completion.rs        # Completion merging
│   │   ├── diagnostics.rs       # Diagnostics merging
│   │   └── hover.rs             # Hover merging
│   └── error.rs                 # Error types
├── tests/
│   ├── process_manager_tests.rs
│   ├── client_tests.rs
│   ├── mapping_tests.rs
│   └── integration_tests.rs
└── Cargo.toml
```

---

## Data Models

### LSP Server Configuration

```rust
/// Configuration for an external LSP server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LspServerConfig {
    /// Language identifier (e.g., "rust", "typescript")
    pub language: String,
    /// File extensions this server handles
    pub extensions: Vec<String>,
    /// Executable path (can use $PATH)
    pub executable: String,
    /// Command line arguments
    pub args: Vec<String>,
    /// Environment variables
    pub env: HashMap<String, String>,
    /// Initialization options (sent in initialize request)
    pub init_options: Option<serde_json::Value>,
    /// Whether this server is enabled
    pub enabled: bool,
    /// Timeout for requests in milliseconds
    pub timeout_ms: u64,
    /// Maximum restart attempts
    pub max_restarts: u32,
    /// Idle timeout before shutdown (0 = never)
    pub idle_timeout_ms: u64,
    /// Output mapping rules for transforming LSP responses
    pub output_mapping: Option<OutputMappingConfig>,
}

/// Configuration for mapping LSP server output to ricecoder models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputMappingConfig {
    /// Mapping rules for completion items
    pub completion: Option<CompletionMappingRules>,
    /// Mapping rules for diagnostics
    pub diagnostics: Option<DiagnosticsMappingRules>,
    /// Mapping rules for hover information
    pub hover: Option<HoverMappingRules>,
    /// Custom transformation functions (by name)
    pub custom_transforms: Option<HashMap<String, String>>,
}

/// Mapping rules for completion items
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionMappingRules {
    /// JSON path to completion items array
    pub items_path: String,  // e.g., "$.result.items"
    /// Field mappings for each completion item
    pub field_mappings: HashMap<String, String>,  // e.g., {"label": "$.label", "detail": "$.detail"}
    /// Optional transformation function name
    pub transform: Option<String>,
}

/// Mapping rules for diagnostics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsMappingRules {
    /// JSON path to diagnostics array
    pub items_path: String,  // e.g., "$.result"
    /// Field mappings for each diagnostic
    pub field_mappings: HashMap<String, String>,
    /// Optional transformation function name
    pub transform: Option<String>,
}

/// Mapping rules for hover information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoverMappingRules {
    /// JSON path to hover content
    pub content_path: String,  // e.g., "$.result.contents"
    /// Field mappings for hover data
    pub field_mappings: HashMap<String, String>,
    /// Optional transformation function name
    pub transform: Option<String>,
}

/// Registry of all configured LSP servers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LspServerRegistry {
    /// Map of language to server configurations
    pub servers: HashMap<String, Vec<LspServerConfig>>,
    /// Global settings
    pub global: GlobalLspSettings,
}

/// Global LSP settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalLspSettings {
    /// Maximum concurrent LSP server processes
    pub max_processes: usize,
    /// Default request timeout
    pub default_timeout_ms: u64,
    /// Enable fallback to internal providers
    pub enable_fallback: bool,
    /// Health check interval
    pub health_check_interval_ms: u64,
}
```

### LSP Client State

```rust
/// State of an LSP client connection
#[derive(Debug, Clone)]
pub enum ClientState {
    /// Not started
    Stopped,
    /// Starting up
    Starting,
    /// Running and healthy
    Running,
    /// Unhealthy (failed health checks)
    Unhealthy,
    /// Shutting down
    ShuttingDown,
    /// Crashed (will attempt restart)
    Crashed { restart_count: u32 },
}

/// An active LSP client connection
pub struct LspClient {
    /// Configuration for this client
    pub config: LspServerConfig,
    /// Current state
    pub state: ClientState,
    /// Child process handle
    pub process: Option<Child>,
    /// Stdin writer for sending requests
    pub stdin: Option<ChildStdin>,
    /// Pending requests awaiting response
    pub pending_requests: HashMap<RequestId, PendingRequest>,
    /// Server capabilities (after initialization)
    pub capabilities: Option<ServerCapabilities>,
    /// Workspace root
    pub workspace_root: PathBuf,
}
```

### Request/Response Types

```rust
/// A pending LSP request
pub struct PendingRequest {
    pub id: RequestId,
    pub method: String,
    pub sent_at: Instant,
    pub timeout: Duration,
    pub response_tx: oneshot::Sender<LspResult<serde_json::Value>>,
}

/// Result from external LSP with source tracking
pub struct ExternalLspResult<T> {
    /// The result data
    pub data: T,
    /// Source of the result
    pub source: ResultSource,
    /// Time taken to get result
    pub latency: Duration,
}

/// Source of an LSP result
#[derive(Debug, Clone)]
pub enum ResultSource {
    /// From external LSP server
    External { server: String },
    /// From internal fallback provider
    Internal,
    /// Merged from multiple sources
    Merged { sources: Vec<String> },
}
```

---

## Configuration File Format

### Default Configuration (`lsp-servers.yaml`)

```yaml
# External LSP Server Configuration
global:
  max_processes: 5
  default_timeout_ms: 5000
  enable_fallback: true
  health_check_interval_ms: 30000

servers:
  rust:
    - language: rust
      extensions: [".rs"]
      executable: rust-analyzer
      args: []
      env: {}
      enabled: true
      timeout_ms: 10000
      max_restarts: 3
      idle_timeout_ms: 300000  # 5 minutes

  typescript:
    - language: typescript
      extensions: [".ts", ".tsx", ".js", ".jsx"]
      executable: typescript-language-server
      args: ["--stdio"]
      env: {}
      enabled: true
      timeout_ms: 5000
      max_restarts: 3
      idle_timeout_ms: 300000

  python:
    - language: python
      extensions: [".py"]
      executable: pylsp
      args: []
      env: {}
      enabled: true
      timeout_ms: 5000
      max_restarts: 3
      idle_timeout_ms: 300000

  go:
    - language: go
      extensions: [".go"]
      executable: gopls
      args: ["serve"]
      env: {}
      enabled: true
      timeout_ms: 5000
      max_restarts: 3
      idle_timeout_ms: 300000
```

---

## Process Management

### Lifecycle State Machine

```
                    ┌─────────┐
                    │ Stopped │
                    └────┬────┘
                         │ spawn()
                         ▼
                    ┌─────────┐
              ┌─────│Starting │─────┐
              │     └────┬────┘     │
              │          │ init ok  │ init fail
              │          ▼          │
              │     ┌─────────┐     │
              │     │ Running │     │
              │     └────┬────┘     │
              │          │          │
    health ok │          │ crash/   │
              │          │ unhealthy│
              │          ▼          │
              │     ┌─────────┐     │
              └─────│Unhealthy│─────┘
                    └────┬────┘
                         │ restart
                         ▼
                    ┌─────────┐
                    │ Crashed │──────┐
                    └────┬────┘      │ max restarts
                         │ restart   │
                         ▼           ▼
                    ┌─────────┐  ┌─────────┐
                    │Starting │  │ Stopped │
                    └─────────┘  └─────────┘
```

### Health Check Protocol

```rust
impl LspClient {
    /// Perform health check on the LSP server
    pub async fn health_check(&mut self) -> Result<HealthStatus, LspError> {
        // Send a simple request (e.g., textDocument/hover on empty position)
        // If response within timeout, server is healthy
        // If timeout or error, mark as unhealthy
        
        let start = Instant::now();
        let result = self.send_request("$/alive", json!({})).await;
        let latency = start.elapsed();
        
        match result {
            Ok(_) => Ok(HealthStatus::Healthy { latency }),
            Err(e) if e.is_timeout() => Ok(HealthStatus::Unhealthy { 
                reason: "Request timeout".to_string() 
            }),
            Err(e) => Ok(HealthStatus::Unhealthy { 
                reason: e.to_string() 
            }),
        }
    }
}
```

---

## Output Mapping and Transformation

### Mapping Architecture

The output mapping system transforms LSP server responses to ricecoder's internal models using configuration-driven rules:

```
LSP Server Response (JSON)
  ↓ (Extract via JSON path)
Raw Fields
  ↓ (Apply field mappings)
Intermediate Model
  ↓ (Apply transformation function)
Ricecoder Model (CompletionItem, Diagnostic, etc.)
```

### JSON Path Expression Support

The system uses JSON path expressions to extract fields from LSP responses:

- `$.result.items` - Array of items in result
- `$.result.items[*].label` - Label field from each item
- `$.result.contents.value` - Nested field access
- `$[0].range.start.line` - Array indexing

### Transformation Functions

Custom transformation functions can be registered to handle complex mappings:

```rust
pub trait OutputTransformer: Send + Sync {
    /// Transform extracted fields to ricecoder model
    fn transform(&self, fields: serde_json::Value) -> Result<serde_json::Value, TransformError>;
}

/// Built-in transformers
pub struct CompletionTransformer;
pub struct DiagnosticTransformer;
pub struct HoverTransformer;
```

### Configuration Example

```yaml
servers:
  custom-lsp:
    language: custom
    extensions: [".custom"]
    executable: custom-lsp-server
    output_mapping:
      completion:
        items_path: "$.completions"  # Non-standard path
        field_mappings:
          label: "$.name"            # Non-standard field name
          detail: "$.description"
          kind: "$.type"
        transform: "custom_completion_transform"
      diagnostics:
        items_path: "$.issues"       # Non-standard path
        field_mappings:
          message: "$.error_message"
          range: "$.location"
          severity: "$.level"
```

---

## Response Merging Strategy

### Completion Merging

```rust
impl CompletionMerger {
    /// Merge completions from external LSP and internal provider
    pub fn merge(
        external: Option<Vec<CompletionItem>>,
        internal: Vec<CompletionItem>,
        config: &MergeConfig,
    ) -> Vec<CompletionItem> {
        let mut result = Vec::new();
        
        // External completions have higher priority
        if let Some(ext) = external {
            for item in ext {
                result.push(item.with_source(ResultSource::External));
            }
        }
        
        // Add internal completions that don't duplicate external
        if config.include_internal {
            for item in internal {
                if !result.iter().any(|r| r.label == item.label) {
                    result.push(item.with_source(ResultSource::Internal));
                }
            }
        }
        
        // Sort by relevance score
        result.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal));
        
        result
    }
}
```

### Diagnostics Merging

```rust
impl DiagnosticsMerger {
    /// Merge diagnostics from external LSP and internal provider
    pub fn merge(
        external: Option<Vec<Diagnostic>>,
        internal: Vec<Diagnostic>,
        config: &MergeConfig,
    ) -> Vec<Diagnostic> {
        let mut result = Vec::new();
        
        // External diagnostics are authoritative
        if let Some(ext) = external {
            result.extend(ext);
        }
        
        // Add internal diagnostics only if no external available
        // or if they don't overlap
        if config.include_internal && external.is_none() {
            result.extend(internal);
        }
        
        // Deduplicate by range and message
        result.dedup_by(|a, b| a.range == b.range && a.message == b.message);
        
        result
    }
}
```

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ExternalLspError {
    #[error("LSP server not found: {executable}")]
    ServerNotFound { executable: String },

    #[error("Failed to spawn LSP server: {0}")]
    SpawnFailed(#[from] std::io::Error),

    #[error("LSP server crashed: {reason}")]
    ServerCrashed { reason: String },

    #[error("Request timeout after {timeout_ms}ms")]
    Timeout { timeout_ms: u64 },

    #[error("Protocol error: {0}")]
    ProtocolError(String),

    #[error("Initialization failed: {0}")]
    InitializationFailed(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("No LSP server configured for language: {language}")]
    NoServerForLanguage { language: String },
}

pub type Result<T> = std::result::Result<T, ExternalLspError>;
```

---

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system.*

### Property 1: Process Lifecycle Consistency

*For any* LSP server process, the state transitions SHALL follow the defined state machine, and no process SHALL be orphaned on ricecoder shutdown.

**Validates: Requirements ELSP-1.1, ELSP-1.4**

### Property 2: Request-Response Correlation

*For any* LSP request sent to an external server, the response SHALL be correctly correlated by request ID, and pending requests SHALL timeout if no response is received.

**Validates: Requirements ELSP-3.3, ELSP-3.4**

### Property 3: Graceful Degradation

*For any* external LSP server failure, the system SHALL fall back to internal providers without user-visible errors (other than reduced functionality).

**Validates: Requirements ELSP-4.3, ELSP-5.4, ELSP-6.5**

### Property 4: Configuration Consistency

*For any* configuration change, the system SHALL reload without losing active LSP connections or pending requests.

**Validates: Requirements ELSP-2.4**

### Property 5: Output Mapping Correctness

*For any* LSP server response and configured output mapping rules, the transformed result SHALL contain all required fields mapped correctly, and invalid mappings SHALL be rejected with clear error messages.

**Validates: Requirements ELSP-2.5**

---

## Integration Points

### With ricecoder-lsp

- Reuse existing LSP types (Position, Range, Diagnostic, etc.)
- Extend LspServer to route requests to external servers
- Maintain backward compatibility with internal providers

### With ricecoder-completion

- Reuse CompletionItem types
- Extend completion engine to query external LSP
- Merge external and internal completions

### With ricecoder-storage

- Load LSP server registry from storage
- Use PathResolver for executable discovery
- Cache server state in storage

---

## Testing Strategy

### Unit Tests

- Process manager lifecycle
- Request/response correlation
- Configuration parsing
- Response merging

### Integration Tests

- Spawn and communicate with mock LSP server
- Health check and restart behavior
- Graceful degradation scenarios

### Property Tests

- Process lifecycle state machine
- Request timeout handling
- Configuration reload consistency

---

## Documentation Updates

### Wiki Pages to Update

| Page | Changes Required |
|------|------------------|
| `Code-Completion.md` | Add section on external LSP integration, document fallback behavior |
| `Architecture-Overview.md` | Add LSP proxy layer diagram, update component descriptions |
| `LSP-Integration.md` | Create or update with external LSP server support details |
| `Home.md` | Add links to new External-LSP-Integration.md and External-LSP-Configuration.md |

### New Wiki Pages to Create

| Page | Content |
|------|---------|
| `External-LSP-Integration.md` | Main guide for external LSP feature |
| `External-LSP-Configuration.md` | Configuration reference for LSP servers |

### Migration Notes

Document the following for users upgrading:

1. **What Changed**: Internal providers are now fallback; external LSP servers provide primary semantic intelligence
2. **Configuration**: New `lsp-servers.yaml` configuration file
3. **Requirements**: External LSP servers must be installed separately (rust-analyzer, tsserver, pylsp)
4. **Fallback Behavior**: If external LSP is unavailable, internal providers are used automatically
5. **Performance**: External LSP provides better accuracy but may have higher latency

---

## Code Cleanup Strategy

### Internal Provider Refactoring

```rust
// Before: Internal provider as primary
pub struct RustCompletionProvider;

// After: Internal provider as fallback
/// Fallback completion provider for Rust.
/// 
/// This provider is used when external LSP (rust-analyzer) is unavailable.
/// It provides basic keyword and pattern-based completions.
/// 
/// For full semantic completions, ensure rust-analyzer is installed and configured.
pub struct RustFallbackCompletionProvider;
```

### Module Documentation Updates

Update module-level documentation in:

- `ricecoder-completion/src/lib.rs` - Document fallback architecture
- `ricecoder-completion/src/providers.rs` - Mark providers as fallback
- `ricecoder-lsp/src/lib.rs` - Document external LSP proxy integration
- `ricecoder-lsp/src/completion.rs` - Document completion routing

### Code Paths to Review

| Module | Review Action |
|--------|---------------|
| `ricecoder-completion/src/providers.rs` | Mark as fallback, add documentation |
| `ricecoder-completion/src/engine.rs` | Update to route to external LSP first |
| `ricecoder-lsp/src/completion.rs` | Integrate with external LSP proxy |
| `ricecoder-lsp/src/diagnostics/` | Integrate with external LSP diagnostics |
| `ricecoder-lsp/src/hover/` | Integrate with external LSP hover |

### Backward Compatibility

- All existing public APIs remain unchanged
- Internal providers continue to work as fallback
- Configuration is optional (defaults to internal-only if no external LSP configured)
- No breaking changes to existing functionality

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-external-lsp/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-external-lsp/tasks.md`
- **Current LSP**: `.kiro/specs/ricecoder-lsp/design.md`
- **Current Completion**: `.kiro/specs/ricecoder-completion/design.md`
