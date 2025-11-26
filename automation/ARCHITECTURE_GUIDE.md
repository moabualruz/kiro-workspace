# Layered Architecture Guide

## Overview

This guide provides a comprehensive overview of the automation system's layered architecture, including layer responsibilities, module organization, dependency rules, and migration guidance for developers.

## Quick Start

### For New Developers

1. Read [Layer Responsibilities](#layer-responsibilities) to understand the four-layer architecture
2. Review [Module Organization](#module-organization) to see how code is organized
3. Check [Dependency Rules](#dependency-rules) to understand what can depend on what
4. See [Common Patterns](#common-patterns) for examples of how to implement features

### For Migrating Code

1. Identify which layer your code belongs to (see [Layer Classification](#layer-classification))
2. Move code to the appropriate layer directory
3. Update imports to use the new module paths
4. Verify no upward dependencies are created
5. Run `cargo build` to verify the migration

## Architecture Overview

The automation system uses a four-layer architecture that separates concerns and enforces dependency boundaries:

```
┌─────────────────────────────────────────────────────────┐
│ Presentation Layer (Interface)                          │
│ - CLI command parsing and execution                     │
│ - Response formatting and output                        │
│ - User interaction orchestration                        │
│ - Error presentation to users                           │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Application Layer                                       │
│ - Use case orchestration                                │
│ - Command/Query handling                                │
│ - Transaction boundaries                                │
│ - Application-level validation                          │
│ - Command bus and event bus coordination                │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Infrastructure Layer                                    │
│ - Repository implementations                            │
│ - External service adapters                             │
│ - Data persistence (database, file system)              │
│ - Caching and performance optimization                  │
│ - Configuration management                              │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Domain Layer                                            │
│ - Core business logic and rules                         │
│ - Domain entities and aggregates                        │
│ - Value objects and domain events                       │
│ - Repository trait definitions                          │
│ - No external dependencies                              │
└─────────────────────────────────────────────────────────┘
```

**Key Principle**: Dependencies flow only downward. No layer may depend on layers above it.

## Layer Responsibilities

### Domain Layer

**Location**: `src/domain/`

**Purpose**: Encapsulate core business logic and domain knowledge.

**Responsibility**: Define what the system does from a business perspective.

**What belongs here**:
- Domain entities (Workspace, Project, Template)
- Value objects (Identity, Namespace, Version)
- Domain events (WorkspaceCreatedEvent, ProjectCreatedEvent)
- Domain services (stateless business logic)
- Repository interfaces (trait definitions only)

**What does NOT belong here**:
- Database implementations
- HTTP clients or external service calls
- CLI command parsing
- Response formatting
- Configuration management

**Key Characteristics**:
- No external dependencies (only standard library)
- Pure business logic with no framework coupling
- Comprehensive validation of domain invariants
- Clear, expressive types that make invalid states unrepresentable

**Example**:
```rust
// src/domain/entities/workspace.rs
pub struct Workspace {
    id: Identity,
    name: String,
    created_at: DateTime<Utc>,
}

impl Workspace {
    pub fn create(id: Identity, name: String) -> Result<Self> {
        if name.is_empty() {
            return Err(DomainError::InvalidWorkspaceName);
        }
        Ok(Self {
            id,
            name,
            created_at: Utc::now(),
        })
    }
}
```

### Infrastructure Layer

**Location**: `src/infrastructure/`

**Purpose**: Implement technical concerns and external integrations.

**Responsibility**: Handle how the system persists data and integrates with external systems.

**What belongs here**:
- Repository implementations (concrete implementations of domain traits)
- Database connection management
- External service adapters (API clients, file system access)
- Caching implementations
- Configuration loading

**What does NOT belong here**:
- Business logic (belongs in domain)
- Use case orchestration (belongs in application)
- CLI command parsing (belongs in interface)
- Domain entity definitions (belongs in domain)

**Key Characteristics**:
- Implements domain repository interfaces
- Isolates technology-specific code
- Provides clean abstractions for external services
- Handles infrastructure failures gracefully

**Example**:
```rust
// src/infrastructure/repositories/workspace_repository_impl.rs
pub struct WorkspaceRepositoryImpl {
    db: Arc<Database>,
}

impl WorkspaceRepository for WorkspaceRepositoryImpl {
    fn find_by_id(&self, id: &Identity) -> Result<Workspace> {
        // Database query implementation
    }
    
    fn save(&mut self, workspace: &Workspace) -> Result<()> {
        // Database save implementation
    }
}
```

### Application Layer

**Location**: `src/application/`

**Purpose**: Orchestrate business processes and coordinate between layers.

**Responsibility**: Define how the system uses domain logic to fulfill user requests.

**What belongs here**:
- Command types (CreateWorkspaceCommand, CreateProjectCommand)
- Query types (GetWorkspaceQuery, ListProjectsQuery)
- Command handlers (orchestrate domain logic)
- Query handlers (retrieve and transform data)
- Application services (coordinate operations)
- Command bus and event bus

**What does NOT belong here**:
- Business logic (belongs in domain)
- Database implementations (belongs in infrastructure)
- CLI command parsing (belongs in interface)
- Response formatting (belongs in interface)

**Key Characteristics**:
- Orchestrates domain logic without implementing business rules
- Uses dependency injection for infrastructure access
- Defines clear command/query contracts
- Handles transactions and error recovery

**Example**:
```rust
// src/application/handlers/create_workspace_handler.rs
pub struct CreateWorkspaceHandler {
    repository: Arc<dyn WorkspaceRepository>,
    event_bus: Arc<EventBus>,
}

impl CreateWorkspaceHandler {
    pub fn handle(&self, command: CreateWorkspaceCommand) -> Result<Workspace> {
        let workspace = Workspace::create(command.id, command.name)?;
        self.repository.save(&workspace)?;
        
        for event in workspace.take_events() {
            self.event_bus.publish(&event)?;
        }
        
        Ok(workspace)
    }
}
```

### Presentation Layer (Interface)

**Location**: `src/interface/`

**Purpose**: Handle user interaction and external communication.

**Responsibility**: Define how users interact with the system.

**What belongs here**:
- CLI command definitions
- Command-line argument parsing
- Response formatting and output
- Error message formatting
- Event listeners for side effects

**What does NOT belong here**:
- Business logic (belongs in domain)
- Use case orchestration (belongs in application)
- Database implementations (belongs in infrastructure)
- Domain entity definitions (belongs in domain)

**Key Characteristics**:
- Minimal business logic (delegate to application layer)
- Clear separation between input parsing and processing
- Consistent error handling and reporting
- User-friendly output formatting

**Example**:
```rust
// src/interface/cli/commands/create_workspace_command.rs
pub struct CreateWorkspaceCliCommand {
    handler: Arc<CreateWorkspaceHandler>,
}

impl CreateWorkspaceCliCommand {
    pub fn execute(&self, args: &[String]) -> Result<()> {
        let id = args.get(0).ok_or(CliError::MissingArgument)?;
        let name = args.get(1).ok_or(CliError::MissingArgument)?;
        
        let command = CreateWorkspaceCommand::new(
            Identity::new(id.clone())?,
            name.clone(),
        );
        
        let workspace = self.handler.handle(command)?;
        println!("Created workspace: {}", workspace.name());
        Ok(())
    }
}
```

## Module Organization

### Domain Layer Structure

```
src/domain/
├── entities/
│   ├── mod.rs              # Re-exports all entity types
│   ├── entity.rs           # Base entity trait
│   ├── workspace.rs        # Workspace entity
│   ├── project.rs          # Project entity
│   └── template.rs         # Template entity
├── value_objects/
│   ├── mod.rs              # Re-exports all value object types
│   ├── identity.rs         # Type-safe identifier
│   ├── namespace.rs        # Namespace value object
│   └── version.rs          # Semantic version
├── aggregates/
│   ├── mod.rs              # Re-exports all aggregate types
│   └── workspace_aggregate.rs  # Workspace aggregate root
├── events/
│   ├── mod.rs              # Re-exports all event types
│   ├── domain_event.rs     # Base domain event trait
│   ├── workspace_events.rs # Workspace-related events
│   ├── project_events.rs   # Project-related events
│   └── template_events.rs  # Template-related events
├── services/
│   ├── mod.rs              # Re-exports all service types
│   └── validation_service.rs   # Domain validation service
├── repositories/
│   ├── mod.rs              # Re-exports all repository traits
│   ├── error.rs            # Repository error types
│   ├── workspace_repository.rs # Workspace repository trait
│   ├── project_repository.rs   # Project repository trait
│   └── template_repository.rs  # Template repository trait
├── mod.rs                  # Layer re-exports
├── prelude.rs              # Convenience imports
└── DEPENDENCY_RULES.md     # Dependency enforcement rules
```

### Infrastructure Layer Structure

```
src/infrastructure/
├── repositories/
│   ├── mod.rs              # Re-exports all repository implementations
│   ├── workspace_repository_impl.rs
│   ├── project_repository_impl.rs
│   └── template_repository_impl.rs
├── persistence/
│   ├── mod.rs              # Re-exports persistence types
│   ├── database.rs         # Database connection
│   ├── migrations.rs       # Database migrations
│   └── connection_pool.rs  # Connection pooling
├── adapters/
│   ├── mod.rs              # Re-exports adapter types
│   └── external_api_adapter.rs
├── cache/
│   ├── mod.rs              # Re-exports cache types
│   └── cache_manager.rs
├── config/
│   ├── mod.rs              # Re-exports configuration types
│   └── configuration.rs
└── mod.rs                  # Layer re-exports
```

### Application Layer Structure

```
src/application/
├── commands/
│   ├── mod.rs              # Re-exports all command types
│   ├── create_workspace_command.rs
│   ├── create_project_command.rs
│   └── create_template_command.rs
├── queries/
│   ├── mod.rs              # Re-exports all query types
│   ├── get_workspace_query.rs
│   ├── list_projects_query.rs
│   └── list_templates_query.rs
├── handlers/
│   ├── mod.rs              # Re-exports all handler types
│   ├── command_handlers/
│   │   ├── mod.rs
│   │   ├── create_workspace_handler.rs
│   │   ├── create_project_handler.rs
│   │   └── create_template_handler.rs
│   └── query_handlers/
│       ├── mod.rs
│       ├── get_workspace_handler.rs
│       ├── list_projects_handler.rs
│       └── list_templates_handler.rs
├── dtos/
│   ├── mod.rs              # Re-exports all DTO types
│   ├── workspace_dto.rs
│   ├── project_dto.rs
│   └── template_dto.rs
├── services/
│   ├── mod.rs              # Re-exports all service types
│   └── application_service.rs
├── command_bus.rs          # Command dispatcher
├── event_bus.rs            # Event dispatcher
└── mod.rs                  # Layer re-exports
```

### Interface Layer Structure

```
src/interface/
├── cli/
│   ├── mod.rs              # Re-exports all CLI types
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── create_workspace_command.rs
│   │   ├── create_project_command.rs
│   │   └── create_template_command.rs
│   ├── parsers/
│   │   ├── mod.rs
│   │   └── argument_parser.rs
│   └── formatters/
│       ├── mod.rs
│       └── output_formatter.rs
├── error_handler/
│   ├── mod.rs              # Re-exports error handler types
│   └── error_handler.rs
├── event_listeners/
│   ├── mod.rs              # Re-exports event listener types
│   └── domain_event_listener.rs
├── integration/
│   ├── mod.rs              # Re-exports integration types
│   └── application_context.rs  # Dependency injection
└── mod.rs                  # Layer re-exports
```

## Dependency Rules

### Rule 1: Unidirectional Dependencies

**Statement**: Dependencies MUST flow only downward. No layer may depend on layers above it.

**Allowed Dependencies**:
- Presentation → Application, Domain, Infrastructure
- Application → Domain, Infrastructure
- Infrastructure → Domain
- Domain → (nothing, only standard library)

**Forbidden Dependencies**:
- Domain → Infrastructure, Application, Presentation
- Infrastructure → Application, Presentation
- Application → Presentation

**Enforcement**: Rust's module visibility system prevents upward dependencies at compile time.

### Rule 2: Single Layer Classification

**Statement**: Each module SHALL belong to exactly one architectural layer.

**Verification**:
- Each module is located in exactly one layer directory
- No module contains logic from multiple layers
- Module responsibilities are clearly documented

### Rule 3: Module Visibility

**Statement**: Each layer controls what is exported to higher layers through re-exports.

**Implementation**:
- Domain layer: All types are `pub` (no external dependencies to hide)
- Infrastructure layer: Repository implementations are `pub`, internal details are `pub(crate)`
- Application layer: Handlers and services are `pub`, internal state is `pub(crate)`
- Interface layer: CLI commands are `pub`, internal parsing is `pub(crate)`

## Common Patterns

### Pattern 1: Creating a New Feature

When adding a new feature, follow this pattern:

1. **Define domain entities** in `src/domain/entities/`
   - Create entity with validation
   - Define invariants

2. **Define domain events** in `src/domain/events/`
   - Create event types
   - Include aggregate ID and timestamp

3. **Define repository interface** in `src/domain/repositories/`
   - Create trait with CRUD operations
   - Define error types

4. **Implement repository** in `src/infrastructure/repositories/`
   - Implement domain repository trait
   - Handle database operations

5. **Create command** in `src/application/commands/`
   - Define command type with parameters
   - Include validation

6. **Create command handler** in `src/application/handlers/command_handlers/`
   - Orchestrate domain logic
   - Use dependency injection
   - Publish domain events

7. **Create CLI command** in `src/interface/cli/commands/`
   - Parse arguments
   - Delegate to handler
   - Format output

### Pattern 2: Dependency Injection

All external dependencies are injected through constructor parameters:

```rust
pub struct CreateWorkspaceHandler {
    repository: Arc<dyn WorkspaceRepository>,
    event_bus: Arc<EventBus>,
}

impl CreateWorkspaceHandler {
    pub fn new(
        repository: Arc<dyn WorkspaceRepository>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            repository,
            event_bus,
        }
    }
}
```

### Pattern 3: Module Re-Exports

Each layer's `mod.rs` re-exports public types for simplified imports:

```rust
// src/domain/mod.rs
pub mod entities;
pub mod value_objects;
pub mod events;
pub mod repositories;

pub use entities::{Workspace, Project, Template};
pub use value_objects::{Identity, Namespace, Version};
pub use events::DomainEvent;
pub use repositories::{WorkspaceRepository, ProjectRepository};

pub mod prelude {
    pub use super::*;
}
```

This enables clean imports:
- `use crate::domain::{Workspace, Identity};`
- `use crate::domain::prelude::*;`

## Layer Classification

### How to Classify Code

When deciding which layer code belongs to, ask these questions:

1. **Is it core business logic?** → Domain Layer
   - Examples: Entity validation, business rules, domain events

2. **Is it orchestrating use cases?** → Application Layer
   - Examples: Command handlers, query handlers, application services

3. **Is it handling persistence or external services?** → Infrastructure Layer
   - Examples: Database queries, API calls, configuration loading

4. **Is it handling user interaction?** → Presentation Layer
   - Examples: CLI commands, response formatting, error messages

### Classification Examples

| Code | Layer | Reason |
|------|-------|--------|
| `Workspace::create()` validation | Domain | Core business logic |
| `WorkspaceRepository` trait | Domain | Repository interface definition |
| `WorkspaceRepositoryImpl` | Infrastructure | Repository implementation |
| `CreateWorkspaceCommand` | Application | Command definition |
| `CreateWorkspaceHandler` | Application | Command orchestration |
| `CreateWorkspaceCliCommand` | Interface | CLI command |
| `Database::query()` | Infrastructure | Database access |
| `ErrorHandler::format()` | Interface | Error formatting |

## Migration Guide

### Migrating Existing Code

If you have code that needs to be moved to the layered architecture:

1. **Identify the layer** using the classification questions above
2. **Create the module** in the appropriate layer directory
3. **Move the code** to the new location
4. **Update imports** in all files that reference the moved code
5. **Verify no upward dependencies** are created
6. **Run `cargo build`** to verify the migration

### Example Migration

**Before** (code in `src/core/workspace.rs`):
```rust
pub struct Workspace { ... }
pub fn create_workspace(name: String) -> Result<Workspace> { ... }
pub fn save_workspace(workspace: &Workspace) -> Result<()> { ... }
```

**After** (split into layers):

Domain layer (`src/domain/entities/workspace.rs`):
```rust
pub struct Workspace { ... }
impl Workspace {
    pub fn create(name: String) -> Result<Self> { ... }
}
```

Domain layer (`src/domain/repositories/workspace_repository.rs`):
```rust
pub trait WorkspaceRepository {
    fn save(&mut self, workspace: &Workspace) -> Result<()>;
}
```

Infrastructure layer (`src/infrastructure/repositories/workspace_repository_impl.rs`):
```rust
pub struct WorkspaceRepositoryImpl { ... }
impl WorkspaceRepository for WorkspaceRepositoryImpl {
    fn save(&mut self, workspace: &Workspace) -> Result<()> { ... }
}
```

### Updating Imports

After moving code, update all imports:

**Before**:
```rust
use crate::core::workspace::{Workspace, create_workspace, save_workspace};
```

**After**:
```rust
use crate::domain::entities::Workspace;
use crate::domain::repositories::WorkspaceRepository;
use crate::infrastructure::repositories::WorkspaceRepositoryImpl;
```

Or using re-exports:
```rust
use crate::domain::{Workspace, WorkspaceRepository};
use crate::infrastructure::repositories::WorkspaceRepositoryImpl;
```

## Verification Checklist

Before considering the architecture complete:

- [ ] All code is classified into exactly one layer
- [ ] No upward dependencies exist (verified by `cargo build`)
- [ ] All public modules have re-exports in `mod.rs`
- [ ] All public types are documented with examples
- [ ] Module cohesion is 80%+ for all modules
- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo test --all` passes
- [ ] All existing tests pass without modification
- [ ] No cross-layer dependencies exist in codebase

## Related Documentation

- [ARCHITECTURE.md](./src/ARCHITECTURE.md) - Dependency rules and enforcement
- [MODULE_INTERFACES.md](./src/MODULE_INTERFACES.md) - Public API documentation
- [SEPARATION_OF_CONCERNS.md](./src/SEPARATION_OF_CONCERNS.md) - Module responsibilities
- [Rust Module Organization](../.kiro/steering/rust-module-organization.md)
- [Architecture Standards](../.kiro/steering/architecture-standards.md)

