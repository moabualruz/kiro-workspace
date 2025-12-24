# RiceCoder Alpha Release — DDD/SOLID/SRP/DI Design

## Overview

RiceCoder Alpha implements a terminal-first AI coding assistant with rigorous DDD layering, SOLID compliance (emphasizing SRP), and comprehensive Dependency Injection using Rust best practices.

## Architecture

### System Architecture (DDD Layers)

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           PRESENTATION LAYER                             │
│  ┌─────────────┬─────────────┬─────────────┬─────────────┐             │
│  │ CLI         │ TUI         │ API (Future)│ MCP Server  │             │
│  │ (ricecoder- │ (ricecoder- │ (ricecoder- │ (ricegrep)  │             │
│  │  cli)       │  tui)       │  api)       │             │             │
│  └─────────────┴─────────────┴─────────────┴─────────────┘             │
│                              ↓ depends on ↓                              │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                          APPLICATION LAYER                               │
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                      Application Services                            ││
│  │  ┌────────────┬────────────┬────────────┬────────────┐             ││
│  │  │ Project    │ Session    │ Spec       │ Code       │             ││
│  │  │ Service    │ Service    │ Service    │ Service    │             ││
│  │  └────────────┴────────────┴────────────┴────────────┘             ││
│  └─────────────────────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                         Use Cases                                    ││
│  │  ┌────────────┬────────────┬────────────┬────────────┐             ││
│  │  │ Analyze    │ Generate   │ Refactor   │ Complete   │             ││
│  │  │ Project    │ Code       │ Code       │ Code       │             ││
│  │  └────────────┴────────────┴────────────┴────────────┘             ││
│  └─────────────────────────────────────────────────────────────────────┘│
│                              ↓ depends on ↓                              │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                            DOMAIN LAYER                                  │
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                         Aggregates                                   ││
│  │  ┌────────────┬────────────┬────────────┬────────────┐             ││
│  │  │ Project    │ Session    │ Spec       │ Code       │             ││
│  │  │ Aggregate  │ Aggregate  │ Aggregate  │ Aggregate  │             ││
│  │  └────────────┴────────────┴────────────┴────────────┘             ││
│  └─────────────────────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                      Domain Services                                 ││
│  │  ┌────────────┬────────────┬────────────┬────────────┐             ││
│  │  │ Validation │ Analysis   │ Diff       │ Pattern    │             ││
│  │  │ Service    │ Service    │ Service    │ Detection  │             ││
│  │  └────────────┴────────────┴────────────┴────────────┘             ││
│  └─────────────────────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                    Repository Interfaces                             ││
│  │  (Defined in domain, implemented in infrastructure)                  ││
│  └─────────────────────────────────────────────────────────────────────┘│
│                              ↑ implements ↑                              │
└─────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────────────────────────────────┐
│                        INFRASTRUCTURE LAYER                              │
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                    Repository Implementations                        ││
│  │  ┌────────────┬────────────┬────────────┬────────────┐             ││
│  │  │ SQLite     │ InMemory   │ File       │ Cache      │             ││
│  │  │ Repos      │ Repos      │ Repos      │ Repos      │             ││
│  │  └────────────┴────────────┴────────────┴────────────┘             ││
│  └─────────────────────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────────────────────┐│
│  │                      External Providers                              ││
│  │  ┌────────────┬────────────┬────────────┬────────────┐             ││
│  │  │ OpenAI     │ Claude     │ Gemini     │ Local      │             ││
│  │  │ Provider   │ Provider   │ Provider   │ LLM        │             ││
│  │  └────────────┴────────────┴────────────┴────────────┘             ││
│  └─────────────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Component Architecture

### Domain Layer (ricecoder-domain)

**Responsibility**: Core business logic, entities, value objects, domain services (SRP)

#### Core Aggregates

**Project Aggregate**:
```rust
// Aggregate Root
pub struct Project {
    id: ProjectId,                    // Value object
    name: ProjectName,                // Value object
    path: ProjectPath,                // Value object
    metadata: ProjectMetadata,        // Entity
    analysis: Option<ProjectAnalysis>, // Entity
}

impl Project {
    // Invariant enforcement
    pub fn create(name: ProjectName, path: ProjectPath) -> Result<Self, DomainError> {
        // Validate name uniqueness (through repository)
        // Validate path existence
        // Create with initial state
    }

    // Domain operations
    pub fn analyze(&mut self, analyzer: &dyn AnalysisService) -> Result<(), DomainError> {
        // Business logic for analysis
        // Emits ProjectAnalyzed domain event
    }
}

// Value Objects
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectId(Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectName(String);

impl ProjectName {
    pub fn new(name: String) -> Result<Self, ValidationError> {
        if name.is_empty() { return Err(ValidationError::EmptyName); }
        if name.len() > 255 { return Err(ValidationError::NameTooLong); }
        Ok(Self(name))
    }
}
```

**Session Aggregate**:
```rust
pub struct Session {
    id: SessionId,
    project_id: ProjectId,              // Reference to other aggregate
    messages: Vec<Message>,             // Entities
    context: SessionContext,            // Entity
    state: SessionState,                // Value object
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Session {
    pub fn add_message(&mut self, content: MessageContent) -> Result<MessageId, DomainError> {
        // Validate message
        // Add to messages list
        // Update timestamp
        // Emit MessageAdded event
    }
}
```

#### Repository Interfaces (Traits)

```rust
#[async_trait]
pub trait ProjectRepository {
    async fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError>;
    async fn find_by_name(&self, name: &ProjectName) -> Result<Option<Project>, RepositoryError>;
    async fn delete(&self, id: &ProjectId) -> Result<(), RepositoryError>;
}

#[async_trait]
pub trait SessionRepository {
    async fn save(&self, session: &Session) -> Result<(), RepositoryError>;
    async fn find_by_id(&self, id: &SessionId) -> Result<Option<Session>, RepositoryError>;
    async fn find_by_project(&self, project_id: &ProjectId) -> Result<Vec<Session>, RepositoryError>;
}
```

#### Domain Services

```rust
pub trait ValidationService {
    fn validate_project_structure(&self, path: &ProjectPath) -> Result<ValidationResult, DomainError>;
    fn validate_specification(&self, spec: &Specification) -> Result<ValidationResult, DomainError>;
}

pub trait AnalysisService {
    async fn analyze_codebase(&self, project: &Project) -> Result<AnalysisResult, DomainError>;
}
```

#### Domain Events

```rust
pub enum DomainEvent {
    ProjectCreated { id: ProjectId, name: ProjectName, timestamp: Timestamp },
    ProjectAnalyzed { id: ProjectId, result: AnalysisResult, timestamp: Timestamp },
    SessionStarted { id: SessionId, project_id: ProjectId, timestamp: Timestamp },
    MessageAdded { session_id: SessionId, message_id: MessageId, timestamp: Timestamp },
}

pub trait DomainEventHandler {
    fn handle(&self, event: DomainEvent);
}
```

---

### Application Layer (ricecoder-application)

**Responsibility**: Orchestrate domain objects, implement use cases, manage transactions (SRP)

#### Application Services

```rust
pub struct ProjectService {
    repository: Arc<dyn ProjectRepository>,
    validation_service: Arc<dyn ValidationService>,
    analysis_service: Arc<dyn AnalysisService>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl ProjectService {
    // Constructor injection (DI)
    pub fn new(
        repository: Arc<dyn ProjectRepository>,
        validation_service: Arc<dyn ValidationService>,
        analysis_service: Arc<dyn AnalysisService>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self { repository, validation_service, analysis_service, event_publisher }
    }

    pub async fn create_project(&self, cmd: CreateProjectCommand) -> Result<ProjectId, ApplicationError> {
        // 1. Validate command
        let name = ProjectName::new(cmd.name)?;
        let path = ProjectPath::new(cmd.path)?;

        // 2. Check uniqueness (through repository)
        if self.repository.find_by_name(&name).await?.is_some() {
            return Err(ApplicationError::ProjectAlreadyExists);
        }

        // 3. Create domain aggregate
        let project = Project::create(name, path)?;

        // 4. Persist
        self.repository.save(&project).await?;

        // 5. Publish event
        self.event_publisher.publish(DomainEvent::ProjectCreated {
            id: project.id().clone(),
            name: project.name().clone(),
            timestamp: Timestamp::now(),
        });

        Ok(project.id().clone())
    }

    pub async fn analyze_project(&self, id: ProjectId) -> Result<AnalysisResult, ApplicationError> {
        // 1. Load aggregate
        let mut project = self.repository.find_by_id(&id).await?
            .ok_or(ApplicationError::ProjectNotFound)?;

        // 2. Execute domain operation
        project.analyze(self.analysis_service.as_ref()).await?;

        // 3. Persist updated state
        self.repository.save(&project).await?;

        // 4. Publish event
        self.event_publisher.publish(DomainEvent::ProjectAnalyzed {
            id: project.id().clone(),
            result: project.analysis().clone().unwrap(),
            timestamp: Timestamp::now(),
        });

        Ok(project.analysis().clone().unwrap())
    }
}
```

#### Use Cases

```rust
pub struct AnalyzeProjectUseCase {
    project_service: Arc<ProjectService>,
}

impl AnalyzeProjectUseCase {
    pub fn new(project_service: Arc<ProjectService>) -> Self {
        Self { project_service }
    }

    pub async fn execute(&self, input: AnalyzeProjectInput) -> Result<AnalyzeProjectOutput, UseCaseError> {
        let analysis = self.project_service.analyze_project(input.project_id).await?;

        Ok(AnalyzeProjectOutput {
            summary: analysis.summary,
            patterns: analysis.patterns,
            suggestions: analysis.suggestions,
        })
    }
}
```

---

### Infrastructure Layer

**Responsibility**: Implement domain interfaces, external integrations (SRP per implementation)

#### Repository Implementations

**SQLite Repository**:
```rust
pub struct SqliteProjectRepository {
    pool: SqlitePool,
}

#[async_trait]
impl ProjectRepository for SqliteProjectRepository {
    async fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        sqlx::query("INSERT INTO projects (id, name, path, metadata) VALUES (?, ?, ?, ?)")
            .bind(project.id().as_ref())
            .bind(project.name().as_ref())
            .bind(project.path().as_ref())
            .bind(serde_json::to_string(project.metadata())?)
            .execute(&self.pool)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError> {
        let row = sqlx::query_as::<_, ProjectRow>("SELECT * FROM projects WHERE id = ?")
            .bind(id.as_ref())
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| r.into_domain()))
    }
}
```

**InMemory Repository** (for testing):
```rust
pub struct InMemoryProjectRepository {
    projects: Arc<RwLock<HashMap<ProjectId, Project>>>,
}

#[async_trait]
impl ProjectRepository for InMemoryProjectRepository {
    async fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        let mut projects = self.projects.write().await;
        projects.insert(project.id().clone(), project.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError> {
        let projects = self.projects.read().await;
        Ok(projects.get(id).cloned())
    }
}
```

#### Provider Implementations

```rust
pub struct OpenAIProvider {
    client: reqwest::Client,
    api_key: SecretString,
    config: ProviderConfig,
}

#[async_trait]
impl AiProvider for OpenAIProvider {
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse, ProviderError> {
        // Map domain request to OpenAI API format
        let api_request = self.to_api_request(request)?;

        // Execute API call with retry logic
        let response = self.client
            .post("https://api.openai.com/v1/completions")
            .bearer_auth(self.api_key.as_str())
            .json(&api_request)
            .send()
            .await
            .map_err(|e| ProviderError::NetworkError(e.to_string()))?;

        // Map API response to domain response
        let api_response: OpenAIResponse = response.json().await?;
        Ok(self.from_api_response(api_response))
    }
}
```

---

## Dependency Injection Architecture

### DI Container Design

```rust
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

    // Register singleton (created once, shared forever)
    pub fn register_singleton<T: 'static + Send + Sync>(&mut self, instance: T) {
        self.singletons.insert(TypeId::of::<T>(), Arc::new(instance));
    }

    // Register scoped (created per scope/request)
    pub fn register_scoped<T: 'static + Send + Sync, F>(&mut self, factory: F)
    where
        F: Fn() -> T + 'static + Send + Sync,
    {
        let factory = Arc::new(move || Arc::new(factory()) as Arc<dyn Any + Send + Sync>);
        self.scoped_factories.insert(TypeId::of::<T>(), factory);
    }

    // Register transient (created every time)
    pub fn register_transient<T: 'static + Send + Sync, F>(&mut self, factory: F)
    where
        F: Fn() -> T + 'static + Send + Sync,
    {
        let factory = Arc::new(move || Arc::new(factory()) as Arc<dyn Any + Send + Sync>);
        self.transient_factories.insert(TypeId::of::<T>(), factory);
    }

    // Resolve service
    pub fn resolve<T: 'static>(&self) -> Option<Arc<T>> {
        // Try singleton first
        if let Some(instance) = self.singletons.get(&TypeId::of::<T>()) {
            return instance.clone().downcast::<T>().ok();
        }

        // Try scoped factory
        if let Some(factory) = self.scoped_factories.get(&TypeId::of::<T>()) {
            return factory().downcast::<T>().ok();
        }

        // Try transient factory
        if let Some(factory) = self.transient_factories.get(&TypeId::of::<T>()) {
            return factory().downcast::<T>().ok();
        }

        None
    }
}
```

### Container Setup

```rust
pub fn configure_container() -> ServiceContainer {
    let mut container = ServiceContainer::new();

    // Infrastructure - Singletons
    let db_pool = create_database_pool();
    container.register_singleton(db_pool.clone());

    // Repositories - Singletons
    container.register_singleton(
        SqliteProjectRepository::new(db_pool.clone()) as Arc<dyn ProjectRepository>
    );
    container.register_singleton(
        SqliteSessionRepository::new(db_pool.clone()) as Arc<dyn SessionRepository>
    );

    // Providers - Singletons
    container.register_singleton(
        OpenAIProvider::new(api_key) as Arc<dyn AiProvider>
    );

    // Domain Services - Singletons (stateless)
    container.register_singleton(
        ValidationServiceImpl::new() as Arc<dyn ValidationService>
    );

    // Application Services - Scoped
    container.register_scoped(|| {
        let repo = container.resolve::<dyn ProjectRepository>().unwrap();
        let validator = container.resolve::<dyn ValidationService>().unwrap();
        let analyzer = container.resolve::<dyn AnalysisService>().unwrap();
        let publisher = container.resolve::<dyn EventPublisher>().unwrap();

        ProjectService::new(repo, validator, analyzer, publisher)
    });

    container
}
```

---

## SOLID Compliance Patterns

### Single Responsibility Principle (SRP)

**One Reason to Change per Component**:

- `ProjectRepository` → Changes only if project persistence strategy changes
- `ProjectService` → Changes only if project orchestration logic changes
- `Project` (aggregate) → Changes only if project business rules change
- `OpenAIProvider` → Changes only if OpenAI API integration changes

**Enforcement**:
- Maximum file size: 500 lines
- Maximum function complexity: 10 cyclomatic complexity
- Automated linting for responsibility violations

### Open/Closed Principle (OCP)

**Extension via Composition**:

```rust
// Base provider trait
pub trait AiProvider {
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse, ProviderError>;
}

// Extensible through implementation
pub struct OpenAIProvider { /* ... */ }
pub struct ClaudeProvider { /* ... */ }
pub struct LocalLLMProvider { /* ... */ }

// Composable behavior
pub struct RetryProvider<T: AiProvider> {
    inner: T,
    max_retries: u32,
}

impl<T: AiProvider> AiProvider for RetryProvider<T> {
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse, ProviderError> {
        // Add retry logic around inner provider
    }
}
```

### Liskov Substitution Principle (LSP)

**Contract Compliance**:

```rust
// All implementations MUST honor this contract
#[async_trait]
pub trait ProjectRepository {
    /// Returns Ok(()) if save succeeds, Err if fails
    /// Postcondition: find_by_id(project.id()) == Some(project)
    async fn save(&self, project: &Project) -> Result<(), RepositoryError>;

    /// Returns Some(project) if found, None otherwise
    /// Never returns Err for non-existent ID
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError>;
}

// Property-based test for LSP
#[test]
fn test_repository_save_find_roundtrip() {
    // For ALL repository implementations
    // save(p) -> find_by_id(p.id) MUST return Some(p)
}
```

### Interface Segregation Principle (ISP)

**Minimal, Role-Based Interfaces**:

```rust
// BAD: Fat interface
trait ProjectManager {
    fn create(&self) -> Project;
    fn save(&self) -> Result<()>;
    fn find(&self, id: ProjectId) -> Option<Project>;
    fn analyze(&self) -> AnalysisResult;
    fn validate(&self) -> ValidationResult;
}

// GOOD: Segregated interfaces
trait ProjectCreator {
    fn create(&self) -> Project;
}

trait ProjectPersister {
    fn save(&self) -> Result<()>;
    fn find(&self, id: ProjectId) -> Option<Project>;
}

trait ProjectAnalyzer {
    fn analyze(&self) -> AnalysisResult;
}

trait ProjectValidator {
    fn validate(&self) -> ValidationResult;
}
```

### Dependency Inversion Principle (DIP)

**All Dependencies via Abstractions**:

```rust
// Application service depends on trait, NOT concrete implementation
pub struct ProjectService {
    repository: Arc<dyn ProjectRepository>,    // Trait object
    validator: Arc<dyn ValidationService>,     // Trait object
    analyzer: Arc<dyn AnalysisService>,        // Trait object
}

// DI container provides concrete implementations
let service = container.resolve::<ProjectService>().unwrap();
```

---

## Testing Strategy

### Unit Tests (Domain Layer)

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

        let project = Project::create(name, path).unwrap();
        assert_eq!(project.state(), &ProjectState::Created);
    }
}
```

### Integration Tests (Application Layer)

```rust
#[tokio::test]
async fn test_create_project_workflow() {
    // Arrange: Setup DI container with test doubles
    let mut container = ServiceContainer::new();
    container.register_singleton(InMemoryProjectRepository::new());
    // ... register other dependencies

    let service = container.resolve::<ProjectService>().unwrap();

    // Act
    let cmd = CreateProjectCommand {
        name: "test-project".to_string(),
        path: "/tmp/test".to_string(),
    };
    let result = service.create_project(cmd).await;

    // Assert
    assert!(result.is_ok());
}
```

### Property-Based Tests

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
}
```

---

## Migration from Previous Specs

### From ricecoder-refactor
- Adopt DDD layering from target-architecture.md
- Apply SRP to all crate decompositions
- Retrofit DI container for all service instantiation

### From ricecoder-release-alpha
- Integrate 7 milestones into DDD layers
- Apply SOLID principles to all milestone deliverables
- Ensure DI for all components across milestones

---

## Success Metrics

### Architecture Validation
- Zero compile-time layer violations (workspace dependencies)
- 100% trait-based dependencies in application/domain
- All services resolvable through DI container

### SOLID Compliance
- SRP: Max 500 lines/file, max 10 public functions/module
- OCP: All variations through trait implementations
- LSP: Property tests pass for all trait implementations
- ISP: Max 5 methods per trait
- DIP: Zero direct struct instantiation in app/domain layers

### Code Quality
- 85%+ test coverage (domain + application)
- Zero clippy warnings (pedantic mode)
- All domain invariants enforced
- All repository operations use connection pooling

---

This design enforces DDD, SOLID, SRP, and DI through architectural constraints, type system leverage, and automated validation.
