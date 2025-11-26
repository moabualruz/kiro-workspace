# Module Interfaces - Public API Documentation

## Overview

This document provides comprehensive documentation of all public module interfaces in the layered architecture. Each module defines a clear public API that specifies all exported types and functions.

## Domain Layer Module Interfaces

### `domain::entities`

**Purpose**: Define domain entities with identity and lifecycle.

**Public Types**:
- `Workspace` - Represents a workspace entity
- `Project` - Represents a project entity
- `Template` - Represents a template entity

**Public Functions**:
- `Workspace::new(id: String, name: String) -> Result<Self>` - Create a new workspace
- `Workspace::id(&self) -> &str` - Get workspace ID
- `Workspace::name(&self) -> &str` - Get workspace name
- `Workspace::validate(&self) -> Result<()>` - Validate workspace invariants
- `Project::new(id: String, workspace_id: String, name: String) -> Result<Self>` - Create a new project
- `Project::id(&self) -> &str` - Get project ID
- `Project::workspace_id(&self) -> &str` - Get parent workspace ID
- `Project::name(&self) -> &str` - Get project name
- `Project::validate(&self) -> Result<()>` - Validate project invariants
- `Template::new(id: String, project_id: String, name: String) -> Result<Self>` - Create a new template
- `Template::id(&self) -> &str` - Get template ID
- `Template::project_id(&self) -> &str` - Get parent project ID
- `Template::name(&self) -> &str` - Get template name
- `Template::validate(&self) -> Result<()>` - Validate template invariants

**Usage Example**:
```rust
use workspace_tools::domain::entities::{Workspace, Project, Template};

// Create a workspace
let workspace = Workspace::new(
    "ws-1".to_string(),
    "My Workspace".to_string()
)?;

// Create a project
let project = Project::new(
    "proj-1".to_string(),
    workspace.id().to_string(),
    "My Project".to_string()
)?;

// Create a template
let template = Template::new(
    "tmpl-1".to_string(),
    project.id().to_string(),
    "My Template".to_string()
)?;

// Validate entities
workspace.validate()?;
project.validate()?;
template.validate()?;
```

**Stability**: Stable - Public API is unlikely to change

### `domain::value_objects`

**Purpose**: Define immutable value objects representing domain concepts.

**Public Types**:
- `Identity` - Type-safe identifier
- `Namespace` - Namespace value object
- `Version` - Semantic version value object

**Public Functions**:
- `Identity::new(value: String) -> Result<Self>` - Create a new identity
- `Identity::as_str(&self) -> &str` - Get identity as string
- `Namespace::new(value: String) -> Result<Self>` - Create a new namespace
- `Namespace::as_str(&self) -> &str` - Get namespace as string
- `Version::new(major: u32, minor: u32, patch: u32) -> Self` - Create a new version
- `Version::major(&self) -> u32` - Get major version
- `Version::minor(&self) -> u32` - Get minor version
- `Version::patch(&self) -> u32` - Get patch version
- `Version::parse(s: &str) -> Result<Self>` - Parse version from string
- `Version::to_string(&self) -> String` - Convert version to string

**Usage Example**:
```rust
use workspace_tools::domain::value_objects::{Identity, Namespace, Version};

// Create value objects
let id = Identity::new("user-123".to_string())?;
let ns = Namespace::new("my-namespace".to_string())?;
let version = Version::new(1, 2, 3);

// Access values
assert_eq!(id.as_str(), "user-123");
assert_eq!(ns.as_str(), "my-namespace");
assert_eq!(version.major(), 1);
assert_eq!(version.minor(), 2);
assert_eq!(version.patch(), 3);

// Parse version
let parsed = Version::parse("1.2.3")?;
assert_eq!(parsed, version);
```

**Stability**: Stable - Public API is unlikely to change

### `domain::events`

**Purpose**: Define domain events representing significant business occurrences.

**Public Types**:
- `DomainEvent` - Base trait for domain events
- `WorkspaceCreatedEvent` - Event when workspace is created
- `ProjectCreatedEvent` - Event when project is created
- `TemplateCreatedEvent` - Event when template is created

**Public Functions**:
- `DomainEvent::event_type(&self) -> &'static str` - Get event type name
- `DomainEvent::timestamp(&self) -> DateTime<Utc>` - Get event timestamp
- `DomainEvent::aggregate_id(&self) -> &str` - Get aggregate ID

**Usage Example**:
```rust
use workspace_tools::domain::events::{DomainEvent, WorkspaceCreatedEvent};

// Create an event
let event = WorkspaceCreatedEvent {
    workspace_id: "ws-1".to_string(),
    name: "My Workspace".to_string(),
    timestamp: chrono::Utc::now(),
};

// Access event properties
assert_eq!(event.event_type(), "WorkspaceCreated");
assert_eq!(event.aggregate_id(), "ws-1");
```

**Stability**: Stable - Public API is unlikely to change

### `domain::repositories`

**Purpose**: Define repository trait interfaces for data access.

**Public Types**:
- `WorkspaceRepository` - Interface for workspace persistence
- `ProjectRepository` - Interface for project persistence
- `TemplateRepository` - Interface for template persistence

**Public Functions**:
- `WorkspaceRepository::find_by_id(&self, id: &str) -> Result<Workspace>` - Find workspace by ID
- `WorkspaceRepository::save(&mut self, workspace: &Workspace) -> Result<()>` - Save workspace
- `WorkspaceRepository::delete(&mut self, id: &str) -> Result<()>` - Delete workspace
- `WorkspaceRepository::list(&self) -> Result<Vec<Workspace>>` - List all workspaces
- Similar methods for `ProjectRepository` and `TemplateRepository`

**Usage Example**:
```rust
use workspace_tools::domain::repositories::WorkspaceRepository;

// Use repository (implementation provided by infrastructure layer)
let workspace = repository.find_by_id("ws-1")?;
repository.save(&workspace)?;
repository.delete("ws-1")?;
let all = repository.list()?;
```

**Stability**: Stable - Public API is unlikely to change

## Infrastructure Layer Module Interfaces

### `infrastructure::repositories`

**Purpose**: Implement repository trait interfaces for data persistence.

**Public Types**:
- `WorkspaceRepositoryImpl` - Workspace repository implementation
- `ProjectRepositoryImpl` - Project repository implementation
- `TemplateRepositoryImpl` - Template repository implementation

**Public Functions**:
- `WorkspaceRepositoryImpl::new(db: Arc<Database>) -> Self` - Create repository
- Implements all methods from `WorkspaceRepository` trait
- Similar for `ProjectRepositoryImpl` and `TemplateRepositoryImpl`

**Usage Example**:
```rust
use workspace_tools::infrastructure::repositories::WorkspaceRepositoryImpl;
use std::sync::Arc;

// Create repository implementation
let db = Arc::new(Database::new()?);
let mut repository = WorkspaceRepositoryImpl::new(db);

// Use as repository
let workspace = repository.find_by_id("ws-1")?;
repository.save(&workspace)?;
```

**Stability**: Stable - Public API is unlikely to change

### `infrastructure::persistence`

**Purpose**: Manage database connections and persistence mechanisms.

**Public Types**:
- `DatabaseConnection` - Database connection abstraction
- `ConnectionPool` - Connection pooling
- `Migration` - Database migration definition

**Public Functions**:
- `DatabaseConnection::new(config: &Configuration) -> Result<Self>` - Create connection
- `ConnectionPool::new(size: usize) -> Result<Self>` - Create connection pool
- `Migration::new(version: u32, name: String, sql: String) -> Self` - Create migration

**Usage Example**:
```rust
use workspace_tools::infrastructure::persistence::{DatabaseConnection, ConnectionPool};

// Create connection pool
let pool = ConnectionPool::new(10)?;

// Get connection from pool
let conn = pool.get_connection()?;
```

**Stability**: Stable - Public API is unlikely to change

## Application Layer Module Interfaces

### `application::commands`

**Purpose**: Define command types representing requests to perform actions.

**Public Types**:
- `CreateUserCommand` - Command to create a user
- `CreateProjectCommand` - Command to create a project
- `CreateTemplateCommand` - Command to create a template

**Public Functions**:
- Command constructors and accessors

**Usage Example**:
```rust
use workspace_tools::application::commands::CreateUserCommand;

// Create command
let command = CreateUserCommand::new(
    "user-1".to_string(),
    "user@example.com".to_string(),
    "John Doe".to_string(),
);
```

**Stability**: Stable - Public API is unlikely to change

### `application::handlers`

**Purpose**: Implement command and query handlers.

**Public Types**:
- `CreateUserHandler` - Handler for create user command
- `GetUserHandler` - Handler for get user query
- `ListProjectsHandler` - Handler for list projects query

**Public Functions**:
- `CreateUserHandler::new(repository: Arc<dyn UserRepository>, event_bus: Arc<EventBus>) -> Self`
- `CreateUserHandler::handle(&self, command: CreateUserCommand) -> Result<User>`
- Similar for other handlers

**Usage Example**:
```rust
use workspace_tools::application::handlers::CreateUserHandler;

// Create handler with dependencies
let handler = CreateUserHandler::new(repository, event_bus);

// Execute command
let user = handler.handle(command)?;
```

**Stability**: Stable - Public API is unlikely to change

### `application::command_bus`

**Purpose**: Dispatch commands to handlers.

**Public Types**:
- `CommandBus` - Command dispatcher

**Public Functions**:
- `CommandBus::new() -> Self` - Create command bus
- `CommandBus::register<C, H>(&mut self, handler: H)` - Register command handler
- `CommandBus::dispatch<C>(&self, command: C) -> Result<C::Response>` - Dispatch command

**Usage Example**:
```rust
use workspace_tools::application::CommandBus;

// Create and configure command bus
let mut bus = CommandBus::new();
bus.register(create_user_handler);
bus.register(create_project_handler);

// Dispatch commands
let result = bus.dispatch(command)?;
```

**Stability**: Stable - Public API is unlikely to change

### `application::event_bus`

**Purpose**: Publish domain events to subscribers.

**Public Types**:
- `EventBus` - Event dispatcher

**Public Functions**:
- `EventBus::new() -> Self` - Create event bus
- `EventBus::subscribe<E, H>(&mut self, handler: H)` - Subscribe to events
- `EventBus::publish<E>(&self, event: &E) -> Result<()>` - Publish event

**Usage Example**:
```rust
use workspace_tools::application::EventBus;

// Create and configure event bus
let mut bus = EventBus::new();
bus.subscribe(user_created_listener);
bus.subscribe(project_created_listener);

// Publish events
bus.publish(&event)?;
```

**Stability**: Stable - Public API is unlikely to change

## Interface Layer Module Interfaces

### `interface::cli`

**Purpose**: Implement command-line interface.

**Public Types**:
- `CliCommand` - CLI command trait
- Concrete CLI command implementations

**Public Functions**:
- `CliCommand::execute(&self, args: &[String]) -> Result<()>` - Execute CLI command

**Usage Example**:
```rust
use workspace_tools::interface::cli::CliCommand;

// Execute CLI command
let command = CreateUserCliCommand::new(handler);
command.execute(&["user-1", "user@example.com", "John Doe"])?;
```

**Stability**: Stable - Public API is unlikely to change

### `interface::error_handler`

**Purpose**: Convert errors to user-friendly messages.

**Public Types**:
- `ErrorHandler` - Error conversion service

**Public Functions**:
- `ErrorHandler::format_error(&self, error: ApplicationError) -> String` - Format error message

**Usage Example**:
```rust
use workspace_tools::interface::error_handler::ErrorHandler;

// Format error for user
let handler = ErrorHandler::new();
let message = handler.format_error(error);
println!("{}", message);
```

**Stability**: Stable - Public API is unlikely to change

### `interface::event_listeners`

**Purpose**: Listen to domain events and trigger side effects.

**Public Types**:
- `EventListener` - Event listener trait
- Concrete event listener implementations

**Public Functions**:
- `EventListener::on_event(&self, event: &DomainEvent) -> Result<()>` - Handle event

**Usage Example**:
```rust
use workspace_tools::interface::event_listeners::EventListener;

// Create event listener
let listener = UserCreatedListener::new();

// Subscribe to events
event_bus.subscribe(listener);
```

**Stability**: Stable - Public API is unlikely to change

## Module Re-Export Pattern

Each layer's `mod.rs` re-exports public types for simplified imports:

```rust
// src/domain/mod.rs
pub mod entities;
pub mod value_objects;
pub mod aggregates;
pub mod events;
pub mod services;
pub mod repositories;

// Re-export commonly used types
pub use entities::{Workspace, Project, Template};
pub use value_objects::{Identity, Namespace, Version};
pub use events::DomainEvent;
pub use repositories::{WorkspaceRepository, ProjectRepository, TemplateRepository};

// Prelude for convenience imports
pub mod prelude {
    pub use super::{
        entities::*, value_objects::*, aggregates::*, events::*, services::*, repositories::*,
    };
}
```

This enables clean imports:
- `use workspace_tools::domain::{Workspace, Email};`
- `use workspace_tools::domain::prelude::*;`

## Versioning and Stability

### Stability Levels

- **Stable**: Public API is unlikely to change; safe to depend on
- **Experimental**: Public API may change; use with caution
- **Deprecated**: Public API will be removed; migrate to alternative

### Version Guarantees

- **Major Version**: Breaking changes to public APIs
- **Minor Version**: New features; backward compatible
- **Patch Version**: Bug fixes; backward compatible

## Migration Guides

### When APIs Change

If a public API changes, a migration guide is provided:

1. **Deprecation Notice**: Old API is marked as deprecated
2. **Migration Guide**: Instructions for updating code
3. **Transition Period**: Time to migrate (typically 1-2 releases)
4. **Removal**: Old API is removed in next major version

### Example Migration

```rust
// Old API (deprecated)
let workspace = Workspace::new_with_defaults("ws-1")?;

// New API (recommended)
let workspace = Workspace::new("ws-1".to_string(), "Default Workspace".to_string())?;
```

## Related Documentation

- [ARCHITECTURE.md](./ARCHITECTURE.md) - Overall architecture and dependency rules
- [SEPARATION_OF_CONCERNS.md](./SEPARATION_OF_CONCERNS.md) - Module responsibilities
- [Rust Module Organization](../../.kiro/steering/rust-module-organization.md)
- [Architecture Standards](../../.kiro/steering/architecture-standards.md)
