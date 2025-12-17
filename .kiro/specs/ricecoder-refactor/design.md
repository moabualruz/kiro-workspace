# RiceCoder Refactoring and Shipping Design

## Overview

This design document specifies the architectural refactoring of RiceCoder to achieve single responsibility principle compliance, clean architecture implementation, and production-ready shipping capabilities. The refactoring transforms the current 37-crate workspace from an organically grown codebase into a maintainable, testable, and shippable system.

**Competitor Analysis Integration**:
- **OpenCode**: Multi-platform approach (CLI + Desktop + Web), 75+ providers, LSP-first architecture, session sharing, Tauri desktop
- **Crush**: Glamorous TUI with Bubbletea, production MCP support, sophisticated session management, Catwalk provider curation
- **RiceCoder Strategy**: Leverage Rust's performance/safety advantages while adopting best practices from both (MCP from Crush, session sharing from OpenCode, provider curation from both)

**Design Priorities**:
1. **HIGH**: Core functionality and architecture (crates, MCP, providers, sessions)
2. **MEDIUM**: Testing, security, and shipping infrastructure
3. **LOW**: UI/UX enhancements (deferred until core functionality is stable)

**Key Design Decisions**:
- **Architecture**: Clean Architecture with strict domain/application/infrastructure separation
- **Crate Structure**: 46 crates total, single responsibility principle, focused dependencies
- **MCP Integration**: Production-ready with multiple transports, enterprise security, tool management
- **Session Management**: URL-based sharing, multi-session concurrency, encrypted persistence
- **Provider Ecosystem**: Curated with quality scoring, auto-updates, cost optimization
- **Security**: AES-256-GCM encryption, audit logging, RBAC, compliance (SOC 2, GDPR, HIPAA)
- **Performance**: <3s startup, <500ms responses, <300MB memory, Aider benchmark compliance
- **Testing**: >80% coverage, unit/integration/property-based/E2E/performance/security tests
- **CI/CD**: GitHub Actions, multi-platform, automated releases, security scanning

**Implementation References**: See `context/feature-translation-mapping.md` for detailed code translation guides from OpenCode and Crush competitors.

---

## Data Models

### Core Entity Definitions

#### Project
```rust
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub path: PathBuf,
    pub language: Language,
    pub config: ProjectConfig,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: HashMap<String, Value>,
}
```

#### File
```rust
pub struct File {
    pub id: FileId,
    pub project_id: ProjectId,
    pub path: PathBuf,
    pub language: Language,
    pub content: String,
    pub hash: String,  // Content hash for change detection
    pub size: u64,
    pub modified_at: DateTime<Utc>,
    pub analysis_results: Vec<AnalysisResult>,
}
```

#### AnalysisResult
```rust
pub struct AnalysisResult {
    pub id: AnalysisResultId,
    pub file_id: FileId,
    pub analysis_type: AnalysisType,
    pub result: AnalysisData,
    pub confidence: f64,
    pub created_at: DateTime<Utc>,
    pub metadata: HashMap<String, Value>,
}

pub enum AnalysisType {
    Syntax,
    Semantic,
    Pattern,
    Security,
    Performance,
}
```

#### Session
```rust
pub struct Session {
    pub id: SessionId,
    pub user_id: UserId,
    pub name: String,
    pub project_id: Option<ProjectId>,
    pub provider_id: ProviderId,
    pub state: SessionState,
    pub context: SessionContext,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub metadata: HashMap<String, Value>,
}

pub enum SessionState {
    Active,
    Paused,
    Completed,
    Failed,
}
```

#### Provider
```rust
pub struct Provider {
    pub id: ProviderId,
    pub name: String,
    pub provider_type: ProviderType,
    pub config: ProviderConfig,
    pub capabilities: Vec<Capability>,
    pub quality_score: f64,
    pub reliability_score: f64,
    pub cost_per_token: f64,
    pub status: ProviderStatus,
    pub metadata: HashMap<String, Value>,
}

pub enum ProviderType {
    OpenAI,
    Anthropic,
    Google,
    Local,
    Custom,
}
```

#### MCP Tool
```rust
pub struct MCPTool {
    pub id: MCPToolId,
    pub server_id: MCPServerId,
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub output_schema: Value,
    pub capabilities: Vec<ToolCapability>,
    pub enabled: bool,
    pub permission_level: PermissionLevel,
    pub metadata: HashMap<String, Value>,
}

pub enum ToolCapability {
    Read,
    Write,
    Execute,
    Search,
}
```

#### User
```rust
pub struct User {
    pub id: UserId,
    pub username: String,
    pub email: String,
    pub preferences: UserPreferences,
    pub permissions: Vec<Permission>,
    pub created_at: DateTime<Utc>,
    pub last_login: DateTime<Utc>,
    pub metadata: HashMap<String, Value>,
}
```

#### Configuration
```rust
pub struct Configuration {
    pub global: GlobalConfig,
    pub project: Option<ProjectConfig>,
    pub session: Option<SessionConfig>,
    pub providers: Vec<ProviderConfig>,
    pub mcp_servers: Vec<MCPServerConfig>,
    pub security: SecurityConfig,
    pub metadata: HashMap<String, Value>,
}

pub struct GlobalConfig {
    pub default_provider: ProviderId,
    pub theme: Theme,
    pub logging_level: LogLevel,
    pub cache_settings: CacheSettings,
    pub security_settings: SecuritySettings,
}
```

---

## 1. Current Architecture Assessment

### Existing Structure Analysis

**Current Crates (46 total)**:
- **New Focused Crates**: `ricecoder-domain`, `ricecoder-security`, `ricecoder-parsers`, `ricecoder-patterns`, `ricecoder-cache`, `ricecoder-completion`, `ricecoder-industry`, `ricecoder-activity-log`, `ricecoder-safety` (9 new crates)
- **Refactored Crates**: `ricecoder-storage`, `ricecoder-workflows`, `ricecoder-research` (decomposed from monolithic)
- **Well-Focused Crates**: 34 crates with clear single responsibilities (original well-structured crates)
- **Single Responsibility**: All 46 crates now follow SRP with documented responsibilities

**Issues Resolved**:
1. `ricecoder-storage`: Decomposed into storage + completion + industry + activity-log
2. `ricecoder-workflows`: Decomposed into workflows + execution + safety
3. `ricecoder-research`: Decomposed into research + parsers + patterns + cache
4. Test files in `src/` directories: Migrated to proper test organization
5. Complex inter-crate dependencies: Now follow clean architecture principles
6. Missing shipping infrastructure: CI/CD pipeline being implemented

**Strengths Identified**:
- 46 crates now follow single responsibility principle
- Comprehensive test coverage being reorganized and expanded
- Clean architecture implementation with proper layering
- Strong foundation with Rust's performance and safety advantages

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
- **Dependency Inversion**: All layers depend on abstractions in inner layers (traits in domain, implementations in infrastructure)
- **Single Responsibility**: Each crate has one primary concern (documented in README.md)
- **Testability**: Domain logic testable in isolation without infrastructure (pure functions, dependency injection)
- **Pluggability**: Infrastructure easily replaceable (feature flags, service registration)
- **MCP Integration**: Production-ready Model Context Protocol with enterprise features
- **Session Management**: Multi-session support with URL sharing, persistence, and concurrency
- **Provider Ecosystem**: Curated AI provider management with quality scoring and optimization

### Dependency Injection Container Design

The DI container implements a service locator pattern adapted for Rust's compile-time guarantees and zero-cost abstractions:

**Core Components**:
- **DIContainer**: Thread-safe service registry using `RwLock<HashMap<TypeId, ServiceDescriptor>>`
- **ServiceDescriptor**: Contains factory function, lifetime management, and cached instances
- **Service Lifetimes**: Singleton (shared instance), Transient (new instance per resolution)
- **Feature-Gated Registration**: Optional service registration based on compile-time features
- **Service Resolution**: Compile-time guarantees through trait bounds (`Arc<dyn Trait>` patterns)
- **Dependency Validation**: Cycle detection and resolution order validation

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

**Macro-Based Registration**: Convenient macros for registering multiple services:
```rust
register_services!(container, {
    ricecoder_domain::ProjectService,
    ricecoder_security::EncryptionService,
    ricecoder_mcp::MCPManager,
});
```

---



## 3. Crate Refactoring Plan

### Phase 1: Storage Crate Decomposition (Completed)

**Current**: `ricecoder-storage` (refactored - focused on data persistence)
**Target**: 4 focused crates (implemented)
**Competitor Inspiration**: Crush's embedded SQLite approach, OpenCode's configuration hierarchy

#### 3.1 ricecoder-storage (Data Persistence)
**Responsibility**: Pure data persistence and storage abstractions

**Contents**:
- `src/config/` - Configuration storage with encryption
- `src/project/` - Project metadata storage
- `src/session/` - Session persistence with sharing support
- `src/cache/` - Generic caching interfaces
- Core storage abstractions and repository patterns

**Dependencies**:
- `serde`, `tokio`, `thiserror`
- Storage backends: `rusqlite`, `sqlx`, `redis`
- Security: `aes-gcm` for encryption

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
    async fn share_session(&self, id: &SessionId, access_control: &AccessControl) -> Result<ShareUrl>;
}
```

**Competitor Inspiration**: Crush's embedded SQLite with SQLC-generated queries for type safety, OpenCode's session sharing

#### 3.2 ricecoder-completion (Code Completion)
**Responsibility**: Intelligent code completion logic

**Contents**:
- Language-specific completion engines
- Context-aware suggestion ranking with ML optimization
- Completion caching and performance optimization
- LSP integration for enhanced completions
- Multi-provider completion aggregation

**Dependencies**:
- `ricecoder-parsers` (for AST analysis)
- `ricecoder-storage` (for caching)
- `ricecoder-lsp` (for LSP-enhanced completions)
- `ricecoder-providers` (for AI-powered suggestions)

**Competitor Inspiration**: OpenCode's LSP-first approach with automatic language server loading, Crush's multi-provider aggregation

#### 3.3 ricecoder-industry (Tool Integrations)
**Responsibility**: Integration with external development tools

**Contents**:
- GitHub, GitLab, Jira integrations with audit logging
- CI/CD pipeline connections and webhook handling
- IDE plugin communications and extension APIs
- OAuth authentication flows with enterprise support

**Dependencies**:
- HTTP clients, OAuth libraries (`oauth2`, `reqwest`)
- `ricecoder-storage` (for credentials)
- `ricecoder-security` (for secure token management)
- `ricecoder-activity-log` (for audit trails)

**Competitor Inspiration**: OpenCode's enterprise integrations and Crush's tool management patterns

#### 3.4 ricecoder-activity-log (Audit Logging)
**Responsibility**: Comprehensive activity logging and audit trails

**Contents**:
- Structured event logging with privacy preservation
- Audit trail maintenance for compliance
- Performance metrics collection and reporting
- Session activity tracking and analytics

**Dependencies**:
- `ricecoder-storage` (for log persistence)
- `ricecoder-security` (for encryption and access control)
- `tracing` ecosystem for structured logging

**Competitor Inspiration**: Enterprise audit logging patterns from both competitors

---

### Phase 2: Workflows Crate Decomposition (Completed)

**Current**: `ricecoder-workflows` (refactored - focused orchestration)
**Target**: 4 focused crates (implemented)
**Competitor Inspiration**: OpenCode's agent specialization (Build/Plan agents), Crush's session-based architecture

#### 3.5 ricecoder-workflows (Core Orchestration)
**Responsibility**: Workflow definition and high-level orchestration

**Contents**:
- Workflow DSL parsing with session integration
- Workflow execution coordination and state management
- MCP tool integration in workflow steps

**Dependencies**:
- `ricecoder-domain` (core entities)
- `ricecoder-mcp` (tool execution)
- `ricecoder-sessions` (context management)

#### 3.6 ricecoder-execution (Command Execution)
**Responsibility**: Safe execution of development commands

**Contents**:
- Command validation and sanitization with security checks
- Execution environment setup with resource limits
- Result processing and error handling
- Audit logging for command execution

**Dependencies**:
- `ricecoder-security` (validation and access control)
- `ricecoder-activity-log` (audit trails)
- System process libraries (`tokio::process`)

#### 3.7 ricecoder-safety (Security & Validation)
**Responsibility**: Security constraints and input validation

**Contents**:
- Input sanitization with configurable rules
- Permission checking and access control
- Security policy enforcement and risk scoring
- Enterprise compliance validation

**Dependencies**:
- `ricecoder-domain` (business rules)
- `ricecoder-security` (cryptographic validation)

#### 3.8 ricecoder-activity-log (Event Logging)
**Responsibility**: Comprehensive activity and audit logging

**Contents**:
- Structured event logging
- Audit trail maintenance
- Performance metrics collection

**Dependencies**:
- `ricecoder-storage`

---

### Phase 3: Research Crate Decomposition (Completed)

**Current**: `ricecoder-research` (refactored - focused analysis coordination)
**Target**: 4 focused crates (implemented)
**Competitor Inspiration**: Both OpenCode and Crush use LSP extensively for enhanced analysis context

#### 3.9 ricecoder-research (Core Analysis)
**Responsibility**: High-level code analysis coordination

**Contents**:
- Analysis pipeline orchestration with MCP integration
- Result aggregation and session-aware analysis
- Analysis scheduling and performance optimization

**Dependencies**:
- `ricecoder-parsers` (language parsing)
- `ricecoder-patterns` (pattern detection)
- `ricecoder-mcp` (enhanced analysis tools)

#### 3.10 ricecoder-parsers (Language Parsing)
**Responsibility**: Multi-language source code parsing

**Contents**:
- AST generation for supported languages (Rust, Python, TypeScript, Go)
- Syntax tree traversal utilities with LSP integration
- Parser abstraction layer with performance optimizations
- Language-specific analyzers and metadata extraction

**Dependencies**:
- Tree-sitter libraries (`tree-sitter`, `tree-sitter-rust`, etc.)
- Language-specific parser crates
- `ricecoder-lsp` (enhanced parsing context)

#### 3.11 ricecoder-patterns (Pattern Recognition)
**Responsibility**: Code pattern detection and analysis

**Contents**:
- Anti-pattern detection with configurable rule sets
- Best practice validation and code smell identification
- Pattern matching performance optimization
- LSP-enhanced pattern analysis

**Dependencies**:
- `ricecoder-parsers` (AST access)
- `ricecoder-lsp` (enhanced context)
- `ricecoder-domain`

#### 3.12 ricecoder-cache (Caching Infrastructure)
**Responsibility**: Intelligent caching for analysis results

**Contents**:
- Multi-level cache invalidation strategies (content-based, TTL, manual)
- Memory/disk/remote cache implementations
- Cache performance monitoring and optimization
- MCP tool result caching

**Dependencies**:
- `ricecoder-storage` (persistent cache storage)
- `ricecoder-mcp` (tool result caching)

---

### Phase 4: New Core Crates (Implemented)

#### 3.13 ricecoder-domain (Core Business Logic)
**Responsibility**: Central domain entities and business rules

**Contents**:
- Core entity definitions (Project, File, AnalysisResult, Session, Provider, MCP Tool)
- Business rule implementations with validation
- Domain service interfaces for sessions and providers
- Audit event definitions and compliance rules
- Session sharing and multi-session abstractions

**Dependencies**:
- Minimal: `serde`, `thiserror`, `uuid`, `chrono`
**Testing**: Pure unit tests, property-based tests, domain logic validation
**Competitor Inspiration**: Clean domain modeling from both competitors with enterprise audit features

#### 3.14 ricecoder-security (Security Infrastructure)
**Responsibility**: Security utilities and cryptographic operations

**Contents**:
- API key encryption/decryption with AES-256-GCM
- Input validation utilities and sanitization
- Authentication helpers and OAuth flows
- Secure token management with rotation
- Audit logging interfaces and compliance reporting
- RBAC and access control policies

**Dependencies**:
- Cryptographic libraries (`aes-gcm`, `argon2`, `base64`)
- `ricecoder-storage` (encrypted persistence)
- `ricecoder-activity-log` (audit trails)
**Testing**: Security-focused property tests, penetration testing simulation
**Competitor Inspiration**: OpenCode's enterprise security, Crush's permission systems, SOC 2 compliance patterns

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

### MCP Testing Architecture

**Hexagonal Testing Pattern**:
```
MCP Domain Tests (Unit)
    │
    ├── MCP Port Tests (Contract)
    │
    ├── MCP Adapter Tests (Integration)
    │
    └── MCP Protocol Tests (E2E)
```

**MCP-Specific Testing Components**:
- **Domain Layer Testing**: Pure protocol logic, tool definitions, server models
- **Port Testing**: Use case interfaces, repository contracts, service boundaries  
- **Adapter Testing**: Transport implementations (stdio/HTTP/SSE), OAuth handlers, audit loggers
- **Enterprise Security Testing**: RBAC validation, audit trail verification, compliance checks

**Mocking Strategy for MCP**:
```rust
// Transport layer mocking
mock! {
    pub MCPTransport {
        async fn send(&self, message: MCPMessage) -> Result<MCPResponse>;
        async fn receive(&self) -> Result<MCPMessage>;
    }
}

// OAuth simulation
pub struct MockOAuthProvider {
    pub valid_tokens: HashSet<String>,
    pub audit_log: Arc<Mutex<Vec<AuditEvent>>>,
}
```

**Coverage Optimization**:
- Protocol parsing: 100% coverage target
- Error handling: 95% coverage target  
- Security validation: 100% coverage target
- Transport layers: 90% coverage target
- Enterprise features: 95% coverage target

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

### Phase 7: MCP Integration Completion (1 week)
- Complete MCP server integration into core architecture
- Implement MCP tool execution with enterprise security
- Add MCP protocol validation and error handling
- Wire MCP into CLI and TUI interfaces with controls
- Validate MCP functionality across all interfaces

### Phase 8: Interface Enhancements (1 week)
- Enhance session management in CLI and TUI
- Implement provider management interfaces
- Add multi-session support and controls
- Create provider switching and monitoring UI
- Validate interface functionality and user experience

### Phase 9: Enterprise Features Implementation (2 weeks)
- Implement enterprise session sharing controls
- Add provider governance and compliance features
- Validate enterprise security and audit logging
- Test enterprise integration scenarios
- Ensure compliance with SOC 2, GDPR, HIPAA requirements

### Phase 10: Quality Assurance and Launch (2 weeks)
- Enforce zero warnings policy across all crates
- Perform final security and penetration testing
- Complete accessibility and usability validation
- Conduct final performance and scalability testing
- Prepare production release and documentation