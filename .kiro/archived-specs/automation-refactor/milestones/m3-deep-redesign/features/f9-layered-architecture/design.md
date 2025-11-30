# Design: M3.F9 - Modular Layered Architecture

## Overview

Feature F9 implements the foundational layered architecture for the automation system. This design establishes four distinct architectural layers (presentation, application, domain, and infrastructure) with clear separation of concerns, enforced dependency boundaries, and well-defined module interfaces. The implementation leverages Rust's type system and module organization to make architectural violations compile-time errors rather than runtime surprises.

## Architecture

### Four-Layer Architecture

The system is organized into four horizontal layers, each with specific responsibilities and dependencies:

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

**Dependency Rule**: Dependencies MUST flow only downward. No layer may depend on layers above it. This unidirectional flow ensures business logic remains independent of technical concerns.

### Domain Layer

**Responsibility**: Encapsulate core business logic and domain knowledge.

**Components**:

- **Entities**: Objects with identity representing core business concepts (User, Project, Template)
- **Value Objects**: Immutable objects without identity (Email, Version, Status)
- **Aggregates**: Clusters of entities and value objects treated as single units
- **Domain Events**: Events representing significant business occurrences
- **Domain Services**: Stateless services encapsulating business logic
- **Repository Interfaces**: Trait definitions for data access (not implementations)

**Key Principles**:

- No external dependencies (no database, HTTP, file system)
- Pure business logic with no framework coupling
- Comprehensive validation of domain invariants
- Clear, expressive types that make invalid states unrepresentable

**Module Structure**:

```
src/domain/
├── entities/
│   ├── mod.rs
│   ├── user.rs
│   ├── project.rs
│   └── template.rs
├── value_objects/
│   ├── mod.rs
│   ├── email.rs
│   ├── version.rs
│   └── status.rs
├── aggregates/
│   ├── mod.rs
│   └── user_aggregate.rs
├── events/
│   ├── mod.rs
│   ├── user_events.rs
│   └── template_events.rs
├── services/
│   ├── mod.rs
│   └── template_validation_service.rs
├── repositories/
│   ├── mod.rs
│   ├── user_repository.rs
│   └── template_repository.rs
└── mod.rs (re-exports public types)
```

### Application Layer

**Responsibility**: Orchestrate business processes and coordinate between layers.

**Components**:

- **Use Cases / Application Services**: Orchestrate domain logic to fulfill user requests
- **Commands**: Requests to perform actions (CreateUserCommand, GenerateTemplateCommand)
- **Queries**: Requests to retrieve data (GetUserQuery, ListTemplatesQuery)
- **Command Handlers**: Process commands and return results
- **Query Handlers**: Process queries and return data
- **DTOs**: Request/response models for data transfer
- **Command Bus**: Central dispatcher for commands
- **Event Bus**: Central dispatcher for domain events

**Key Principles**:

- Orchestrate domain logic without implementing business rules
- Use dependency injection for infrastructure access
- Define clear command/query contracts
- Handle transactions and error recovery
- Coordinate between domain and infrastructure layers

**Module Structure**:

```
src/application/
├── commands/
│   ├── mod.rs
│   ├── create_user_command.rs
│   └── generate_template_command.rs
├── queries/
│   ├── mod.rs
│   ├── get_user_query.rs
│   └── list_templates_query.rs
├── handlers/
│   ├── mod.rs
│   ├── command_handlers/
│   │   ├── mod.rs
│   │   ├── create_user_handler.rs
│   │   └── generate_template_handler.rs
│   └── query_handlers/
│       ├── mod.rs
│       ├── get_user_handler.rs
│       └── list_templates_handler.rs
├── dtos/
│   ├── mod.rs
│   ├── user_dto.rs
│   └── template_dto.rs
├── services/
│   ├── mod.rs
│   └── application_service.rs
├── command_bus.rs
├── event_bus.rs
└── mod.rs (re-exports public types)
```

### Infrastructure Layer

**Responsibility**: Implement technical concerns and external integrations.

**Components**:

- **Repository Implementations**: Concrete implementations of domain repository interfaces
- **External Service Adapters**: Wrappers around external APIs and services
- **Persistence Mechanisms**: Database drivers, ORM configurations, migrations
- **Caching Layer**: Cache implementations for performance optimization
- **Configuration Management**: Loading and managing application configuration
- **Logging and Observability**: Structured logging, metrics, tracing

**Key Principles**:

- Implement domain repository interfaces
- Isolate technology-specific code
- Provide clean abstractions for external services
- Handle infrastructure failures gracefully
- Never expose infrastructure details to higher layers

**Module Structure**:

```
src/infrastructure/
├── repositories/
│   ├── mod.rs
│   ├── user_repository_impl.rs
│   ├── project_repository_impl.rs
│   └── template_repository_impl.rs
├── persistence/
│   ├── mod.rs
│   ├── database.rs
│   ├── migrations.rs
│   └── connection_pool.rs
├── adapters/
│   ├── mod.rs
│   ├── external_api_adapter.rs
│   └── file_system_adapter.rs
├── cache/
│   ├── mod.rs
│   └── cache_manager.rs
├── config/
│   ├── mod.rs
│   └── configuration.rs
└── mod.rs (re-exports public types)
```

### Presentation Layer (Interface)

**Responsibility**: Handle user interaction and external communication.

**Components**:

- **CLI Commands**: Command-line interface command definitions
- **Command Parsers**: Parse and validate user input
- **Response Formatters**: Format application responses for display
- **Error Handlers**: Convert domain errors to user-friendly messages
- **Event Listeners**: Listen for domain events and trigger side effects

**Key Principles**:

- Minimal business logic (delegate to application layer)
- Clear separation between input parsing and processing
- Consistent error handling and reporting
- User-friendly output formatting
- No direct access to infrastructure (only through application layer)

**Module Structure**:

```
src/interface/
├── cli/
│   ├── mod.rs
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── create_user_command.rs
│   │   └── generate_template_command.rs
│   ├── parsers/
│   │   ├── mod.rs
│   │   └── argument_parser.rs
│   └── formatters/
│       ├── mod.rs
│       └── output_formatter.rs
├── error_handler/
│   ├── mod.rs
│   └── error_handler.rs
├── event_listeners/
│   ├── mod.rs
│   └── domain_event_listener.rs
└── mod.rs (re-exports public types)
```

## Components and Interfaces

### Compilation Verification

Architectural violations are enforced at compile-time through Rust's visibility system and custom build checks:

**Visibility Rules**:

- Domain layer: All types are `pub` (no external dependencies to hide)
- Infrastructure layer: Repository implementations are `pub`, internal details are `pub(crate)`
- Application layer: Handlers and services are `pub`, internal state is `pub(crate)`
- Presentation layer: CLI commands are `pub`, internal parsing is `pub(crate)`

**Dependency Enforcement**:

- Use `#![deny(unsafe_code)]` to prevent unsafe patterns that could bypass type safety
- Organize modules so upward dependencies are impossible (no `use crate::presentation` in lower layers)
- Use private modules for internal implementation details
- Compiler automatically rejects any `use` statements that violate layer boundaries

**Violation Detection**:

When a violation occurs, the Rust compiler reports:
```
error[E0433]: cannot find module `presentation` in this scope
  --> src/domain/mod.rs:5:5
   |
5  | use crate::presentation::cli;
   |     ^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
```

This makes architectural violations impossible to commit without explicit compiler errors.

### Module Re-Export Pattern

Each layer's `mod.rs` re-exports public types for simplified imports:

```rust
// src/domain/mod.rs
pub mod entities;
pub mod value_objects;
pub mod aggregates;
pub mod events;
pub mod services;
pub mod repositories;

pub use entities::{User, Project, Template};
pub use value_objects::{Email, Version, Status};
pub use events::{DomainEvent, UserCreatedEvent};
pub use repositories::{UserRepository, ProjectRepository};

pub mod prelude {
    pub use super::{User, Project, Template, Email, Version, Status};
}
```

This enables clean imports:
- `use crate::domain::{User, Email};` instead of `use crate::domain::entities::User; use crate::domain::value_objects::Email;`
- `use crate::domain::prelude::*;` for convenience imports

### Dependency Injection

All external dependencies are injected through constructor parameters:

```rust
// src/application/handlers/create_user_handler.rs
pub struct CreateUserHandler {
    user_repository: Arc<dyn UserRepository>,
    event_bus: Arc<EventBus>,
}

impl CreateUserHandler {
    pub fn new(
        user_repository: Arc<dyn UserRepository>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            user_repository,
            event_bus,
        }
    }
    
    pub fn handle(&self, command: CreateUserCommand) -> Result<User> {
        let user = User::create(command.id, command.email)?;
        self.user_repository.save(&user)?;
        
        // Publish domain events
        for event in user.take_events() {
            self.event_bus.publish(&event)?;
        }
        
        Ok(user)
    }
}
```

### Module Interface Documentation

All public modules must document their public API with:

1. **Module-level documentation**: Describe the module's purpose and responsibility
2. **Type documentation**: Document all public types with examples
3. **Function documentation**: Document all public functions with parameters, return types, and error conditions
4. **Usage examples**: Provide concrete examples of how to use the module

**Example**:

```rust
//! User domain entities and value objects.
//!
//! This module contains the core domain logic for user management,
//! including the User entity, UserId value object, and related types.
//!
//! # Examples
//!
//! ```
//! use crate::domain::{User, UserId, Email};
//!
//! let user = User::create(
//!     UserId::new("user-123"),
//!     Email::new("user@example.com".to_string())?,
//!     "John Doe".to_string(),
//! )?;
//! ```

pub mod entities;
pub mod value_objects;

pub use entities::User;
pub use value_objects::{UserId, Email};
```

**Cohesion Measurement**:

Module cohesion is measured by analyzing:
- **Single Responsibility**: Does the module have one clear purpose?
- **Internal Coupling**: Are all items in the module related to the same concern?
- **External Coupling**: Does the module depend on unrelated external modules?

Target: 80%+ cohesion score for all modules. Modules with <80% cohesion should be split or reorganized.

### Repository Pattern

Domain layer defines repository interfaces; infrastructure layer implements them:

```rust
// src/domain/repositories/user_repository.rs
pub trait UserRepository: Send + Sync {
    fn find_by_id(&self, id: &UserId) -> Result<User, RepositoryError>;
    fn save(&mut self, user: &User) -> Result<(), RepositoryError>;
    fn delete(&mut self, id: &UserId) -> Result<(), RepositoryError>;
}

// src/infrastructure/repositories/user_repository_impl.rs
pub struct UserRepositoryImpl {
    db: Arc<Database>,
}

impl UserRepository for UserRepositoryImpl {
    fn find_by_id(&self, id: &UserId) -> Result<User, RepositoryError> {
        // Database implementation
    }
    
    fn save(&mut self, user: &User) -> Result<(), RepositoryError> {
        // Database implementation
    }
    
    fn delete(&mut self, id: &UserId) -> Result<(), RepositoryError> {
        // Database implementation
    }
}
```

## Data Models

### Domain Entities

Core business entities with identity and lifecycle:

```rust
// src/domain/entities/user.rs
pub struct User {
    id: UserId,
    email: Email,
    name: String,
    status: UserStatus,
    created_at: DateTime<Utc>,
    events: Vec<Box<dyn DomainEvent>>,
}

impl User {
    pub fn create(id: UserId, email: Email, name: String) -> Result<Self> {
        // Validation
        if name.is_empty() {
            return Err(DomainError::InvalidUserName);
        }
        
        let mut user = Self {
            id,
            email,
            name,
            status: UserStatus::Active,
            created_at: Utc::now(),
            events: Vec::new(),
        };
        
        // Record domain event
        user.events.push(Box::new(UserCreatedEvent {
            user_id: id.clone(),
            email: email.clone(),
            timestamp: Utc::now(),
        }));
        
        Ok(user)
    }
    
    pub fn take_events(&mut self) -> Vec<Box<dyn DomainEvent>> {
        std::mem::take(&mut self.events)
    }
}
```

### Value Objects

Immutable objects representing domain concepts:

```rust
// src/domain/value_objects/email.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn new(value: String) -> Result<Self> {
        if value.contains('@') && value.len() > 5 {
            Ok(Email(value))
        } else {
            Err(DomainError::InvalidEmail)
        }
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
```

### Domain Events

Events representing significant business occurrences:

```rust
// src/domain/events/user_events.rs
pub struct UserCreatedEvent {
    pub user_id: UserId,
    pub email: Email,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for UserCreatedEvent {
    fn event_type(&self) -> &'static str {
        "UserCreated"
    }
    
    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }
    
    fn aggregate_id(&self) -> &str {
        self.user_id.as_str()
    }
}
```

## Error Handling

### Error Hierarchy

```
DomainError (domain layer)
    ├── ValidationError
    ├── EntityNotFoundError
    └── BusinessRuleViolation

ApplicationError (application layer)
    ├── CommandExecutionError
    ├── QueryExecutionError
    └── DomainError (wrapped)

InfrastructureError (infrastructure layer)
    ├── RepositoryError
    ├── PersistenceError
    └── ExternalServiceError

InterfaceError (interface layer)
    ├── CLIParsingError
    ├── FormattingError
    └── ApplicationError (wrapped)
```

### Error Propagation

Each layer catches errors from lower layers and wraps them with context:

```rust
// src/application/handlers/create_user_handler.rs
pub fn handle(&self, command: CreateUserCommand) -> Result<User> {
    // Domain errors are caught and wrapped
    let user = User::create(command.id, command.email)
        .map_err(|e| ApplicationError::UserCreationFailed(e))?;
    
    // Infrastructure errors are caught and wrapped
    self.user_repository.save(&user)
        .map_err(|e| ApplicationError::RepositoryError(e))?;
    
    Ok(user)
}
```

## Testing Strategy

### Unit Testing

- **Domain Layer**: Test business logic with pure functions and no external dependencies
- **Application Layer**: Test use cases with mock repositories and services
- **Infrastructure Layer**: Test implementations with test databases or mock external services
- **Interface Layer**: Test CLI parsing and formatting with mock application services

### Integration Testing

- Test command bus with real handlers
- Test event bus with real subscribers
- Test repository implementations with test database
- Test end-to-end workflows

### Property-Based Testing

- Test domain invariants hold across all operations
- Test command/query round-trips
- Test event sourcing consistency

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Dependency Flow Unidirectionality

*For any* module in the codebase, if it imports from another module, that import SHALL only be from a layer below it (Presentation → Application → Infrastructure → Domain). No upward dependencies are permitted.

**Validates: Requirements F9-2**

### Property 2: Single Layer Classification

*For any* module in the codebase, it SHALL belong to exactly one architectural layer. No module SHALL contain logic from multiple layers.

**Validates: Requirements F9-1, F9-3**

### Property 3: Repository Trait Implementation

*For any* repository interface defined in the domain layer, there SHALL exist at least one concrete implementation in the infrastructure layer that implements all methods of the trait without modification to the domain interface.

**Validates: Requirements F9-2, F9-4**

### Property 4: Dependency Injection Completeness

*For any* handler or service in the application layer, all external dependencies (repositories, services, adapters) SHALL be injected through constructor parameters or trait objects, never accessed through global state or direct instantiation.

**Validates: Requirements F9-2**

### Property 5: Module Interface Completeness

*For any* public module, its `mod.rs` file SHALL re-export all public types from submodules, enabling simplified imports without exposing internal structure.

**Validates: Requirements F9-4**

### Property 6: No Behavior Changes

*For any* public API or CLI command, the observable behavior before and after architectural refactoring SHALL remain identical. All tests passing without modification verifies this property.

**Validates: Requirements F9-1, F9-2, F9-3, F9-4**

## Exit Criteria

- [ ] Four architectural layers defined and documented
- [ ] Dependency boundaries enforced (no upward dependencies verified by compiler)
- [ ] Module re-exports implemented for all layers
- [ ] Dependency injection applied to all external dependencies
- [ ] Repository pattern implemented with trait definitions in domain layer
- [ ] All modules classified into exactly one layer
- [ ] All public modules documented with examples (100% coverage)
- [ ] Module cohesion verified (80%+ for all modules)
- [ ] Compilation verification working (upward dependencies rejected)
- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo test --all` passes
- [ ] All existing tests pass without modification
- [ ] Architecture documentation provided with examples
- [ ] No cross-layer dependencies exist in codebase

