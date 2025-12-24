# Section 1: Architectural Foundation

**Version**: 1.0.0  
**Last Updated**: 2025-12-24

> **Navigation**: [Introduction](spec-introduction.md) | [Index](spec.md) | [Next: Domain Layer](spec-02-domain-layer.md) | [Appendix](spec-appendix.md)

---

## 1. Architectural Foundation

### 1.1 DDD Layer Architecture

#### Requirements

**User Story**: As an architect, I want strict layer separation so that domain logic remains independent of infrastructure concerns.

**Acceptance Criteria**:

1. THE System SHALL implement four distinct layers: Domain, Application, Infrastructure, Presentation
2. THE Domain_Layer SHALL NOT depend on any other layer
3. THE Application_Layer SHALL depend ONLY on Domain_Layer
4. THE Infrastructure_Layer SHALL implement Domain_Layer interfaces
5. THE Presentation_Layer SHALL depend ONLY on Application_Layer
6. THE Build_System SHALL enforce layer dependencies at compile time via Cargo workspace
7. WHEN a layer violation is introduced, THE Compiler SHALL reject the build with clear error message

#### Design

**Layer Structure**:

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

**Workspace Structure**:

```toml
# Cargo.toml (workspace root)
[workspace]
members = [
    # Domain Layer (NO dependencies)
    "crates/ricecoder-domain",
    
    # Application Layer (domain only)
    "crates/ricecoder-application",
    
    # Infrastructure Layer (implements domain)
    "crates/ricecoder-persistence",
    "crates/ricecoder-providers",
    "crates/ricecoder-files",
    "crates/ricecoder-cache",
    
    # Presentation Layer (application only)
    "crates/ricecoder-cli",
    "crates/ricecoder-tui",
]

[workspace.dependencies]
# Domain dependencies (minimal)
serde = { version = "1.0", features = ["derive"] }
thiserror = "1.0"
uuid = { version = "1.0", features = ["v4", "serde"] }

# Infrastructure dependencies
surrealdb = { version = "1.5", features = ["kv-rocksdb"] }
reqwest = { version = "0.11", features = ["json"] }
tokio = { version = "1.0", features = ["full"] }
```

**Compile-Time Enforcement**:

Each crate's `Cargo.toml` explicitly declares allowed dependencies:

```toml
# crates/ricecoder-domain/Cargo.toml
[dependencies]
# ONLY value-object dependencies, NO infrastructure
serde = { workspace = true }
thiserror = { workspace = true }
uuid = { workspace = true }

# crates/ricecoder-application/Cargo.toml
[dependencies]
ricecoder-domain = { path = "../ricecoder-domain" }
# NO infrastructure dependencies allowed

# crates/ricecoder-persistence/Cargo.toml
[dependencies]
ricecoder-domain = { path = "../ricecoder-domain" }
surrealdb = { workspace = true }
# Implements domain repository interfaces
```

**Validation**:
- Cargo build fails if layer violations introduced
- CI/CD pipeline runs `cargo tree` to verify dependency graph
- Pre-commit hook checks layer boundary compliance

---

### 1.2 SOLID Compliance

#### Requirements

**User Story**: As a developer, I want SOLID-compliant code so that the system is maintainable and extensible.

**Acceptance Criteria**:

**SRP (Single Responsibility Principle)**:
1. EACH Crate SHALL have exactly ONE reason to change
2. EACH Module SHALL have exactly ONE high-level responsibility  
3. EACH Struct SHALL have exactly ONE well-defined purpose
4. EACH Function SHALL perform exactly ONE operation
5. THE System SHALL enforce maximum 500 lines per module file
6. THE System SHALL enforce maximum 10 public functions per module
7. THE System SHALL enforce maximum 200 lines per function

**OCP (Open/Closed Principle)**:
1. THE Domain_Entities SHALL be open for extension via composition
2. THE Infrastructure_Implementations SHALL use strategy pattern for variation
3. NO modification SHALL be required to add new AI providers
4. NO modification SHALL be required to add new repository implementations

**LSP (Liskov Substitution Principle)**:
1. ALL Trait_Implementations SHALL honor trait contracts
2. NO Subtype SHALL weaken preconditions or strengthen postconditions
3. ALL Property_Based_Tests SHALL pass for all trait implementations

**ISP (Interface Segregation Principle)**:
1. EACH Trait SHALL have maximum 5 methods
2. NO Client SHALL depend on methods it doesn't use
3. LARGE Interfaces SHALL be split into role-specific traits

**DIP (Dependency Inversion Principle)**:
1. ALL High_Level_Modules SHALL depend on abstractions (traits)
2. NO High_Level_Module SHALL depend on low-level implementations
3. THE DI_Container SHALL manage 100% of dependency resolution
4. NO Component SHALL use `new()` for service instantiation (except value objects)

#### Design

**SRP Enforcement**:

```rust
// GOOD: Single responsibility - Project aggregate
// crates/ricecoder-domain/src/aggregates/project.rs (250 lines)
pub struct Project {
    id: ProjectId,
    name: ProjectName,
    path: ProjectPath,
    metadata: ProjectMetadata,
}

impl Project {
    pub fn create(name: ProjectName, path: ProjectPath) -> Result<Self, DomainError> {
        // ONLY creation logic, validation delegated to value objects
    }
    
    pub fn rename(&mut self, new_name: ProjectName) -> Result<(), DomainError> {
        // ONLY renaming logic
    }
}

// GOOD: Single responsibility - Analysis service
// crates/ricecoder-domain/src/services/analysis_service.rs (180 lines)
pub trait AnalysisService {
    async fn analyze(&self, project: &Project) -> Result<AnalysisResult, DomainError>;
}

// BAD: Multiple responsibilities (AVOID)
// ❌ Don't combine project management + analysis + persistence in one struct
```

**OCP Implementation**:

```rust
// Open for extension via trait implementation
pub trait AiProvider: Send + Sync {
    async fn complete(&self, request: CompletionRequest) 
        -> Result<CompletionResponse, ProviderError>;
}

// Existing providers (closed for modification)
pub struct OpenAIProvider { /* ... */ }
pub struct ClaudeProvider { /* ... */ }

// New provider added WITHOUT modifying existing code
pub struct GeminiProvider { /* ... */ }

impl AiProvider for GeminiProvider {
    async fn complete(&self, request: CompletionRequest) 
        -> Result<CompletionResponse, ProviderError> {
        // New implementation
    }
}

// Decorator pattern for extensibility
pub struct RetryProvider<T: AiProvider> {
    inner: T,
    max_retries: u32,
}

impl<T: AiProvider> AiProvider for RetryProvider<T> {
    async fn complete(&self, request: CompletionRequest) 
        -> Result<CompletionResponse, ProviderError> {
        // Adds retry logic without modifying base provider
    }
}
```

**LSP Enforcement**:

```rust
// Contract definition
#[async_trait]
pub trait ProjectRepository {
    /// Saves project. Postcondition: find_by_id(project.id()) returns Some(project)
    async fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    
    /// Returns None if not found, never returns Err for missing project
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError>;
}

// Property-based test for LSP
#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    
    proptest! {
        #[test]
        fn test_save_find_roundtrip(project: Project) {
            // For ALL implementations of ProjectRepository
            // save(p) -> find_by_id(p.id) MUST return Some(p)
            let repo = create_test_repository();
            repo.save(&project).await.unwrap();
            let found = repo.find_by_id(project.id()).await.unwrap();
            prop_assert_eq!(Some(project), found);
        }
    }
}
```

**ISP Implementation**:

```rust
// BAD: Fat interface (AVOID)
// ❌ trait ProjectManager {
//     fn create(&self) -> Project;
//     fn save(&self) -> Result<()>;
//     fn find(&self) -> Option<Project>;
//     fn analyze(&self) -> AnalysisResult;
//     fn validate(&self) -> ValidationResult;
//     fn export(&self) -> ExportedData;
//     fn import(&self) -> Result<()>;
// }

// GOOD: Segregated interfaces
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

pub trait ProjectValidator {
    fn validate(&self, project: &Project) -> Result<ValidationResult, DomainError>;
}

// Client depends only on what it needs
pub struct AnalyzeProjectUseCase<A: ProjectAnalyzer, P: ProjectPersistence> {
    analyzer: A,
    persistence: P,
}
```

**DIP Implementation**:

```rust
// Application service depends on abstraction, NOT concrete implementation
pub struct ProjectService {
    repository: Arc<dyn ProjectRepository>,      // Trait object
    validation: Arc<dyn ValidationService>,       // Trait object
    analyzer: Arc<dyn AnalysisService>,          // Trait object
}

impl ProjectService {
    // Constructor injection
    pub fn new(
        repository: Arc<dyn ProjectRepository>,
        validation: Arc<dyn ValidationService>,
        analyzer: Arc<dyn AnalysisService>,
    ) -> Self {
        Self { repository, validation, analyzer }
    }
}

// Infrastructure layer provides concrete implementations
pub struct SurrealProjectRepository { /* ... */ }
impl ProjectRepository for SurrealProjectRepository { /* ... */ }

pub struct InMemoryProjectRepository { /* ... */ }
impl ProjectRepository for InMemoryProjectRepository { /* ... */ }

// DI Container wires everything together
container.register(SurrealProjectRepository::new(db_path).await? as Arc<dyn ProjectRepository>);
```

**Automated Enforcement**:

```toml
# .cargo/config.toml
[build]
rustflags = ["-D", "warnings"]

# clippy.toml
cognitive-complexity-threshold = 10
too-many-lines-threshold = 500
type-complexity-threshold = 250

# deny.toml
[advisories]
vulnerability = "deny"
unmaintained = "warn"

[bans]
multiple-versions = "deny"
```

---

### 1.3 Dependency Injection Architecture

#### Requirements

**User Story**: As a developer, I want comprehensive DI so that all dependencies are testable and configurable.

**Acceptance Criteria**:

1. THE System SHALL use a DI container for ALL service resolution
2. ALL Services SHALL be registered with explicit lifetimes (Singleton, Scoped, Transient)
3. ALL Dependencies SHALL be injected via constructors
4. NO Component SHALL use `new()` for service instantiation (except value objects and builders)
5. THE DI_Container SHALL support three lifetimes with clear semantics
6. THE DI_Container SHALL provide type-safe service resolution
7. WHEN a service is not registered, THE Container SHALL return clear error message
8. THE System SHALL achieve 100% DI coverage for application and infrastructure layers

#### Design

**Container Interface**:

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
        // Try singleton first
        if let Some(instance) = self.singletons.get(&TypeId::of::<T>()) {
            return instance.clone().downcast::<T>()
                .map_err(|_| ContainerError::TypeMismatch(std::any::type_name::<T>()));
        }

        // Try scoped factory
        if let Some(factory) = self.scoped_factories.get(&TypeId::of::<T>()) {
            return factory().downcast::<T>()
                .map_err(|_| ContainerError::TypeMismatch(std::any::type_name::<T>()));
        }

        // Try transient factory
        if let Some(factory) = self.transient_factories.get(&TypeId::of::<T>()) {
            return factory().downcast::<T>()
                .map_err(|_| ContainerError::TypeMismatch(std::any::type_name::<T>()));
        }

        Err(ContainerError::ServiceNotRegistered(std::any::type_name::<T>()))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ContainerError {
    #[error("Service not registered: {0}")]
    ServiceNotRegistered(&'static str),
    
    #[error("Type mismatch for service: {0}")]
    TypeMismatch(&'static str),
}
```

**Lifetime Semantics**:

| Lifetime | Created | Lifetime Scope | Use Cases |
|----------|---------|----------------|-----------|
| **Singleton** | Once at registration | Application lifetime | Database pools, configuration, stateless services |
| **Scoped** | Once per scope | Request/session | Request handlers, transaction contexts |
| **Transient** | Every resolution | Per-resolution | Lightweight factories, builders |

**Container Configuration**:

```rust
// crates/ricecoder-cli/src/main.rs

pub async fn configure_container() -> ServiceContainer {
    let mut container = ServiceContainer::new();

    // Infrastructure - Singletons
    let db = initialize_database(Path::new("./data/ricecoder.db")).await
        .expect("Failed to initialize database");
    container.register_singleton(db);

    // Repositories - Singletons (stateless)
    let db_ref = container.resolve::<Surreal<RocksDb>>().unwrap();
    container.register_singleton(
        Arc::new(SurrealProjectRepository::new_with_db(db_ref)) 
            as Arc<dyn ProjectRepository>
    );
    
    container.register_singleton(
        Arc::new(SurrealSessionRepository::new_with_db(db_ref)) 
            as Arc<dyn SessionRepository>
    );

    // Providers - Singletons
    let openai_config = load_openai_config();
    container.register_singleton(
        Arc::new(OpenAIProvider::new(openai_config)) 
            as Arc<dyn AiProvider>
    );

    // Domain Services - Singletons (stateless)
    container.register_singleton(
        Arc::new(ValidationServiceImpl::new()) 
            as Arc<dyn ValidationService>
    );

    // Application Services - Scoped (per-request state)
    container.register_scoped(|| {
        let repo = container.resolve::<dyn ProjectRepository>().unwrap();
        let validator = container.resolve::<dyn ValidationService>().unwrap();
        let analyzer = container.resolve::<dyn AnalysisService>().unwrap();
        
        ProjectService::new(repo, validator, analyzer)
    });

    container
}
```

**Usage Example**:

```rust
// crates/ricecoder-cli/src/commands/analyze.rs

pub async fn execute_analyze_command(
    container: &ServiceContainer,
    project_id: ProjectId,
) -> Result<(), CommandError> {
    // Resolve service from container
    let project_service = container.resolve::<ProjectService>()?;
    
    // Use service (dependencies automatically injected)
    let result = project_service.analyze_project(project_id).await?;
    
    println!("Analysis complete: {:?}", result);
    Ok(())
}
```

**Testing Support**:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_project_service_with_mocks() {
        let mut container = ServiceContainer::new();
        
        // Register mock implementations
        container.register_singleton(
            Arc::new(MockProjectRepository::new()) 
                as Arc<dyn ProjectRepository>
        );
        
        container.register_singleton(
            Arc::new(MockValidationService::new()) 
                as Arc<dyn ValidationService>
        );
        
        // Resolve and test
        let service = container.resolve::<ProjectService>().unwrap();
        let result = service.create_project(cmd).await;
        
        assert!(result.is_ok());
    }
}
```

---

> **Navigation**: [Introduction](spec-introduction.md) | [Index](spec.md) | [Next: Domain Layer](spec-02-domain-layer.md) | [Appendix](spec-appendix.md)
