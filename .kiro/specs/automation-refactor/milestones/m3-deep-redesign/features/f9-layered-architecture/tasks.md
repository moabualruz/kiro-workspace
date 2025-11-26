# Implementation Plan: M3.F9 - Modular Layered Architecture

## Overview

This implementation plan breaks down the layered architecture refactoring into manageable tasks. The approach follows a bottom-up strategy: establish the domain layer first (no dependencies), then infrastructure, then application, and finally the interface layer. This ensures that each layer can be tested independently before integration.

The current codebase has a basic structure with `core/`, `cli/`, `commands/`, `infrastructure/`, and `utils/` modules. This refactoring will reorganize these into a proper four-layer architecture: Domain, Infrastructure, Application, and Presentation (Interface).

## Milestone Dependencies

This feature depends on:

- M3.F8 (if exists): Any prerequisite architectural work
- No external dependencies; can be executed independently

## Phase 1: Domain Layer Foundation

- [-] 1 Domain Layer Implementation

  - [x] 1.1 Create domain layer module structure

    - Create `src/domain/` directory with subdirectories: `entities/`, `value_objects/`, `aggregates/`, `events/`, `services/`, `repositories/`
    - Move core domain concepts from `src/core/` to appropriate domain subdirectories
    - Create `src/domain/mod.rs` with re-exports for all public types
    - Create `src/domain/prelude.rs` for convenience imports
    - _Requirements: F9-1, F9-3_

  - [x] 1.2 Extract and organize domain entities

    - Identify domain entities from existing `src/core/` (e.g., Workspace, Project, Entity)
    - Move entity definitions to `src/domain/entities/`
    - Define entity traits and base types (e.g., `Entity`, `AggregateRoot`)
    - Ensure entities have identity and encapsulate business logic
    - Add comprehensive validation in entity constructors
    - _Requirements: F9-1, F9-3_

  - [x] 1.3 Write property tests for domain entities

    - **Property 2: Single Layer Classification**
    - **Validates: Requirements F9-1, F9-3**
    - Test that entities maintain invariants across operations
    - Test that invalid states are unrepresentable

  - [x] 1.4 Extract and organize value objects

    - Identify value objects from existing code (e.g., Identity, Namespace, Version)
    - Move to `src/domain/value_objects/`
    - Define value object base type
    - Ensure value objects are immutable and comparable
    - Add validation for value object creation
    - _Requirements: F9-1, F9-3_

  - [x] 1.5 Define repository interfaces

    - Create repository trait definitions in `src/domain/repositories/`
    - Define standard CRUD operations (find, save, delete, list)
    - Include error types for repository operations
    - Document repository contracts with examples
    - _Requirements: F9-2, F9-4_

  - [x] 1.6 Extract and organize domain events

    - Identify domain events from existing code
    - Move to `src/domain/events/`
    - Define `DomainEvent` trait in `src/domain/events/`
    - Implement specific domain events (e.g., `WorkspaceCreatedEvent`, `ProjectCreatedEvent`)
    - Add event metadata (timestamp, aggregate ID)
    - Create event aggregation in entities
    - _Requirements: F9-1, F9-3_

  - [x] 1.7 Extract and organize domain services

    - Identify domain services from existing code
    - Move to `src/domain/services/`
    - Create domain services for cross-entity logic
    - Ensure services are stateless and pure
    - Document service contracts
    - _Requirements: F9-1, F9-3_

  - [x] 1.8 Checkpoint - Domain layer complete

    - Ensure all tests pass, ask the user if questions arise.

## Phase 2: Infrastructure Layer Reorganization

- [x] 2 Infrastructure Layer Implementation

  - [x] 2.1 Reorganize infrastructure layer module structure

    - Review existing `src/infrastructure/` structure
    - Create subdirectories: `repositories/`, `persistence/`, `adapters/`, `cache/`, `config/`
    - Move existing infrastructure code to appropriate subdirectories
    - Create `src/infrastructure/mod.rs` with re-exports for public types
    - _Requirements: F9-2, F9-3_

  - [x] 2.2 Implement repository trait implementations

    - Create concrete repository implementations for each domain repository interface
    - Move existing repository-like code to `src/infrastructure/repositories/`
    - Implement database persistence logic (using appropriate database library)
    - Add error handling and conversion from database errors to domain errors
    - Document repository implementations with examples
    - _Requirements: F9-2, F9-4_

  - [x] 2.3 Write property tests for repository implementations

    - **Property 3: Repository Trait Implementation**
    - **Validates: Requirements F9-2**
    - Test that all repository methods work correctly
    - Test round-trip persistence (save then retrieve)

  - [x] 2.4 Organize persistence layer

    - Review existing persistence code
    - Create database connection management in `src/infrastructure/persistence/`
    - Organize database migrations
    - Set up connection pooling
    - Add configuration for database access
    - _Requirements: F9-2_

  - [x] 2.5 Organize external service adapters

    - Review existing adapters in infrastructure
    - Move to `src/infrastructure/adapters/`
    - Create adapter interfaces for external services
    - Implement concrete adapters (e.g., API clients, file system access)
    - Add error handling and retry logic
    - Document adapter contracts
    - _Requirements: F9-2, F9-4_

  - [x] 2.6 Organize caching layer

    - Review existing caching code
    - Move to `src/infrastructure/cache/`
    - Create cache abstraction
    - Implement cache implementations (in-memory, Redis, etc.)
    - Add cache invalidation strategies
    - _Requirements: F9-2_

  - [x] 2.7 Organize configuration management

    - Review existing configuration code
    - Move to `src/infrastructure/config/`
    - Create configuration loading from environment and files
    - Implement configuration validation
    - Add configuration documentation
    - _Requirements: F9-2_

  - [x] 2.8 Checkpoint - Infrastructure layer complete

    - Ensure all tests pass, ask the user if questions arise.

## Phase 3: Application Layer Creation

-

- [x] 3 Application Layer Implementation

  - [x] 3.1 Create application layer module structure

    - Create `src/application/` directory with subdirectories: `commands/`, `queries/`, `handlers/`, `dtos/`, `services/`
    - Create `src/application/mod.rs` with re-exports for public types
    - _Requirements: F9-1, F9-3_

  - [x] 3.2 Extract and implement command and query types

    - Identify use cases from existing `src/commands/`
    - Create command types in `src/application/commands/`
    - Create query types in `src/application/queries/`
    - Define command and query trait definitions
    - Add DTOs for command/query parameters and results
    - Document command/query contracts with examples
    - _Requirements: F9-1, F9-3, F9-4_

  - [x] 3.3 Implement command bus

    - Create `CommandBus` struct with handler registration in `src/application/`
    - Implement command dispatch mechanism
    - Add error handling for missing handlers
    - Add command validation before dispatch
    - _Requirements: F9-2, F9-3_

  - [x] 3.4 Implement command handlers

    - Create command handler implementations in `src/application/handlers/command_handlers/`
    - Extract logic from existing `src/commands/` implementations
    - Use dependency injection for repository and service access
    - Implement business logic orchestration
    - Add error handling and transaction management
    - _Requirements: F9-2, F9-3, F9-4_

  - [x] 3.5 Write property tests for command handlers

    - **Property 4: Dependency Injection Completeness**
    - **Validates: Requirements F9-2**
    - Test that handlers correctly use injected dependencies
    - Test command execution with various inputs

  - [x] 3.6 Implement query handlers

    - Create query handler implementations in `src/application/handlers/query_handlers/`
    - Extract logic from existing query-like code
    - Use dependency injection for repository access
    - Implement data retrieval and transformation logic
    - Add error handling
    - _Requirements: F9-2, F9-3, F9-4_

  - [x] 3.7 Implement event bus

    - Create `EventBus` struct with handler subscription in `src/application/`
    - Implement event publishing mechanism
    - Add error handling for subscriber failures
    - Ensure subscriber isolation (one failure doesn't affect others)
    - _Requirements: F9-2, F9-3_

  - [x] 3.8 Implement event handlers

    - Create event handler implementations in `src/application/handlers/`
    - Use dependency injection for service access
    - Implement side effects (logging, notifications, etc.)
    - Add error handling
    - _Requirements: F9-2, F9-3, F9-4_

  - [x] 3.9 Implement application services
    - Create application service layer in `src/application/services/`
    - Coordinate command/query execution with event publishing
    - Add transaction management
    - Document service contracts
    - _Requirements: F9-1, F9-3, F9-4_

  - [x] 3.10 Checkpoint - Application layer complete

    - Ensure all tests pass, ask the user if questions arise.

## Phase 4: Presentation Layer (Interface) Reorganization

- [x] 4 Presentation Layer Implementation

  - [x] 4.1 Reorganize interface layer module structure

    - Create `src/interface/` directory with subdirectories: `cli/`, `error_handler/`, `event_listeners/`
    - Move existing `src/cli/` to `src/interface/cli/`
    - Create `src/interface/mod.rs` with re-exports for public types
    - _Requirements: F9-1, F9-3_

  - [x] 4.2 Reorganize CLI command definitions

    - Review existing CLI commands in `src/cli/`
    - Move to `src/interface/cli/commands/`
    - Ensure CLI command structures use argument parsing library
    - Implement command parsing and validation
    - Add help text and usage examples
    - _Requirements: F9-1, F9-3, F9-4_

  - [x] 4.3 Implement CLI handlers

    - Create CLI command handlers in `src/interface/cli/handlers/`
    - Ensure handlers delegate to application layer
    - Implement input parsing and validation
    - Add error handling and user-friendly error messages
    - _Requirements: F9-1, F9-3_

  - [x] 4.4 Implement response formatters

    - Create formatters in `src/interface/cli/formatters/`
    - Create formatters for different output formats (JSON, human-readable text)
    - Implement consistent output structure
    - Add formatting for errors and success responses
    - _Requirements: F9-1, F9-3, F9-4_

  - [x] 4.5 Implement error handlers

    - Create error conversion in `src/interface/error_handler/`
    - Convert domain/application errors to user-friendly messages
    - Implement error formatting for CLI output
    - Add error logging with context
    - _Requirements: F9-1, F9-3_

  - [x] 4.6 Implement event listeners

    - Create event listeners in `src/interface/event_listeners/`
    - Create event listeners for domain events
    - Implement side effects (logging, notifications, etc.)
    - Add error handling
    - _Requirements: F9-1, F9-3_

  - [x] 4.7 Integrate all layers

    - Update `src/main.rs` to wire up dependency injection
    - Register all command handlers with command bus
    - Register all event handlers with event bus
    - Initialize infrastructure (database, cache, etc.)
    - _Requirements: F9-2, F9-3_

  - [x] 4.8 Checkpoint - Interface layer complete

    - Ensure all tests pass, ask the user if questions arise.

## Phase 5: Dependency Enforcement and Validation

- [ ] 5 Dependency Enforcement and Validation
  - [x] 5.1 Implement compile-time dependency checks

    - Review module visibility rules to enforce layer boundaries
    - Use Rust's module system to prevent upward dependencies
    - Document dependency rules in code comments
    - Verify no `use` statements violate layer hierarchy
    - _Requirements: F9-2_

  - [x] 5.2 Write property tests for dependency boundaries

    - **Property 1: Dependency Flow Unidirectionality**
    - **Validates: Requirements F9-2**
    - Test that no upward dependencies exist
    - Test that all dependencies follow the layer hierarchy

  - [x] 5.3 Implement separation of concerns validation

    - Review each module for single responsibility
    - Refactor modules with multiple concerns
    - Document module responsibilities
    - _Requirements: F9-3_

  - [x] 5.4 Write property tests for separation of concerns

    - **Property 5: Module Interface Completeness**
    - **Validates: Requirements F9-4**
    - Test that modules have single, well-defined responsibilities
    - Test that exported types are cohesive

  - [x] 5.5 Document module interfaces

    - Add comprehensive documentation to all public modules
    - Include usage examples for each module
    - Document version and stability guarantees
    - _Requirements: F9-4_

  - [x] 5.6 Write property tests for module re-exports

    - **Property 6: No Behavior Changes**
    - **Validates: Requirements F9-1, F9-2, F9-3, F9-4**
    - Test that all public items are documented
    - Test that interfaces are stable and well-defined

  - [x] 5.7 Checkpoint - Dependency enforcement complete

    - Ensure all tests pass, ask the user if questions arise.

## Phase 6: Integration and Validation

- [ ] 6 Integration and Validation
  - [x] 6.1 Run full test suite
    - Execute `cargo test --all` to ensure all tests pass
    - Verify no test failures or warnings
   - _Requirements: F9-1, F9-2, F9-3, F9-4_

  - [ ] 6.2 Verify no behavior changes
    - Run existing integration tests to ensure backward compatibility
    - Verify CLI commands produce identical output
    - Test all public APIs for compatibility
    - _Requirements: F9-1, F9-2, F9-3, F9-4_

  - [ ] 6.3 Build and check for warnings
    - Execute `cargo build --release` to ensure clean build
    - Verify no compiler warnings
    - Run `cargo clippy` for additional checks
    - _Requirements: F9-1, F9-2, F9-3, F9-4_

  - [ ] 6.4 Generate architecture documentation
    - Create architecture overview document
    - Document layer responsibilities and boundaries
    - Provide module dependency diagrams
    - Include migration guide for developers
    - _Requirements: F9-1, F9-4_

  - [ ] 6.5 Final validation
    - Verify all exit criteria are met
    - Confirm all requirements are satisfied
    - Document any deviations or notes
    - _Requirements: F9-1, F9-2, F9-3, F9-4_

  - [ ] 6.6 Checkpoint - Feature complete
    - Ensure all tests pass, ask the user if questions arise.

## Testing Strategy

### Unit Tests

- Test each domain entity and value object independently
- Test each repository implementation with test database
- Test each command/query handler with mock dependencies
- Test each CLI command with mock application layer

### Integration Tests

- Test command bus with real handlers
- Test event bus with real subscribers
- Test repository implementations with real database
- Test end-to-end workflows from CLI to database

### Property-Based Tests

- Test domain invariants hold across all operations
- Test command/query round-trips
- Test event sourcing consistency
- Test dependency boundaries
- Test separation of concerns

## Time Estimates

- Phase 1 (Domain Layer): 2-3 days
- Phase 2 (Infrastructure Layer): 2-3 days
- Phase 3 (Application Layer): 3-4 days
- Phase 4 (Interface Layer): 2-3 days
- Phase 5 (Dependency Enforcement): 1-2 days
- Phase 6 (Integration and Validation): 1-2 days

**Total Estimated Time**: 11-17 days

## Notes

- Each phase builds on previous phases; don't skip ahead
- Run tests frequently to catch issues early
- Document design decisions as you implement
- Refactor as needed to maintain clean architecture
- Get code review at each checkpoint
- Current codebase has existing structure that will be reorganized, not built from scratch
