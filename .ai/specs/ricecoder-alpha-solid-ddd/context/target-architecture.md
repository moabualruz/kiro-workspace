# RiceCoder Refactoring Context: Target Architecture

## Overview

This document describes the target architecture for the refactored RiceCoder system. After comprehensive analysis, **34 out of 37 crates are already well-structured**. The refactoring focuses on decomposing only 3 monolithic crates while preserving the existing clean architecture of the remaining codebase.

## Architectural Principles

### 1. Single Responsibility Principle (SRP)

**Definition**: Each crate shall have one, and only one, reason to change.

**Application to RiceCoder**:
- **ricecoder-domain**: Contains business entities and rules
- **ricecoder-storage**: Handles data persistence only
- **ricecoder-parsers**: Handles code parsing only
- **ricecoder-research**: Coordinates analysis only

**Benefits**:
- Focused development teams
- Independent testing and deployment
- Reduced coupling and complexity
- Easier maintenance and evolution

### 2. Clean Architecture Layers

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

**Layer Responsibilities**:

#### Interface Layer
- **Purpose**: User interaction and external system integration
- **Crates**: `ricecoder-cli`, `ricecoder-tui`, `ricecoder-api`
- **Dependencies**: Application layer only
- **Testing**: E2E tests, integration tests

#### Application Layer
- **Purpose**: Orchestrate domain objects to fulfill user requests
- **Crates**: Application services within domain crates
- **Dependencies**: Domain layer only
- **Testing**: Integration tests with mocked infrastructure

#### Domain Layer
- **Purpose**: Core business logic and rules
- **Crates**: `ricecoder-domain`, `ricecoder-security`
- **Dependencies**: None (defines interfaces for infrastructure)
- **Testing**: Unit tests, property-based tests

#### Infrastructure Layer
- **Purpose**: External concerns (databases, APIs, file systems)
- **Crates**: `ricecoder-storage`, `ricecoder-parsers`, `ricecoder-providers`
- **Dependencies**: Implements domain interfaces
- **Testing**: Integration tests with real external systems

## Target Crate Architecture

### Assessment Summary

**Crates Already Well-Structured** (No Changes Needed):
- **Interface Layer**: `ricecoder-cli`, `ricecoder-tui`
- **Application Layer**: `ricecoder-agents`, `ricecoder-orchestration`
- **Domain Layer**: `ricecoder-config`, `ricecoder-permissions`
- **Infrastructure Layer**: `ricecoder-providers`, `ricecoder-storage` (after refactoring), `ricecoder-files`, `ricecoder-vcs`

**Crates Requiring Creation**:
- `ricecoder-domain` (new core domain crate)
- `ricecoder-security` (new security infrastructure)
- `ricecoder-cache` (extracted from research)
- `ricecoder-parsers` (extracted from research)
- `ricecoder-patterns` (extracted from research)
- `ricecoder-completion` (extracted from storage)
- `ricecoder-industry` (extracted from storage)
- `ricecoder-activity-log` (extracted from workflows)
- `ricecoder-safety` (extracted from workflows)

### Core Domain Crates

#### ricecoder-domain
**Responsibility**: Central business entities and rules

**Contents**:
```rust
pub mod entities {
    pub struct Project { /* ... */ }
    pub struct CodeFile { /* ... */ }
    pub struct AnalysisResult { /* ... */ }
}

pub mod services {
    pub trait AnalysisService {
        async fn analyze(&self, project: &Project) -> Result<AnalysisResult>;
    }
}

pub mod value_objects {
    pub struct ProjectId(String);
    pub struct FilePath(PathBuf);
}
```

**Dependencies**: Minimal (serde, thiserror, uuid)
**Testing**: Pure unit tests, property-based tests

#### ricecoder-security
**Responsibility**: Security utilities and cryptographic operations

**Contents**:
```rust
pub struct KeyManager {
    // API key encryption/decryption
}

pub fn validate_input(input: &str) -> Result<ValidatedInput> {
    // Input sanitization and validation
}
```

**Dependencies**: Cryptographic libraries
**Testing**: Security-focused property tests

### Analysis and Parsing Crates

#### ricecoder-parsers
**Responsibility**: Multi-language source code parsing

**Contents**:
```rust
pub trait Parser {
    fn parse(&self, content: &str) -> Result<AstNode>;
}

pub struct RustParser;
pub struct PythonParser;
// ... language-specific parsers
```

**Dependencies**: Tree-sitter libraries
**Testing**: Parser correctness tests, performance benchmarks

#### ricecoder-patterns
**Responsibility**: Code pattern detection and analysis

**Contents**:
```rust
pub struct PatternDetector {
    patterns: Vec<CodePattern>,
}

pub trait Pattern {
    fn detect(&self, ast: &AstNode) -> Vec<PatternMatch>;
}
```

**Dependencies**: `ricecoder-parsers`
**Testing**: Pattern matching accuracy tests

#### ricecoder-research
**Responsibility**: Analysis coordination and high-level insights

**Contents**:
```rust
pub struct ResearchCoordinator {
    parsers: Vec<Box<dyn Parser>>,
    detectors: Vec<Box<dyn PatternDetector>>,
}

impl ResearchCoordinator {
    pub async fn analyze_project(&self, project: &Project) -> Result<ResearchReport> {
        // Coordinate analysis across parsers and detectors
    }
}
```

**Dependencies**: `ricecoder-parsers`, `ricecoder-patterns`, `ricecoder-domain`
**Testing**: Integration tests, analysis accuracy tests

### Storage and Caching Crates

#### ricecoder-storage
**Responsibility**: Pure data persistence

**Contents**:
```rust
#[async_trait]
pub trait ProjectRepository {
    async fn save(&self, project: &Project) -> Result<()>;
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>>;
}

pub struct SqliteProjectRepository {
    pool: SqlitePool,
}
```

**Dependencies**: Database libraries, `ricecoder-domain`
**Testing**: Repository tests with test databases

#### ricecoder-cache
**Responsibility**: Intelligent caching infrastructure

**Contents**:
```rust
pub struct CacheManager {
    memory_cache: MemoryCache,
    disk_cache: DiskCache,
}

impl CacheManager {
    pub async fn get_or_compute<T, F>(
        &self,
        key: &CacheKey,
        compute: F
    ) -> Result<T>
    where
        F: Future<Output = Result<T>>,
        T: Serialize + DeserializeOwned,
    {
        // Intelligent caching with invalidation
    }
}
```

**Dependencies**: `ricecoder-storage`
**Testing**: Cache performance and correctness tests

### Specialized Feature Crates

#### ricecoder-completion
**Responsibility**: Intelligent code completion

**Contents**:
```rust
pub struct CompletionEngine {
    analyzers: Vec<Box<dyn CompletionAnalyzer>>,
    ranker: CompletionRanker,
}

impl CompletionEngine {
    pub async fn complete(&self, context: &CompletionContext) -> Vec<CompletionItem> {
        // Generate and rank completion suggestions
    }
}
```

**Dependencies**: `ricecoder-parsers`, `ricecoder-research`
**Testing**: Completion accuracy and performance tests

#### ricecoder-generation
**Responsibility**: AI-powered code generation

**Contents**:
```rust
pub struct CodeGenerator {
    providers: Vec<Box<dyn AiProvider>>,
    templates: TemplateEngine,
}

impl CodeGenerator {
    pub async fn generate(&self, spec: &GenerationSpec) -> Result<GeneratedCode> {
        // Generate code using AI and templates
    }
}
```

**Dependencies**: `ricecoder-providers`, `ricecoder-domain`
**Testing**: Generation quality and safety tests

#### ricecoder-activity-log
**Responsibility**: Structured event logging and audit trails

**Contents**:
```rust
pub struct ActivityLogger {
    storage: Box<dyn ActivityStorage>,
    formatter: LogFormatter,
}

impl ActivityLogger {
    pub async fn log_event(&self, event: ActivityEvent) -> Result<()> {
        // Structured logging with audit capabilities
    }
}
```

**Dependencies**: `ricecoder-storage`
**Testing**: Logging performance and integrity tests

## Interface Layer Architecture

### CLI Architecture (`ricecoder-cli`)

**Command Structure**:
```
ricecoder [GLOBAL_FLAGS] <command> [COMMAND_FLAGS] [args...]

Global Flags:
    --verbose, -v        Enable verbose output
    --quiet, -q          Minimize output
    --dry-run            Preview changes without applying
    --config <file>      Custom config file

Commands:
    analyze <project>    Analyze project structure and code
    generate <spec>      Generate code from specification
    refactor <target>    Refactor code with AI assistance
    complete <context>   Interactive completion mode
    config <action>      Configuration management
    tui                  Launch terminal UI
```

**Implementation**:
```rust
#[derive(Parser)]
#[command(name = "rice")]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Analyze(AnalyzeArgs),
    Generate(GenerateArgs),
    // ... other commands
}
```

### TUI Architecture (`ricecoder-tui`)

**Component Hierarchy**:
```
App (main coordinator)
├── ProjectBrowser (file/project navigation)
├── CodeEditor (code editing with AI assistance)
├── ChatPanel (AI conversation)
├── StatusBar (command status and progress)
├── CommandPalette (command execution)
└── HelpPanel (contextual help)
```

**State Management**:
```rust
pub struct AppState {
    current_project: Option<Project>,
    active_editor: Option<EditorState>,
    chat_history: Vec<ChatMessage>,
    command_history: Vec<CommandResult>,
}

impl AppState {
    pub fn update(&mut self, message: AppMessage) -> Vec<Command> {
        // Elm-style update function
    }
}
```

### API Architecture (`ricecoder-api`)

**REST Endpoints**:
```
POST   /api/v1/projects              # Create project
GET    /api/v1/projects/{id}         # Get project
POST   /api/v1/projects/{id}/analyze # Analyze project
POST   /api/v1/generate              # Generate code
GET    /api/v1/completions          # Get completions
WS     /api/v1/events               # Real-time events
```

**Implementation**:
```rust
use axum::{Router, routing::{get, post}};

pub fn create_router() -> Router {
    Router::new()
        .route("/projects", post(create_project))
        .route("/projects/:id", get(get_project))
        .route("/projects/:id/analyze", post(analyze_project))
        // ... other routes
}
```

## Testing Architecture

### Test Organization Strategy

**Unit Tests**: Co-located with production code
```rust
// src/analysis.rs
pub struct CodeAnalyzer { /* ... */ }

// src/analysis.rs (continued)
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn test_analysis() {
        // Unit test
    }

    proptest! {
        #[test]
        fn test_analysis_properties(input in arb_code_input()) {
            // Property-based test
        }
    }
}
```

**Integration Tests**: In `tests/` directory
```rust
// tests/integration_tests.rs
#[tokio::test]
async fn test_full_analysis_workflow() {
    // Test complete analysis pipeline
}
```

**End-to-End Tests**: In `tests/` directory
```rust
// tests/e2e_tests.rs
#[tokio::test]
async fn test_cli_analyze_command() {
    // Test complete CLI workflow
}
```

### Testing Pyramid

```
E2E Tests (tests/e2e/)
├── Integration Tests (tests/)
├── Component Tests (tests/)
├── Unit Tests (src/ #[cfg(test)])
└── Property Tests (src/ #[cfg(test)])
```

## Dependency Management

### Clean Dependency Flow

**Allowed Dependencies**:
- Interface → Application → Domain → Infrastructure
- Infrastructure → Domain (implements interfaces)
- Testing crates can depend on any layer

**Forbidden Dependencies**:
- Domain → Infrastructure (except interface definitions)
- Infrastructure → Interface
- Circular dependencies between crates

### Dependency Injection

**Service Locator Pattern**:
```rust
pub struct ServiceContainer {
    analyzers: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl ServiceContainer {
    pub fn register<T: 'static + Send + Sync>(&mut self, service: T) {
        self.analyzers.insert(TypeId::of::<T>(), Box::new(service));
    }

    pub fn get<T: 'static>(&self) -> &T {
        self.analyzers.get(&TypeId::of::<T>())
            .and_then(|s| s.downcast_ref::<T>())
            .expect("Service not registered")
    }
}
```

## Performance Architecture

### Caching Strategy

**Multi-Level Caching**:
1. **Memory Cache**: Fast, limited size, LRU eviction
2. **Disk Cache**: Persistent, larger capacity, file-based
3. **Remote Cache**: Distributed, shared across team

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
    pub async fn schedule_analysis(&self, analysis: AnalysisTask) -> TaskHandle {
        // Schedule analysis task for background processing
    }
}
```

## Security Architecture

### Data Protection

**API Key Management**:
```rust
pub struct KeyManager {
    master_key: EncryptedKey,
    key_store: Box<dyn KeyStore>,
}

impl KeyManager {
    pub async fn encrypt_key(&self, plain_key: &str) -> Result<EncryptedKey> {
        // Secure key encryption
    }
}
```

**Input Validation**:
```rust
pub fn validate_code_input(input: &str) -> Result<ValidatedCode> {
    ensure_length(input)?;
    ensure_safe_patterns(input)?;
    Ok(ValidatedCode(input.to_string()))
}
```

## Deployment Architecture

### Containerization

**Docker Configuration**:
```dockerfile
FROM rust:1.75-slim as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates
COPY --from=builder /app/target/release/ricecoder-cli /usr/local/bin/rice
CMD ["rice"]
```

### Cross-Platform Distribution

**Binary Distribution**:
- GitHub Releases with platform-specific binaries
- Package managers (Cargo, Homebrew, npm, Chocolatey)
- Docker images for isolated environments

**Update Mechanism**:
- Automatic version checking
- Self-updating binaries
- Rollback capabilities

## Monitoring and Observability

### Metrics Collection

```rust
use metrics::{counter, histogram};

pub struct MetricsCollector {
    analysis_requests: Counter,
    analysis_duration: Histogram,
}

impl MetricsCollector {
    pub fn record_analysis(&self, duration: Duration, success: bool) {
        counter!("analysis_requests_total", "result" => if success { "success" } else { "error" }).increment(1);
        histogram!("analysis_duration_seconds").record(duration.as_secs_f64());
    }
}
```

### Structured Logging

```rust
use tracing::{info, error, instrument};

#[instrument(skip(project))]
pub async fn analyze_project(project: &Project) -> Result<AnalysisResult> {
    info!("Starting project analysis");

    let result = self.perform_analysis(project).await;

    match &result {
        Ok(_) => info!("Analysis completed successfully"),
        Err(e) => error!("Analysis failed: {}", e),
    }

    result
}
```

## Migration Strategy

### Incremental Adoption

1. **Create new crates** alongside existing ones
2. **Implement feature flags** for old/new functionality
3. **Gradually migrate** functionality to new crates
4. **Remove old crates** once migration is complete

### Compatibility Maintenance

- **API compatibility** during transition
- **Configuration migration** paths
- **Data migration** between storage formats
- **Rollback capabilities** for each phase

## Success Metrics

### Architectural Metrics
- **Crate Coupling**: Low afferent/efferent coupling
- **Test Coverage**: >80% for all crates
- **Build Time**: <5 minutes for incremental builds
- **Binary Size**: <50MB for release builds

### Quality Metrics
- **Zero Warnings**: No compiler warnings in release
- **Memory Safety**: No unsafe code blocks
- **Performance**: Meet all performance requirements
- **Security**: Pass security audit

### Shipping Metrics
- **CI/CD**: Automated testing and releases
- **Platforms**: Support Windows, macOS, Linux
- **Documentation**: Complete API and user docs
- **Updates**: Automatic update mechanism

This target architecture provides a solid foundation for RiceCoder's future evolution while ensuring maintainability, testability, and production readiness.