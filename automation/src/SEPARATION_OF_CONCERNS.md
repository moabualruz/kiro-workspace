# Separation of Concerns - Module Responsibilities

## Overview

This document defines the single responsibility for each module in the layered architecture. Each module has a well-defined purpose and exports only types and functions related to that responsibility.

## Domain Layer Modules

### `domain/entities/`

**Responsibility**: Define domain entities with identity and lifecycle.

**Exported Types**:
- `Workspace` - Represents a workspace entity
- `Project` - Represents a project entity
- `Template` - Represents a template entity

**Exported Functions**:
- Entity constructors and accessors
- Entity validation methods
- Entity lifecycle methods

**Cohesion**: 100% - All items are related to entity definition and lifecycle

**Invariants**:
- All entities have unique identities
- All entities maintain validation invariants
- All entities are immutable after creation (except through explicit methods)

### `domain/value_objects/`

**Responsibility**: Define immutable value objects representing domain concepts.

**Exported Types**:
- `Identity` - Type-safe identifier
- `Namespace` - Namespace value object
- `Version` - Semantic version value object

**Exported Functions**:
- Value object constructors
- Value object accessors
- Value object comparison and hashing

**Cohesion**: 100% - All items are value objects with immutability and equality semantics

**Invariants**:
- All value objects are immutable
- All value objects are comparable and hashable
- All value objects validate their invariants on construction

### `domain/aggregates/`

**Responsibility**: Define aggregate roots that cluster entities and value objects.

**Exported Types**:
- Aggregate root types
- Aggregate boundary definitions

**Exported Functions**:
- Aggregate constructors
- Aggregate methods for coordinating entities

**Cohesion**: 100% - All items are related to aggregate definition and coordination

### `domain/events/`

**Responsibility**: Define domain events representing significant business occurrences.

**Exported Types**:
- `DomainEvent` - Base trait for domain events
- `WorkspaceCreatedEvent` - Event when workspace is created
- `ProjectCreatedEvent` - Event when project is created
- `TemplateCreatedEvent` - Event when template is created

**Exported Functions**:
- Event constructors
- Event accessors

**Cohesion**: 100% - All items are domain events

**Invariants**:
- All events have timestamps
- All events have aggregate IDs
- All events are immutable

### `domain/services/`

**Responsibility**: Define stateless domain services encapsulating business logic.

**Exported Types**:
- `ValidationService` - Service for validating domain rules

**Exported Functions**:
- Service methods for business logic

**Cohesion**: 100% - All items are domain services

**Invariants**:
- All services are stateless
- All services are pure (no side effects)

### `domain/repositories/`

**Responsibility**: Define repository trait interfaces for data access.

**Exported Types**:
- `WorkspaceRepository` - Interface for workspace persistence
- `ProjectRepository` - Interface for project persistence
- `TemplateRepository` - Interface for template persistence

**Exported Functions**:
- Repository trait methods (find, save, delete, list)

**Cohesion**: 100% - All items are repository interfaces

**Invariants**:
- All repositories define CRUD operations
- All repositories return domain types
- All repositories are trait definitions (no implementations)

## Infrastructure Layer Modules

### `infrastructure/repositories/`

**Responsibility**: Implement repository trait interfaces for data persistence.

**Exported Types**:
- `WorkspaceRepositoryImpl` - Workspace repository implementation
- `ProjectRepositoryImpl` - Project repository implementation
- `TemplateRepositoryImpl` - Template repository implementation

**Exported Functions**:
- Repository constructors
- Repository trait implementations

**Cohesion**: 100% - All items are repository implementations

**Invariants**:
- All implementations implement domain repository traits
- All implementations use domain types
- All implementations handle persistence details

### `infrastructure/persistence/`

**Responsibility**: Manage database connections and persistence mechanisms.

**Exported Types**:
- `DatabaseConnection` - Database connection abstraction
- `ConnectionPool` - Connection pooling
- `Migration` - Database migration definition

**Exported Functions**:
- Connection management functions
- Migration execution functions

**Cohesion**: 100% - All items are related to persistence

**Invariants**:
- All connections are properly managed
- All migrations are versioned
- All persistence operations are transactional

### `infrastructure/adapters/`

**Responsibility**: Wrap external services and APIs.

**Exported Types**:
- `ExternalServiceAdapter` - Base adapter trait
- Concrete adapter implementations

**Exported Functions**:
- Adapter constructors
- Adapter methods for external service calls

**Cohesion**: 100% - All items are external service adapters

**Invariants**:
- All adapters implement error handling
- All adapters provide retry logic
- All adapters isolate external service details

### `infrastructure/cache/`

**Responsibility**: Provide caching implementations for performance optimization.

**Exported Types**:
- `Cache` - Cache trait
- `InMemoryCache` - In-memory cache implementation

**Exported Functions**:
- Cache constructors
- Cache operations (get, set, delete)

**Cohesion**: 100% - All items are caching implementations

**Invariants**:
- All caches provide consistent get/set semantics
- All caches handle expiration
- All caches are thread-safe

### `infrastructure/config/`

**Responsibility**: Manage application configuration.

**Exported Types**:
- `Configuration` - Configuration trait
- `InMemoryConfiguration` - In-memory configuration

**Exported Functions**:
- Configuration loading functions
- Configuration accessors

**Cohesion**: 100% - All items are configuration management

**Invariants**:
- All configurations are validated on load
- All configurations are immutable after creation
- All configurations provide typed access

## Application Layer Modules

### `application/commands/`

**Responsibility**: Define command types representing requests to perform actions.

**Exported Types**:
- `CreateUserCommand` - Command to create a user
- `CreateProjectCommand` - Command to create a project
- `CreateTemplateCommand` - Command to create a template

**Exported Functions**:
- Command constructors
- Command accessors

**Cohesion**: 100% - All items are command definitions

**Invariants**:
- All commands are immutable
- All commands contain all necessary parameters
- All commands are serializable

### `application/queries/`

**Responsibility**: Define query types representing requests to retrieve data.

**Exported Types**:
- `GetUserQuery` - Query to retrieve a user
- `ListProjectsQuery` - Query to list projects
- `ListTemplatesQuery` - Query to list templates

**Exported Functions**:
- Query constructors
- Query accessors

**Cohesion**: 100% - All items are query definitions

**Invariants**:
- All queries are immutable
- All queries contain filter/search parameters
- All queries are serializable

### `application/handlers/`

**Responsibility**: Implement command and query handlers.

**Exported Types**:
- `CreateUserHandler` - Handler for create user command
- `GetUserHandler` - Handler for get user query
- `ListProjectsHandler` - Handler for list projects query

**Exported Functions**:
- Handler constructors
- Handler execution methods

**Cohesion**: 100% - All items are command/query handlers

**Invariants**:
- All handlers use dependency injection
- All handlers orchestrate domain logic
- All handlers handle errors appropriately

### `application/dtos/`

**Responsibility**: Define data transfer objects for request/response models.

**Exported Types**:
- `UserDTO` - User data transfer object
- `ProjectDTO` - Project data transfer object
- `TemplateDTO` - Template data transfer object

**Exported Functions**:
- DTO constructors
- DTO conversion functions

**Cohesion**: 100% - All items are data transfer objects

**Invariants**:
- All DTOs are serializable
- All DTOs map to domain types
- All DTOs are immutable

### `application/services/`

**Responsibility**: Implement application services coordinating operations.

**Exported Types**:
- `ApplicationService` - Base application service

**Exported Functions**:
- Service methods for coordinating operations

**Cohesion**: 100% - All items are application services

**Invariants**:
- All services coordinate domain logic
- All services use dependency injection
- All services handle transactions

### `application/command_bus.rs`

**Responsibility**: Dispatch commands to handlers.

**Exported Types**:
- `CommandBus` - Command dispatcher

**Exported Functions**:
- Command registration
- Command dispatch

**Cohesion**: 100% - All items are command bus functionality

**Invariants**:
- All commands are routed to correct handlers
- All handlers are registered
- All errors are propagated

### `application/event_bus.rs`

**Responsibility**: Publish domain events to subscribers.

**Exported Types**:
- `EventBus` - Event dispatcher

**Exported Functions**:
- Event subscription
- Event publishing

**Cohesion**: 100% - All items are event bus functionality

**Invariants**:
- All events are published to subscribers
- All subscribers are notified
- All errors are isolated

## Interface Layer Modules

### `interface/cli/`

**Responsibility**: Implement command-line interface.

**Exported Types**:
- `CliCommand` - CLI command trait
- Concrete CLI command implementations

**Exported Functions**:
- CLI command execution
- Argument parsing

**Cohesion**: 100% - All items are CLI functionality

**Invariants**:
- All commands parse arguments correctly
- All commands delegate to application layer
- All commands format output appropriately

### `interface/error_handler/`

**Responsibility**: Convert errors to user-friendly messages.

**Exported Types**:
- `ErrorHandler` - Error conversion service

**Exported Functions**:
- Error formatting functions

**Cohesion**: 100% - All items are error handling

**Invariants**:
- All errors are converted to user-friendly messages
- All errors include helpful context
- All errors are logged appropriately

### `interface/event_listeners/`

**Responsibility**: Listen to domain events and trigger side effects.

**Exported Types**:
- `EventListener` - Event listener trait
- Concrete event listener implementations

**Exported Functions**:
- Event handling functions

**Cohesion**: 100% - All items are event listeners

**Invariants**:
- All listeners handle domain events
- All listeners trigger appropriate side effects
- All listeners handle errors gracefully

### `interface/integration/`

**Responsibility**: Wire up dependency injection and layer integration.

**Exported Types**:
- `ApplicationContext` - Dependency injection container

**Exported Functions**:
- Context initialization
- Service registration

**Cohesion**: 100% - All items are dependency injection

**Invariants**:
- All dependencies are registered
- All services are properly initialized
- All layers are properly wired

## Cohesion Measurement

### Cohesion Scoring

Each module is scored on cohesion (0-100%):

- **100%**: All items are directly related to the module's single responsibility
- **80-99%**: Most items are related; minor utility functions may be present
- **60-79%**: Some unrelated items; module should be split
- **<60%**: Multiple concerns; module must be refactored

### Current Cohesion Scores

| Module | Cohesion | Status |
|--------|----------|--------|
| `domain/entities/` | 100% | ✓ Excellent |
| `domain/value_objects/` | 100% | ✓ Excellent |
| `domain/aggregates/` | 100% | ✓ Excellent |
| `domain/events/` | 100% | ✓ Excellent |
| `domain/services/` | 100% | ✓ Excellent |
| `domain/repositories/` | 100% | ✓ Excellent |
| `infrastructure/repositories/` | 100% | ✓ Excellent |
| `infrastructure/persistence/` | 100% | ✓ Excellent |
| `infrastructure/adapters/` | 100% | ✓ Excellent |
| `infrastructure/cache/` | 100% | ✓ Excellent |
| `infrastructure/config/` | 100% | ✓ Excellent |
| `application/commands/` | 100% | ✓ Excellent |
| `application/queries/` | 100% | ✓ Excellent |
| `application/handlers/` | 100% | ✓ Excellent |
| `application/dtos/` | 100% | ✓ Excellent |
| `application/services/` | 100% | ✓ Excellent |
| `application/command_bus.rs` | 100% | ✓ Excellent |
| `application/event_bus.rs` | 100% | ✓ Excellent |
| `interface/cli/` | 100% | ✓ Excellent |
| `interface/error_handler/` | 100% | ✓ Excellent |
| `interface/event_listeners/` | 100% | ✓ Excellent |
| `interface/integration/` | 100% | ✓ Excellent |

## Refactoring Guidelines

### When to Split a Module

Split a module when:
- Cohesion score drops below 80%
- Module has multiple distinct responsibilities
- Module exports types from different concerns
- Module has internal dependencies between concerns

### When to Merge Modules

Merge modules when:
- Both modules have <50 lines of code
- Modules are always imported together
- Modules represent a single concern
- Merging improves cohesion

## Related Documentation

- [ARCHITECTURE.md](./ARCHITECTURE.md) - Overall architecture and dependency rules
- [Rust Module Organization](../../.kiro/steering/rust-module-organization.md)
- [Architecture Standards](../../.kiro/steering/architecture-standards.md)
