# RiceCoder Alpha — DDD/SOLID/SRP/DI Design

**Version**: 1.0.0  
**Status**: Final Draft  
**Last Updated**: 2025-12-24

---

## Document Purpose

This document provides comprehensive design decisions for RiceCoder Alpha, mapping each design to specific requirements and detailed specifications. All designs enforce Domain-Driven Design (DDD), SOLID principles (emphasizing SRP), and comprehensive Dependency Injection.

**Navigation**: [Requirements](requirements.md) | [Spec Index](spec.md) | [Tasks](tasks.md)

---

## Table of Contents

1. [Architectural Foundation Design](#architectural-foundation-design)
   - [REQ-ARCH-001: DDD Layer Architecture](#req-arch-001-ddd-layer-architecture)
   - [REQ-ARCH-002: SOLID Compliance](#req-arch-002-solid-compliance)
   - [REQ-ARCH-003: Dependency Injection](#req-arch-003-dependency-injection)
2. [Domain Layer Design](#domain-layer-design)
   - [REQ-DOMAIN-001: Project Aggregate](#req-domain-001-project-aggregate)
   - [REQ-DOMAIN-002: Session Aggregate](#req-domain-002-session-aggregate)
   - [REQ-DOMAIN-003: Specification Aggregate](#req-domain-003-specification-aggregate)
3. [Application Layer Design](#application-layer-design)
   - [REQ-APP-010: ProjectService](#req-app-010-projectservice)
   - [REQ-APP-020: SessionService](#req-app-020-sessionservice)
   - [REQ-APP-030: SpecService](#req-app-030-specservice)
4. [Infrastructure Layer Design](#infrastructure-layer-design)
   - [REQ-INFRA-001: SurrealDB Repositories](#req-infra-001-surrealdb-repositories)
   - [REQ-INFRA-002: AI Provider Implementations](#req-infra-002-ai-provider-implementations)
5. [Testing Strategy Design](#testing-strategy-design)
   - [REQ-TEST-001: Testability Architecture](#req-test-001-testability-architecture)
   - [REQ-TEST-002: Property-Based Testing](#req-test-002-property-based-testing)
6. [Rollout Phase Design](#rollout-phase-design)

---

## Architectural Foundation Design

### REQ-ARCH-001: DDD Layer Architecture

> **Requirement**: [requirements.md#REQ-ARCH-001](requirements.md#requirement-ar1-ddd-layer-architecture)  
> **Detailed Spec**: [spec-01-architectural-foundation.md Lines 28-131](spec-01-architectural-foundation.md#design)

**Design Decision**: Implement strict 4-layer DDD architecture with compile-time enforcement via Cargo workspace.

#### Layer Structure

```
┌─────────────────────────────────────────────────────────────────────────┐
│                        PRESENTATION LAYER                                │
│  ┌─────────────┬─────────────┬─────────────┬─────────────┐             │
│  │ CLI         │ TUI         │ API (Future)│ MCP Server  │             │
│  │ ricecoder-  │ ricecoder-  │ ricecoder-  │ (ricegrep)  │             │
│  │ cli         │ tui         │ api         │             │             │
│  └─────────────┴─────────────┴─────────────┴─────────────┘             │
│                              ↓ depends on ↓                              │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                         APPLICATION LAYER                                │
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                     Application Services                             ││
│  │  ┌────────────┬────────────┬────────────┬────────────┐             ││
│  │  │ Project    │ Session    │ Spec       │ Code       │             ││
│  │  │ Service    │ Service    │ Service    │ Service    │             ││
│  │  └────────────┴────────────┴────────────┴────────────┘             ││
│  └─────────────────────────────────────────────────────────────────────┘│
│                              ↓ depends on ↓                              │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                           DOMAIN LAYER                                   │
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │  Aggregates | Domain Services | Repository Interfaces | Events      ││
│  └─────────────────────────────────────────────────────────────────────┘│
│                              ↑ implements ↑                              │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                       INFRASTRUCTURE LAYER                               │
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │  Repositories | Providers | File System | Cache | External APIs     ││
│  └─────────────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────────────┘
```

#### Workspace Structure

```toml
# Cargo.toml (workspace root)
[workspace]
members = [
    # Domain Layer (NO dependencies on other layers)
    "crates/ricecoder-domain",
    
    # Application Layer (domain only)
    "crates/ricecoder-application",
    
    # Infrastructure Layer (implements domain interfaces)
    "crates/ricecoder-persistence",
    "crates/ricecoder-providers",
    "crates/ricecoder-files",
    "crates/ricecoder-cache",
    
    # Presentation Layer (application only)
    "crates/ricecoder-cli",
    "crates/ricecoder-tui",
]
```

#### Compile-Time Enforcement

**Domain Crate** (NO infrastructure):
```toml
# crates/ricecoder-domain/Cargo.toml
[dependencies]
serde = { workspace = true }
thiserror = { workspace = true }
uuid = { workspace = true }
# ONLY value-object dependencies, NO infrastructure
```

**Application Crate** (domain only):
```toml
# crates/ricecoder-application/Cargo.toml
[dependencies]
ricecoder-domain = { path = "../ricecoder-domain" }
# NO infrastructure dependencies allowed
```

**Infrastructure Crate** (implements domain):
```toml
# crates/ricecoder-persistence/Cargo.toml
[dependencies]
ricecoder-domain = { path = "../ricecoder-domain" }
surrealdb = { workspace = true }
```

#### Validation

- **AC-ARCH-001.7**: Cargo build fails if layer violations introduced
- **AC-ARCH-001.8**: CI/CD runs `cargo tree` to verify dependency graph
- **AC-ARCH-001.9**: Pre-commit hook checks layer boundary compliance

**Rationale**: Compile-time enforcement prevents accidental layer violations, ensuring domain remains pure business logic.

---

### REQ-ARCH-002: SOLID Compliance

> **Requirement**: [requirements.md#REQ-ARCH-002.SRP](requirements.md#requirement-ar2-solid-compliance---single-responsibility-principle)  
> **Detailed Spec**: [spec-01-architectural-foundation.md Lines 173-368](spec-01-architectural-foundation.md#design)

**Design Decision**: Enforce all SOLID principles through code structure, type system, and automated tooling.

#### Single Responsibility Principle (SRP)

**One Reason to Change per Component**:

```rust
// GOOD: Single responsibility - Project aggregate
// crates/ricecoder-domain/src/aggregates/project.rs (max 500 lines)
pub struct Project {
    id: ProjectId,
    name: ProjectName,
    path: ProjectPath,
    metadata: ProjectMetadata,
}

impl Project {
    // ONLY project creation logic
    pub fn create(name: ProjectName, path: ProjectPath) -> Result<Self, DomainError> {
        // Validation delegated to value objects
    }
    
    // ONLY renaming logic
    pub fn rename(&mut self, new_name: ProjectName) -> Result<(), DomainError> {
        // Business rule: Name must be different
    }
}

// GOOD: Single responsibility - Analysis service
// crates/ricecoder-domain/src/services/analysis_service.rs
pub trait AnalysisService {
    async fn analyze(&self, project: &Project) -> Result<AnalysisResult, DomainError>;
}
```

**Enforcement Metrics**:
- Max 500 lines per file
- Max 10 public functions per module
- Max 10 cyclomatic complexity per function

#### Open/Closed Principle (OCP)

**Extension via Trait Implementation**:

```rust
// Base trait (closed for modification)
pub trait AiProvider: Send + Sync {
    async fn complete(&self, request: CompletionRequest) 
        -> Result<CompletionResponse, ProviderError>;
}

// Extension via implementation (open for extension)
pub struct OpenAIProvider { /* ... */ }
pub struct ClaudeProvider { /* ... */ }
pub struct GeminiProvider { /* ... */ }

// Decorator pattern for composable behavior
pub struct RetryProvider<T: AiProvider> {
    inner: T,
    max_retries: u32,
}

impl<T: AiProvider> AiProvider for RetryProvider<T> {
    async fn complete(&self, request: CompletionRequest) 
        -> Result<CompletionResponse, ProviderError> {
        // Retry logic without modifying base provider
    }
}
```

#### Liskov Substitution Principle (LSP)

**Contract Enforcement via Property Tests**:

```rust
#[async_trait]
pub trait ProjectRepository {
    /// Postcondition: find_by_id(project.id()) == Some(project) after save
    async fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    
    /// Returns None if not found, never Err for missing project
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError>;
}

// Property-based test enforcing LSP
#[cfg(test)]
proptest! {
    #[test]
    fn test_save_find_roundtrip(project: Project) {
        // For ALL implementations of ProjectRepository
        let repo = create_test_repository();
        repo.save(&project).await.unwrap();
        let found = repo.find_by_id(project.id()).await.unwrap();
        prop_assert_eq!(Some(project), found);
    }
}
```

#### Interface Segregation Principle (ISP)

**Role-Based, Minimal Interfaces**:

```rust
// GOOD: Segregated interfaces (5 methods max each)
pub trait ProjectCreator {
    fn create(&self, name: ProjectName, path: ProjectPath) -> Result<Project, DomainError>;
}

pub trait ProjectPersistence {
    async fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    async fn find(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError>;
}

pub trait ProjectAnalyzer {
    async fn analyze(&self, project: &Project) -> Result<AnalysisResult, DomainError>;
}

// Client depends only on what it needs
pub struct AnalyzeProjectUseCase<A: ProjectAnalyzer, P: ProjectPersistence> {
    analyzer: A,
    persistence: P,
}
```

#### Dependency Inversion Principle (DIP)

**All Dependencies via Abstractions**:

```rust
// Application service depends on trait, NOT concrete implementation
pub struct ProjectService {
    repository: Arc<dyn ProjectRepository>,      // Abstraction
    validation: Arc<dyn ValidationService>,       // Abstraction
    analyzer: Arc<dyn AnalysisService>,          // Abstraction
}

// Infrastructure provides concrete implementations
pub struct SurrealProjectRepository { /* ... */ }
impl ProjectRepository for SurrealProjectRepository { /* ... */ }

// DI container wires everything together
container.register_singleton(
    Arc::new(SurrealProjectRepository::new(db)) as Arc<dyn ProjectRepository>
);
```

#### Automated Enforcement

```toml
# clippy.toml
cognitive-complexity-threshold = 10
too-many-lines-threshold = 500
type-complexity-threshold = 250

# .cargo/config.toml
[build]
rustflags = ["-D", "warnings"]
```

**Rationale**: Type system + automation prevents SOLID violations at compile time, reducing runtime bugs.

---

### REQ-ARCH-003: Dependency Injection

> **Requirement**: [requirements.md#REQ-ARCH-003](requirements.md#requirement-ar3-dependency-injection-architecture)  
> **Detailed Spec**: [spec-01-architectural-foundation.md Lines 387-580](spec-01-architectural-foundation.md#design)

**Design Decision**: Custom DI container with three lifetime scopes (Singleton, Scoped, Transient) using Rust's type system.

#### Container Implementation

```rust
// crates/ricecoder-application/src/di/container.rs

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

pub struct ServiceContainer {
    singletons: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
    scoped_factories: HashMap<TypeId, Arc<dyn Fn() -> Arc<dyn Any + Send + Sync> + Send + Sync>>,
    transient_factories: HashMap<TypeId, Arc<dyn Fn() -> Arc<dyn Any + Send + Sync> + Send + Sync>>,
}

impl ServiceContainer {
    pub fn new() -> Self {
        Self {
            singletons: HashMap::new(),
            scoped_factories: HashMap::new(),
            transient_factories: HashMap::new(),
        }
    }

    /// Register singleton (created once, shared for application lifetime)
    pub fn register_singleton<T: 'static + Send + Sync>(&mut self, instance: T) {
        self.singletons.insert(TypeId::of::<T>(), Arc::new(instance));
    }

    /// Register scoped (created once per scope/request)
    pub fn register_scoped<T, F>(&mut self, factory: F)
    where
        T: 'static + Send + Sync,
        F: Fn() -> T + 'static + Send + Sync,
    {
        let factory = Arc::new(move || Arc::new(factory()) as Arc<dyn Any + Send + Sync>);
        self.scoped_factories.insert(TypeId::of::<T>(), factory);
    }

    /// Register transient (created every time resolved)
    pub fn register_transient<T, F>(&mut self, factory: F)
    where
        T: 'static + Send + Sync,
        F: Fn() -> T + 'static + Send + Sync,
    {
        let factory = Arc::new(move || Arc::new(factory()) as Arc<dyn Any + Send + Sync>);
        self.transient_factories.insert(TypeId::of::<T>(), factory);
    }

    /// Resolve service by type
    pub fn resolve<T: 'static>(&self) -> Result<Arc<T>, ContainerError> {
        // Try singleton → scoped → transient
        if let Some(instance) = self.singletons.get(&TypeId::of::<T>()) {
            return instance.clone().downcast::<T>()
                .map_err(|_| ContainerError::TypeMismatch(std::any::type_name::<T>()));
        }

        if let Some(factory) = self.scoped_factories.get(&TypeId::of::<T>()) {
            return factory().downcast::<T>()
                .map_err(|_| ContainerError::TypeMismatch(std::any::type_name::<T>()));
        }

        if let Some(factory) = self.transient_factories.get(&TypeId::of::<T>()) {
            return factory().downcast::<T>()
                .map_err(|_| ContainerError::TypeMismatch(std::any::type_name::<T>()));
        }

        Err(ContainerError::ServiceNotRegistered(std::any::type_name::<T>()))
    }
}
```

#### Lifetime Semantics

| Lifetime | Created | Scope | Use Cases |
|----------|---------|-------|-----------|
| **Singleton** | Once at registration | Application lifetime | DB pools, config, stateless services |
| **Scoped** | Once per scope | Request/session | Request handlers, transaction contexts |
| **Transient** | Every resolution | Per-resolution | Lightweight factories, builders |

#### Container Configuration

```rust
pub async fn configure_container() -> ServiceContainer {
    let mut container = ServiceContainer::new();

    // Infrastructure - Singletons
    let db = initialize_database("./data/ricecoder.db").await?;
    container.register_singleton(db);

    // Repositories - Singletons (stateless)
    let db_ref = container.resolve::<Surreal<RocksDb>>().unwrap();
    container.register_singleton(
        Arc::new(SurrealProjectRepository::new(db_ref)) as Arc<dyn ProjectRepository>
    );

    // Providers - Singletons
    container.register_singleton(
        Arc::new(OpenAIProvider::new(openai_config)) as Arc<dyn AiProvider>
    );

    // Domain Services - Singletons (stateless)
    container.register_singleton(
        Arc::new(ValidationServiceImpl::new()) as Arc<dyn ValidationService>
    );

    // Application Services - Scoped (per-request state)
    container.register_scoped(|| {
        let repo = container.resolve::<dyn ProjectRepository>().unwrap();
        let validator = container.resolve::<dyn ValidationService>().unwrap();
        ProjectService::new(repo, validator)
    });

    container
}
```

**Rationale**: Custom container avoids heavy framework dependencies while providing type-safe DI with clear lifetimes.

---

## Domain Layer Design

### REQ-DOMAIN-001: Project Aggregate

> **Requirement**: [requirements.md#REQ-DOMAIN-001](requirements.md#requirement-dm1-project-aggregate)  
> **Detailed Spec**: [spec-02-domain-layer.md Lines 29-320](spec-02-domain-layer.md#design)

**Design Decision**: Project as aggregate root with value objects for identity/attributes, entities for complex data, and domain events for state changes.

#### Aggregate Structure

```rust
// crates/ricecoder-domain/src/aggregates/project.rs

pub struct Project {
    // Identity (immutable)
    id: ProjectId,
    
    // Value Objects
    name: ProjectName,
    path: ProjectPath,
    
    // Entities
    metadata: ProjectMetadata,
    analysis: Option<AnalysisResult>,
    
    // Lifecycle
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Project {
    /// Create new project with invariant enforcement
    ///
    /// # Invariants
    /// - Name must be non-empty and unique (repository check)
    /// - Path must exist and be accessible
    /// - Metadata must be initialized
    pub fn create(
        name: ProjectName,
        path: ProjectPath,
        metadata: ProjectMetadata,
    ) -> Result<(Self, Vec<DomainEvent>), DomainError> {
        let id = ProjectId::new();
        let now = Timestamp::now();
        
        let project = Self {
            id, name, path, metadata,
            analysis: None,
            created_at: now,
            updated_at: now,
        };
        
        let event = DomainEvent::ProjectCreated {
            id: project.id.clone(),
            name: project.name.clone(),
            timestamp: now,
        };
        
        Ok((project, vec![event]))
    }
    
    /// Rename with validation
    pub fn rename(&mut self, new_name: ProjectName) -> Result<Vec<DomainEvent>, DomainError> {
        if self.name == new_name {
            return Err(DomainError::InvalidOperation("Name unchanged".into()));
        }
        
        let old_name = self.name.clone();
        self.name = new_name.clone();
        self.updated_at = Timestamp::now();
        
        Ok(vec![DomainEvent::ProjectRenamed {
            id: self.id.clone(),
            old_name,
            new_name,
            timestamp: self.updated_at,
        }])
    }
    
    // Read-only accessors
    pub fn id(&self) -> &ProjectId { &self.id }
    pub fn name(&self) -> &ProjectName { &self.name }
    pub fn path(&self) -> &ProjectPath { &self.path }
}
```

#### Value Objects

```rust
// ProjectId - Identity value object
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProjectId(Uuid);

impl ProjectId {
    pub fn new() -> Self { Self(Uuid::new_v4()) }
    pub fn from_string(s: &str) -> Result<Self, DomainError> {
        Uuid::parse_str(s).map(Self)
            .map_err(|_| DomainError::InvalidProjectId(s.to_string()))
    }
}

// ProjectName - Validated name
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectName(String);

impl ProjectName {
    pub fn new(name: String) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Validation("Name cannot be empty".into()));
        }
        if name.len() > 255 {
            return Err(DomainError::Validation("Name too long (max 255)".into()));
        }
        if !name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == ' ') {
            return Err(DomainError::Validation("Invalid characters in name".into()));
        }
        Ok(Self(name))
    }
}

// ProjectPath - Validated file path
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPath(PathBuf);

impl ProjectPath {
    pub fn new(path: String) -> Result<Self, DomainError> {
        let path_buf = PathBuf::from(path);
        
        if !path_buf.exists() {
            return Err(DomainError::Validation(
                format!("Path does not exist: {}", path_buf.display())
            ));
        }
        
        if !path_buf.is_dir() {
            return Err(DomainError::Validation("Path must be a directory".into()));
        }
        
        Ok(Self(path_buf))
    }
}
```

**Rationale**: Value objects encapsulate validation, making invariant violations impossible at construction time.

---

### REQ-DOMAIN-002: Session Aggregate

> **Requirement**: [requirements.md#REQ-DOMAIN-002](requirements.md#requirement-dm2-session-aggregate)  
> **Detailed Spec**: [spec-02-domain-layer.md Lines 322-509](spec-02-domain-layer.md#design)

**Design Decision**: Session aggregate manages conversation history with AI, enforcing message ordering and context limits.

#### Aggregate Structure

```rust
pub struct Session {
    id: SessionId,
    project_id: ProjectId,              // Reference to Project aggregate
    messages: Vec<Message>,             // Ordered message entities
    context: SessionContext,            // Current context snapshot
    state: SessionState,                // Active/Paused/Complete
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Session {
    pub fn start(project_id: ProjectId, initial_context: SessionContext) 
        -> Result<(Self, Vec<DomainEvent>), DomainError> 
    {
        let id = SessionId::new();
        let now = Timestamp::now();
        
        let session = Self {
            id, project_id,
            messages: Vec::new(),
            context: initial_context,
            state: SessionState::Active,
            created_at: now,
            updated_at: now,
        };
        
        let event = DomainEvent::SessionStarted {
            id: session.id.clone(),
            project_id,
            timestamp: now,
        };
        
        Ok((session, vec![event]))
    }
    
    pub fn add_message(&mut self, content: MessageContent, role: MessageRole) 
        -> Result<Vec<DomainEvent>, DomainError> 
    {
        // Invariant: Session must be active
        if self.state != SessionState::Active {
            return Err(DomainError::InvalidOperation("Session not active".into()));
        }
        
        let message = Message::new(
            MessageId::new(),
            content,
            role,
            Timestamp::now(),
        );
        
        self.messages.push(message.clone());
        self.updated_at = Timestamp::now();
        
        Ok(vec![DomainEvent::MessageAdded {
            session_id: self.id.clone(),
            message_id: message.id().clone(),
            timestamp: self.updated_at,
        }])
    }
}
```

**Rationale**: Session aggregate ensures conversation consistency and prevents invalid state transitions.

---

### REQ-DOMAIN-003: Specification Aggregate

> **Requirement**: [requirements.md#REQ-DOMAIN-003](requirements.md#requirement-dm3-specification-aggregate)  
> **Detailed Spec**: [spec-02-domain-layer.md Lines 511-672](spec-02-domain-layer.md#design)

**Design Decision**: Specification aggregate tracks feature requirements and tasks with completion status.

```rust
pub struct Specification {
    id: SpecId,
    project_id: ProjectId,
    title: SpecTitle,
    requirements: Vec<Requirement>,    // Ordered requirements
    tasks: Vec<Task>,                  // Implementation tasks
    status: SpecStatus,                // Draft/InProgress/Complete
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Specification {
    pub fn add_requirement(&mut self, req: Requirement) -> Result<Vec<DomainEvent>, DomainError> {
        // Invariant: No duplicate requirement IDs
        if self.requirements.iter().any(|r| r.id() == req.id()) {
            return Err(DomainError::InvalidOperation("Duplicate requirement ID".into()));
        }
        
        self.requirements.push(req.clone());
        self.updated_at = Timestamp::now();
        
        Ok(vec![DomainEvent::RequirementAdded {
            spec_id: self.id.clone(),
            requirement_id: req.id().clone(),
            timestamp: self.updated_at,
        }])
    }
}
```

**Rationale**: Spec aggregate enforces traceability between requirements and tasks.

---

## Application Layer Design

### REQ-APP-010: ProjectService

> **Requirement**: [requirements.md#REQ-APP-010](requirements.md#requirement-as1-project-service)  
> **Detailed Spec**: [spec-03-application-layer.md Lines 63-190](spec-03-application-layer.md#design)

**Design Decision**: ProjectService orchestrates Project aggregate operations with repository and domain services.

```rust
pub struct ProjectService {
    repository: Arc<dyn ProjectRepository>,
    validation: Arc<dyn ValidationService>,
    analyzer: Arc<dyn AnalysisService>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl ProjectService {
    pub fn new(
        repository: Arc<dyn ProjectRepository>,
        validation: Arc<dyn ValidationService>,
        analyzer: Arc<dyn AnalysisService>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self { repository, validation, analyzer, event_publisher }
    }

    pub async fn create_project(&self, cmd: CreateProjectCommand) 
        -> Result<ProjectId, ApplicationError> 
    {
        // 1. Validate command
        let name = ProjectName::new(cmd.name)?;
        let path = ProjectPath::new(cmd.path)?;
        
        // 2. Check uniqueness
        if self.repository.find_by_name(&name).await?.is_some() {
            return Err(ApplicationError::ProjectAlreadyExists);
        }
        
        // 3. Create aggregate
        let (project, events) = Project::create(name, path, ProjectMetadata::default())?;
        
        // 4. Persist
        self.repository.save(&project).await?;
        
        // 5. Publish events
        for event in events {
            self.event_publisher.publish(event);
        }
        
        Ok(project.id().clone())
    }
}
```

**Rationale**: Service layer keeps domain pure by handling orchestration, transactions, and event publishing.

---

### REQ-APP-020: SessionService

> **Requirement**: [requirements.md#REQ-APP-020](requirements.md#requirement-as2-session-service)  
> **Detailed Spec**: [spec-03-application-layer.md Lines 63-190](spec-03-application-layer.md#design)

```rust
pub struct SessionService {
    repository: Arc<dyn SessionRepository>,
    project_repository: Arc<dyn ProjectRepository>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl SessionService {
    pub async fn start_session(&self, cmd: StartSessionCommand) 
        -> Result<SessionId, ApplicationError> 
    {
        // Validate project exists
        self.project_repository.find_by_id(&cmd.project_id).await?
            .ok_or(ApplicationError::ProjectNotFound)?;
        
        let (session, events) = Session::start(cmd.project_id, cmd.initial_context)?;
        
        self.repository.save(&session).await?;
        
        for event in events {
            self.event_publisher.publish(event);
        }
        
        Ok(session.id().clone())
    }
}
```

**Rationale**: SessionService ensures project exists before creating session (cross-aggregate validation).

---

### REQ-APP-030: SpecService

> **Requirement**: [requirements.md#REQ-APP-030](requirements.md#requirement-as3-spec-service)  
> **Detailed Spec**: [spec-03-application-layer.md Lines 63-190](spec-03-application-layer.md#design)

```rust
pub struct SpecService {
    repository: Arc<dyn SpecRepository>,
    validation: Arc<dyn ValidationService>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl SpecService {
    pub async fn create_spec(&self, cmd: CreateSpecCommand) 
        -> Result<SpecId, ApplicationError> 
    {
        let title = SpecTitle::new(cmd.title)?;
        
        let (spec, events) = Specification::create(cmd.project_id, title)?;
        
        self.repository.save(&spec).await?;
        
        for event in events {
            self.event_publisher.publish(event);
        }
        
        Ok(spec.id().clone())
    }
}
```

**Rationale**: SpecService manages specification lifecycle and requirement traceability.

---

## Infrastructure Layer Design

### REQ-INFRA-001: SurrealDB Repositories

> **Requirement**: [requirements.md#REQ-INFRA-001](requirements.md#requirement-if1-surrealdb-repository-implementation)  
> **Detailed Spec**: [spec-04-infrastructure-layer.md Lines 29-258](spec-04-infrastructure-layer.md#design)

**Design Decision**: SurrealDB with RocksDB backend for embedded persistence.

```rust
use surrealdb::{Surreal, engine::local::RocksDb, sql::Thing};

pub struct SurrealProjectRepository {
    db: Arc<Surreal<RocksDb>>,
    table: String,
}

#[async_trait]
impl ProjectRepository for SurrealProjectRepository {
    async fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        let record_id = Thing::from((self.table.as_str(), project.id().as_str()));
        let doc = ProjectDocument::from(project);
        
        let _: Option<ProjectDocument> = self.db
            .upsert(&record_id)
            .content(doc)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError> {
        let record_id = Thing::from((self.table.as_str(), id.as_str()));
        
        let doc: Option<ProjectDocument> = self.db
            .select(&record_id)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        Ok(doc.map(|d| d.into_domain()))
    }
}
```

**Rationale**: SurrealDB provides embedded database with SQL-like queries and schema flexibility.

---

### REQ-INFRA-002: AI Provider Implementations

> **Requirement**: [requirements.md#REQ-INFRA-002](requirements.md#requirement-if2-ai-provider-implementation)  
> **Detailed Spec**: [spec-04-infrastructure-layer.md Lines 260-439](spec-04-infrastructure-layer.md#design)

**Design Decision**: Trait-based provider abstraction with OpenAI, Claude, Gemini implementations.

```rust
#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn complete(&self, request: CompletionRequest) 
        -> Result<CompletionResponse, ProviderError>;
}

pub struct OpenAIProvider {
    client: reqwest::Client,
    api_key: SecretString,
    config: ProviderConfig,
}

#[async_trait]
impl AiProvider for OpenAIProvider {
    async fn complete(&self, request: CompletionRequest) 
        -> Result<CompletionResponse, ProviderError> 
    {
        let api_request = self.to_api_request(request)?;
        
        let response = self.client
            .post("https://api.openai.com/v1/completions")
            .bearer_auth(self.api_key.as_str())
            .json(&api_request)
            .send()
            .await
            .map_err(|e| ProviderError::NetworkError(e.to_string()))?;

        let api_response: OpenAIResponse = response.json().await?;
        Ok(self.from_api_response(api_response))
    }
}
```

**Rationale**: Trait abstraction allows swapping providers without changing domain/application layers.

---

## Testing Strategy Design

### REQ-TEST-001: Testability Architecture

> **Requirement**: [requirements.md#REQ-TEST-001](requirements.md#requirement-ts1-testability-requirements)  
> **Detailed Spec**: [spec-05-testing-strategy.md Lines 28-148](spec-05-testing-strategy.md#design)

**Design Decision**: Three-tier testing: unit (domain), integration (application), E2E (presentation).

#### Unit Tests (Domain Layer)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_name_validation() {
        assert!(ProjectName::new("valid".to_string()).is_ok());
        assert!(ProjectName::new("".to_string()).is_err());
        assert!(ProjectName::new("a".repeat(256)).is_err());
    }

    #[test]
    fn project_creation_enforces_invariants() {
        let name = ProjectName::new("test".to_string()).unwrap();
        let path = ProjectPath::new("/valid/path".to_string()).unwrap();

        let (project, events) = Project::create(name, path, ProjectMetadata::default()).unwrap();
        assert_eq!(events.len(), 1);
    }
}
```

#### Integration Tests (Application Layer)

```rust
#[tokio::test]
async fn test_create_project_workflow() {
    let mut container = ServiceContainer::new();
    container.register_singleton(Arc::new(InMemoryProjectRepository::new()) as Arc<dyn ProjectRepository>);
    
    let service = container.resolve::<ProjectService>().unwrap();

    let cmd = CreateProjectCommand {
        name: "test-project".to_string(),
        path: "/tmp/test".to_string(),
    };
    let result = service.create_project(cmd).await;

    assert!(result.is_ok());
}
```

**Rationale**: Testing at each layer ensures isolation and validates layer boundaries.

---

### REQ-TEST-002: Property-Based Testing

> **Requirement**: [requirements.md#REQ-TEST-002](requirements.md#requirement-ts2-property-based-testing)  
> **Detailed Spec**: [spec-05-testing-strategy.md Lines 28-148](spec-05-testing-strategy.md#design)

**Design Decision**: Use `proptest` for invariant verification across all domain operations.

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn project_id_roundtrip(uuid in any::<Uuid>()) {
        let id = ProjectId::new(uuid);
        let serialized = id.to_string();
        let deserialized = ProjectId::from_str(&serialized).unwrap();
        prop_assert_eq!(id, deserialized);
    }
    
    #[test]
    fn repository_save_find_roundtrip(project: Project) {
        let repo = create_test_repository();
        repo.save(&project).await.unwrap();
        let found = repo.find_by_id(project.id()).await.unwrap();
        prop_assert_eq!(Some(project), found);
    }
}
```

**Rationale**: Property tests catch edge cases that example-based tests miss.

---

## Rollout Phase Design

> **Requirements**: [requirements.md#rollout--migration-phases](requirements.md#rollout--migration-phases)  
> **Detailed Spec**: [spec-07-migration-rollout.md](spec-07-migration-rollout.md)

### Phase 1: Foundation (Weeks 1-4)

**Deliverables**:
- `ricecoder-domain` crate with Project, Session, Spec aggregates
- Domain repository interfaces
- Basic DI container
- Domain test coverage >= 90%

### Phase 2: Infrastructure (Weeks 5-8)

**Deliverables**:
- SurrealDB repository implementations
- OpenAI + Claude provider implementations
- File services + cache services
- Infrastructure test coverage >= 85%

### Phase 3: Application Services (Weeks 9-12)

**Deliverables**:
- ProjectService, SessionService, SpecService
- DI container configuration
- Application event system
- Application test coverage >= 85%

### Phase 4: Presentation (Weeks 13-16)

**Deliverables**:
- Functional CLI with core commands
- Basic TUI interface
- Complete E2E tests
- User documentation

### Phase 5: Alpha Release (Weeks 17-20)

**Deliverables**:
- Performance benchmarks met
- Security audit passed
- Complete API documentation
- Alpha release artifacts

---

## Success Metrics

### Architecture Validation
- ✅ Zero compile-time layer violations
- ✅ 100% trait-based dependencies in application/domain
- ✅ All services resolvable through DI container

### SOLID Compliance
- ✅ SRP: Max 500 lines/file, max 10 functions/module
- ✅ OCP: All variations via trait implementations
- ✅ LSP: Property tests pass for all traits
- ✅ ISP: Max 5 methods per trait
- ✅ DIP: Zero direct struct instantiation in app/domain

### Code Quality
- ✅ 85%+ test coverage (domain + application)
- ✅ Zero clippy warnings (pedantic mode)
- ✅ All domain invariants enforced
- ✅ All repository operations use connection pooling

---

**This design enforces DDD, SOLID, SRP, and DI through architectural constraints, type system leverage, and automated validation.**
