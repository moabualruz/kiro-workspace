# RiceCoder Refactoring and Shipping Design

## Overview

This design document specifies the architectural refactoring of RiceCoder to achieve single responsibility principle compliance, clean architecture implementation, and production-ready shipping capabilities. The refactoring transforms the current 37-crate workspace from an organically grown codebase into a maintainable, testable, and shippable system.

**Competitor Analysis Integration**:
- **OpenCode**: Multi-platform approach (CLI + Desktop + Web), 75+ providers, LSP-first architecture
- **Crush**: Glamorous TUI with Bubbletea, production MCP support, sophisticated session management
- **RiceCoder Strategy**: Leverage Rust's performance advantages while adopting best practices from both

**Design Priorities**:
1. **HIGH**: Core functionality and architecture (crates, MCP, providers, sessions)
2. **MEDIUM**: Testing, security, and shipping infrastructure
3. **LOW**: UI/UX enhancements (deferred until core functionality is stable)

**Implementation References**: See `context/feature-translation-mapping.md` for detailed code translation guides from OpenCode and Crush competitors.

---

## 1. Current Architecture Assessment

### Existing Structure Analysis

**Current Crates (37 total)**:
- **Monolithic Crates**: `ricecoder-storage`, `ricecoder-workflows`, `ricecoder-research` (8% of crates)
- **Well-Focused Crates**: 34 crates with clear single responsibilities (92% of crates)
- **Mixed Responsibility**: Only the 3 monolithic crates identified above

**Issues Identified**:
1. `ricecoder-storage`: Storage + completion + LSP + refactoring + industry integrations
2. `ricecoder-workflows`: Workflows + execution + safety + logging + error handling
3. `ricecoder-research`: Research + parsers + patterns + caching + indexing
4. Test files in `src/` directories (already fixed)
5. Complex inter-crate dependencies in monolithic crates
6. Missing shipping infrastructure

**Strengths Identified**:
- 34 crates already follow single responsibility principle
- Comprehensive test coverage in most crates
- Good separation in specialized functionality
- Solid foundation for incremental improvements

---

## 2. Target Architecture Design

### Clean Architecture Implementation

RiceCoder follows Clean Architecture principles adapted for Rust's ownership system and Cargo workspace model:

```
┌─────────────────────────────────────┐
│         Interface Layer             │
│  ┌─────────────────────────────────┐ │
│  │   CLI     TUI     API           │ │
│  └─────────────────────────────────┘ │
└─────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│       Application Layer             │
│  ┌─────────────────────────────────┐ │
│  │  Use Cases & Application Services│ │
│  └─────────────────────────────────┘ │
└─────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│         Domain Layer                │
│  ┌─────────────────────────────────┐ │
│  │  Entities & Business Logic      │ │
│  └─────────────────────────────────┘ │
└─────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│     Infrastructure Layer           │
│  ┌─────────────────────────────────┐ │
│  │  Repositories & External APIs   │ │
│  └─────────────────────────────────┘ │
└─────────────────────────────────────┘
```

**Key Principles**:
- **Dependency Inversion**: All layers depend on abstractions in inner layers
- **Single Responsibility**: Each crate has one primary concern
- **Testability**: Domain logic testable in isolation without infrastructure
- **Pluggability**: Infrastructure easily replaceable
- **MCP Integration**: Model Context Protocol support for extensibility
- **Session Management**: Multi-session support with persistence and sharing
- **Provider Ecosystem**: Curated AI provider management with optimization

### Dependency Injection Container Design

The DI container implements a service locator pattern adapted for Rust's compile-time guarantees and zero-cost abstractions:

**Core Components**:
- **DIContainer**: Thread-safe service registry using `RwLock<HashMap<TypeId, ServiceDescriptor>>`
- **ServiceDescriptor**: Contains factory function, lifetime management, and cached instances
- **Service Lifetimes**: Singleton (shared instance), Transient (new instance per resolution)
- **Feature-Gated Registration**: Optional service registration based on compile-time features

**Service Registration Pattern**:
```rust
container.register(|_| {
    let service = Arc::new(MyService::new());
    Ok(service)
})?;
```

**Service Resolution Pattern**:
```rust
let service: Arc<MyService> = container.resolve()?;
```

**Thread Safety**: All operations use `RwLock` for concurrent access with minimal contention.

**Feature-Based Configuration**: Services registered conditionally based on Cargo features, enabling different deployment configurations.

---



## 3. Crate Refactoring Plan

### Phase 1: Storage Crate Decomposition

**Current**: `ricecoder-storage` (monolithic - 15 modules)
**Target**: 4 focused crates
**Competitor Inspiration**: Crush's embedded SQLite approach, OpenCode's configuration hierarchy

#### 3.1 ricecoder-storage (Data Persistence)
**Responsibility**: Pure data persistence and storage abstractions

**Contents** (extracted from current ricecoder-storage):
- `src/config/` - Configuration storage
- `src/project/` - Project metadata storage
- `src/session/` - Session persistence
- `src/cache/` - Generic caching interfaces
- Core storage abstractions and repository patterns

**Dependencies**:
- `serde`, `tokio`, `thiserror`
- Storage backends: `rusqlite`, `sqlx`, `redis`

**Interfaces**:
```rust
#[async_trait]
pub trait ConfigStorage {
    async fn save_config(&self, config: &Config) -> Result<()>;
    async fn load_config(&self) -> Result<Option<Config>>;
    async fn validate_config(&self, config: &Config) -> Result<ValidationResult>;
}

#[async_trait]
pub trait ProjectStorage {
    async fn save_project(&self, project: &Project) -> Result<()>;
    async fn find_project(&self, id: &ProjectId) -> Result<Option<Project>>;
    async fn list_projects(&self) -> Result<Vec<Project>>;
}

#[async_trait]
pub trait SessionStorage {
    async fn save_session(&self, session: &Session) -> Result<()>;
    async fn load_session(&self, id: &SessionId) -> Result<Option<Session>>;
    async fn list_sessions(&self) -> Result<Vec<Session>>;
    async fn delete_session(&self, id: &SessionId) -> Result<()>;
}
```

**Competitor Inspiration**: Crush's embedded SQLite with SQLC-generated queries for type safety

#### 3.2 ricecoder-completion (Code Completion)
**Responsibility**: Intelligent code completion logic

**Contents** (extracted from ricecoder-storage/src/completion/):
- Language-specific completion engines
- Context-aware suggestion ranking
- Completion caching and optimization
- LSP integration for enhanced completions

**Dependencies**:
- `ricecoder-parsers` (for AST analysis)
- `ricecoder-storage` (for caching)
- `ricecoder-lsp` (for LSP-enhanced completions)

**Competitor Inspiration**: OpenCode's LSP-first approach with automatic language server loading

#### 3.3 ricecoder-industry (Tool Integrations)
**Responsibility**: Integration with external development tools

**Contents** (extracted from ricecoder-storage/src/industry/):
- GitHub, GitLab, Jira integrations
- CI/CD pipeline connections
- IDE plugin communications
- OAuth authentication flows

**Dependencies**:
- HTTP clients, OAuth libraries
- `ricecoder-storage` (for credentials)
- `ricecoder-security` (for secure token management)

**Competitor Inspiration**: OpenCode's enterprise integrations and Crush's tool management patterns

#### 3.4 ricecoder-lsp (Language Server Protocol) - ALREADY EXISTS
**Responsibility**: LSP implementation for IDE integration

**Status**: Already properly structured with focused responsibilities
**Contents**: LSP protocol handling, language-specific analyzers, diagnostic reporting
**Assessment**: No changes needed - well-structured crate

---

### Phase 2: Workflows Crate Decomposition

**Current**: `ricecoder-workflows` (monolithic - 25 modules)
**Target**: 4 focused crates
**Competitor Inspiration**: OpenCode's agent specialization (Build/Plan agents), Crush's session-based architecture

#### 3.5 ricecoder-workflows (Core Orchestration)
**Responsibility**: Workflow definition and high-level orchestration

**Contents**:
- Workflow DSL parsing
- Workflow execution coordination
- State management

**Dependencies**:
- `ricecoder-domain` (core entities)

#### 3.6 ricecoder-execution (Command Execution)
**Responsibility**: Safe execution of development commands

**Contents**:
- Command validation and sanitization
- Execution environment setup
- Result processing

**Dependencies**:
- `ricecoder-security`
- System process libraries

#### 3.7 ricecoder-safety (Security & Validation)
**Responsibility**: Security constraints and input validation

**Contents**:
- Input sanitization
- Permission checking
- Security policy enforcement

**Dependencies**:
- `ricecoder-domain`

#### 3.8 ricecoder-activity-log (Event Logging)
**Responsibility**: Comprehensive activity and audit logging

**Contents**:
- Structured event logging
- Audit trail maintenance
- Performance metrics collection

**Dependencies**:
- `ricecoder-storage`

---

### Phase 3: Research Crate Decomposition

**Current**: `ricecoder-research` (monolithic - 20 modules)
**Target**: 4 focused crates
**Competitor Inspiration**: Both OpenCode and Crush use LSP extensively for enhanced analysis context

#### 3.9 ricecoder-research (Core Analysis)
**Responsibility**: High-level code analysis coordination

**Contents**:
- Analysis pipeline orchestration
- Result aggregation
- Analysis scheduling

**Dependencies**:
- `ricecoder-parsers`
- `ricecoder-patterns`

#### 3.10 ricecoder-parsers (Language Parsing)
**Responsibility**: Multi-language source code parsing

**Contents**:
- AST generation for supported languages
- Syntax tree traversal utilities
- Parser abstraction layer

**Dependencies**:
- Tree-sitter libraries
- Language-specific parser crates

#### 3.11 ricecoder-patterns (Pattern Recognition)
**Responsibility**: Code pattern detection and analysis

**Contents**:
- Anti-pattern detection
- Best practice validation
- Code smell identification

**Dependencies**:
- `ricecoder-parsers`
- `ricecoder-domain`

#### 3.12 ricecoder-cache (Caching Infrastructure)
**Responsibility**: Intelligent caching for analysis results

**Contents**:
- Cache invalidation strategies
- Memory/disk cache implementations
- Cache performance monitoring

**Dependencies**:
- `ricecoder-storage`

---

### Phase 4: New Core Crates

#### 3.13 ricecoder-domain (Core Business Logic)
**Responsibility**: Central domain entities and business rules

**Contents**:
- Core entity definitions (Project, File, AnalysisResult, Session, etc.)
- Business rule implementations
- Domain service interfaces
- Session management abstractions
- Provider ecosystem models

**Dependencies**:
- Minimal: `serde`, `thiserror`, `uuid`
**Testing**: Pure unit tests, property-based tests
**Competitor Inspiration**: Clean domain modeling from both competitors

#### 3.14 ricecoder-security (Security Infrastructure)
**Responsibility**: Security utilities and cryptographic operations

**Contents**:
- API key encryption/decryption
- Input validation utilities
- Authentication helpers
- Secure token management
- Audit logging interfaces

**Dependencies**:
- Cryptographic libraries
- `ricecoder-storage`
**Testing**: Security-focused property tests
**Competitor Inspiration**: OpenCode's enterprise security, Crush's permission systems

---

## 4. Interface Layer Design

### Terminal-First Architecture

**CLI Design** (`ricecoder-cli`):
```
ricecoder [COMMAND] [OPTIONS]

Commands:
  analyze    Analyze codebase
  generate   Generate code from specs
  refactor   Refactor existing code
  complete   Interactive completion
  config     Configuration management
  session    Session management (share, list, delete)
  mcp        MCP server management
  tui        Launch terminal UI
```

**TUI Architecture** (`ricecoder-tui`):
```
┌─────────────────────────────────────┐
│ RiceCoder v0.2.0                   │
├─────────────────────────────────────┤
│ ┌─────────┐ ┌─────────────────────┐ │
│ │ Project │ │ Code Analysis       │ │
│ │ Browser │ │ Results             │ │
│ └─────────┘ └─────────────────────┘ │
│ ┌─────────────────────────────────┐ │
│ │ AI Chat & Generation            │ │
│ └─────────────────────────────────┘ │
│ ┌─────────────────────────────────┐ │
│ │ Session: session-abc123...      │ │
│ │ Provider: anthropic/claude-3    │ │
│ └─────────────────────────────────┘ │
└─────────────────────────────────────┘
```

**API Design** (`ricecoder-api`):
```
POST /api/v1/analyze
POST /api/v1/generate
POST /api/v1/refactor
GET  /api/v1/projects
POST /api/v1/sessions          # Create session
GET  /api/v1/sessions/{id}     # Get session
POST /api/v1/sessions/{id}/share # Share session
GET  /api/v1/mcp/servers       # List MCP servers
POST /api/v1/mcp/tools/{name}  # Execute MCP tool
```

**Competitor-Inspired Features**:
- **Session Sharing**: URL-based session sharing (OpenCode approach)
- **MCP Integration**: Full Model Context Protocol support (Crush approach)
- **Provider Switching**: Runtime provider/model changes (Crush approach)
- **Multi-Session**: Concurrent session management (both competitors)

---

## 5. Testing Architecture

### Test Organization Strategy

**Unit Tests**: Located in `src/` files using `#[cfg(test)]` modules
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_business_logic() {
        // Test domain logic in isolation
    }
}
```

**Integration Tests**: Located in `tests/` directories
```rust
// tests/integration_tests.rs
#[tokio::test]
async fn test_cross_crate_functionality() {
    // Test interactions between crates
}
```

**Property-Based Tests**: Using `proptest` framework
```rust
proptest! {
    #[test]
    fn test_property(input in arb_input()) {
        // Test properties over many inputs
    }
}
```

### Testing Pyramid

```
End-to-End Tests (tests/e2e/)
    │
    ├── Integration Tests (tests/)
    │
    ├── Component Tests (tests/)
    │
    ├── Unit Tests (src/ #[cfg(test)])
    │
    └── Property Tests (src/ #[cfg(test)])
```

**Competitor Testing Insights**:
- **OpenCode**: Extensive use of test fixtures, comprehensive LSP testing
- **Crush**: Property-based testing for complex logic, SQLC-generated test helpers
- **RiceCoder**: Combine both approaches with Rust's type safety advantages

---

## 6. CI/CD and Shipping Architecture

### GitHub Actions Workflow

```yaml
name: CI/CD Pipeline

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    steps:
      - uses: actions/checkout@v3
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test --workspace
      - run: cargo build --release

  security:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - run: cargo audit
      - run: cargo outdated

  release:
    needs: [test, security]
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - uses: actions/checkout@v3
      - run: cargo build --release --target x86_64-unknown-linux-gnu
      - run: cargo build --release --target x86_64-pc-windows-gnu
      - run: cargo build --release --target x86_64-apple-darwin
      - uses: softprops/action-gh-release@v1
```

### Release Automation

**Binary Distribution**:
- GitHub Releases with pre-built binaries
- Package managers: Cargo, Homebrew, npm, Chocolatey, Scoop, Winget
- Docker images for isolated environments
- Direct binary downloads

**Update Mechanism**:
- Automatic update checking
- Self-updating binaries
- Version compatibility checking
- Background update downloads

**Competitor Distribution Strategies**:
- **OpenCode**: npm, brew, scoop, winget, direct downloads, nix support
- **Crush**: GoReleaser automation, multiple package managers, nix support
- **RiceCoder**: Leverage Cargo's built-in distribution with additional package managers

---

## 7. Performance Architecture

### Caching Strategy

**Multi-Level Caching**:
```
Memory Cache (fastest)
    │
    ├── Disk Cache (persistent)
    │
    └── Remote Cache (distributed)
```

**Cache Invalidation**:
- File modification time tracking
- Content hash-based invalidation
- TTL-based expiration
- Manual cache clearing

### Async Processing

**Task Scheduling**:
```rust
pub struct TaskScheduler {
    heavy_tasks: mpsc::Sender<HeavyTask>,
    light_tasks: mpsc::UnboundedSender<LightTask>,
}

impl TaskScheduler {
    pub async fn schedule_analysis(&self, project: Project) -> TaskHandle {
        // Schedule analysis task for background processing
    }
}
```

**Competitor Performance Insights**:
- **OpenCode**: Node.js async processing with worker threads for heavy tasks
- **Crush**: Go goroutines with channels for concurrent processing
- **RiceCoder**: Leverage Tokio's async runtime with Rust's fearless concurrency

---

## 8. Security Architecture

### Data Protection

**API Key Management**:
```rust
pub struct KeyManager {
    master_key: EncryptedKey,
    key_store: Box<dyn KeyStore>,
}

impl KeyManager {
    pub async fn encrypt_key(&self, plain_key: &str) -> Result<EncryptedKey> {
        // Encrypt sensitive API keys
    }
}
```

**Input Validation**:
```rust
pub fn validate_code_input(input: &str) -> Result<ValidatedCode> {
    // Sanitize and validate user input
    ensure_safe(input)?;
    Ok(ValidatedCode(input.to_string()))
}
```

---

## 9. Configuration Architecture

### Hierarchical Configuration

```yaml
# Global config (~/.ricecoder/config.yaml)
global:
  ai_providers:
    - name: openai
      api_key: ${OPENAI_API_KEY}
  default_provider: openai

# Project config (project/.ricecoder/config.yaml)
project:
  language: rust
  analysis:
    exclude_patterns: ["target/", "node_modules/"]
  generation:
    style: conventional

# Session config (runtime)
session:
  user_id: "user123"
  preferences:
    theme: dark
```

### Hot Reloading

```rust
pub struct ConfigManager {
    config: Arc<RwLock<Config>>,
    watcher: RecommendedWatcher,
}

impl ConfigManager {
    pub async fn reload_config(&self) -> Result<()> {
        // Hot reload configuration
        let new_config = self.load_config().await?;
        *self.config.write().await = new_config;
        Ok(())
    }
}
```

---

## 10. Error Handling Architecture

### Error Hierarchy

```rust
#[derive(Error, Debug)]
pub enum RiceCoderError {
    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),

    #[error("Application error: {0}")]
    Application(#[from] ApplicationError),

    #[error("Infrastructure error: {0}")]
    Infrastructure(#[from] InfrastructureError),

    #[error("Interface error: {0}")]
    Interface(#[from] InterfaceError),
}
```

### Error Recovery

**Automatic Recovery**:
- Retry transient failures
- Fallback to cached data
- Graceful degradation

**User-Friendly Messages**:
```rust
impl RiceCoderError {
    pub fn user_message(&self) -> String {
        match self {
            RiceCoderError::Domain(e) => format!("Configuration error: {}", e),
            RiceCoderError::Infrastructure(e) => format!("System error: {}", e),
            // ... other cases
        }
    }
}
```

---

## 11. Plugin Architecture

### Extension Points

**MCP Integration** (Primary Extension Mechanism):
```rust
pub struct MCPManager {
    servers: HashMap<String, MCPServer>,
    tools: HashMap<String, Vec<MCPTool>>,
    auth: AuthManager,
}

impl MCPManager {
    pub async fn call_tool(&self, server: &str, tool: &str, params: Value) -> Result<Value> {
        // Execute MCP tool with full protocol support
    }
}
```

**Traditional Plugin System**:
```rust
#[async_trait]
pub trait Plugin {
    async fn initialize(&self, context: &PluginContext) -> Result<()>;
    async fn execute(&self, command: &str, args: &[String]) -> Result<()>;
    fn metadata(&self) -> PluginMetadata;
}

pub struct PluginManager {
    plugins: HashMap<String, Box<dyn Plugin>>,
    registry: PluginRegistry,
}
```

### Plugin Discovery

**MCP Server Discovery**:
- stdio transport for command-line servers
- HTTP/SSE transports for web services
- OAuth authentication for enterprise MCP servers
- Tool enablement/disablement per server

**Traditional Plugin Discovery**:
- File system scanning for plugin directories
- Dynamic loading of plugin crates
- Plugin dependency resolution
- Sandboxed execution environment

**Competitor MCP Approaches**:
- **OpenCode**: Full MCP with OAuth, multiple transports, tool management
- **Crush**: Production-ready MCP with enterprise features and caching
- **RiceCoder**: Combine both approaches with Rust's safety and performance

---

## 12. Monitoring and Observability

### Metrics Collection

```rust
pub struct MetricsCollector {
    requests_total: Counter,
    response_duration: Histogram,
    error_total: Counter,
}

impl MetricsCollector {
    pub fn record_request(&self, endpoint: &str, duration: Duration, success: bool) {
        counter!("requests_total", "endpoint" => endpoint.to_string()).increment(1);
        histogram!("response_duration", "endpoint" => endpoint.to_string())
            .record(duration.as_secs_f64());

        if !success {
            counter!("errors_total", "endpoint" => endpoint.to_string()).increment(1);
        }
    }
}
```

### Logging Strategy

**Structured Logging**:
```rust
use tracing::{info, error, instrument};

#[instrument]
pub async fn analyze_project(&self, project_id: &ProjectId) -> Result<AnalysisResult> {
    info!("Starting project analysis");

    let result = self.perform_analysis(project_id).await;

    match &result {
        Ok(_) => info!("Analysis completed successfully"),
        Err(e) => error!("Analysis failed: {}", e),
    }

    result
}
```

---

## Implementation Approach

The refactoring follows a phased approach with competitor-inspired features, focusing on core functionality before UI enhancements:

### Phase 1: Foundation & Architecture (Weeks 1-2)
- Create core domain and security crates
- Implement session management and provider ecosystem
- Establish clean architecture patterns
- **Competitor Focus**: MCP integration, session sharing, provider curation

### Phase 2: Crate Decomposition (Weeks 3-5)
- Split monolithic storage, workflows, and research crates
- Create focused completion, industry, activity-log, parsers, patterns, cache crates
- Wire components with clean dependencies
- **Competitor Focus**: Crush's tool management, OpenCode's agent specialization

### Phase 3: Integration & Testing (Weeks 6-7)
- Implement comprehensive testing (unit, integration, property-based)
- Add MCP server management and tool execution
- Validate cross-crate functionality
- **Competitor Focus**: Combined testing approaches from both competitors

### Phase 4: Quality & Performance (Weeks 8-9)
- Zero warnings enforcement and security hardening
- Performance optimization (<3s startup, <500ms responses)
- Enterprise features (audit logging, access control)
- **Competitor Focus**: Production-ready features from Crush's enterprise approach

### Phase 5: Shipping Infrastructure (Weeks 10-11)
- CI/CD pipeline with multi-platform builds
- Automated releases and package distribution
- Documentation generation and publishing
- **Competitor Focus**: OpenCode's distribution breadth, Crush's automation

### Phase 6: Production Launch (Weeks 12-13)
- Final validation and monitoring setup
- User acceptance testing
- Production deployment and optimization
- **Competitor Focus**: Enterprise monitoring and support features

### UI/UX Enhancement Phase (Future - Post-Core Stability)
- Component-based architecture adoption
- Enhanced styling and theming systems
- Multi-platform desktop applications
- Advanced interaction patterns

Each phase includes validation checkpoints and rollback capabilities to ensure system stability throughout the refactoring process.

**Key Success Factors**:
- Maintain existing functionality during refactoring
- Leverage competitor insights without copying
- Focus on Rust's performance and safety advantages
- Ensure all crates work correctly before UI improvements