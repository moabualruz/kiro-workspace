# Tasks: M3.F11 - Command Bus Implementation

## Overview

Feature F11 implements a command bus pattern for centralized CLI command dispatch and CQRS (Command Query Responsibility Segregation) pattern separation. The core infrastructure (Command trait, CommandHandler trait, CommandBus, Query trait, QueryHandler trait) is already implemented in the application layer. Tasks focus on enhancing the implementation with proper async support, comprehensive error handling, property-based tests, and CLI integration.

## Exit Criteria

- [x] Command patterns analyzed and documented
- [x] Command bus core implemented with trait-based design
- [ ] Command handlers enhanced with async support and validation
- [x] CQRS patterns applied with clear separation
- [ ] Property-based tests verify correctness properties
- [ ] `cargo build` succeeds with zero warnings
- [ ] `cargo test --all` passes
- [ ] Command bus documentation provided

## Tasks

- [x] 1. Enhance Command Bus with Async Support and Dispatch
  - Implement async dispatch methods for both CommandBus and QueryBus with type-safe handler lookup. Add comprehensive error types (CommandError and QueryError) with context information for debugging and logging.
  - _Requirements: F11-2, F11-3, F11-4_

  - [x] 1.1 Enhance CommandBus with async dispatch method
    - Add `async fn dispatch<C: Command>(&self, command: C) -> Result<C::Output, C::Error>` method
    - Implement type-safe handler lookup using TypeId
    - Handle missing handler errors gracefully
    - Add comprehensive error context to dispatch errors
    - _Requirements: F11-2_

  - [x] 1.2 Enhance QueryBus with async dispatch method
    - Add `async fn dispatch<Q: Query>(&self, query: Q) -> Result<Q::Output, Q::Error>` method
    - Implement type-safe handler lookup using TypeId
    - Handle missing handler errors gracefully
    - Ensure queries cannot modify state (type system enforcement)
    - _Requirements: F11-4_

  - [x] 1.3 Implement CommandError enum with comprehensive error variants
    - Define error variants: `ValidationError`, `ExecutionError`, `NotFound`, `Conflict`, `HandlerNotFound`
    - Implement `Display` and `Error` traits
    - Add context information (command type, affected resource, failure reason)
    - Ensure errors are serializable for logging
    - _Requirements: F11-3_

  - [x] 1.4 Implement QueryError enum with comprehensive error variants
    - Define error variants: `ValidationError`, `ExecutionError`, `NotFound`, `HandlerNotFound`
    - Implement `Display` and `Error` traits
    - Add context information (query type, failure reason)
    - Ensure errors are serializable for logging
    - _Requirements: F11-4_

- [x] 2. Enhance Command and Query Traits with Associated Types

  - Add Output and Error associated types to Command and Query traits. Update CommandHandler and QueryHandler traits to support async operations with proper error handling and type safety.
  - _Requirements: F11-2, F11-3, F11-4_

  - [x] 2.1 Enhance Command trait with associated types
    - Add `type Output: Send + Sync` associated type for command result
    - Add `type Error: Send + Sync + std::error::Error` associated type for error handling
    - Update all existing command implementations to define these types
    - Add documentation with examples
    - _Requirements: F11-2_

  - [x] 2.2 Enhance Query trait with associated types

    - Add `type Output: Send + Sync` associated type for query result
    - Add `type Error: Send + Sync + std::error::Error` associated type for error handling
    - Update all existing query implementations to define these types
    - Add documentation with examples
    - _Requirements: F11-4_

  - [x] 2.3 Update CommandHandler trait to support async operations

    - Change `handle` method to `async fn handle(&self, command: C) -> Result<C::Output, C::Error>`
    - Ensure trait is object-safe for dynamic dispatch
    - Update all existing command handler implementations
    - Add documentation with examples
    - _Requirements: F11-3_

  - [x] 2.4 Update QueryHandler trait to support async operations

    - Change `handle` method to `async fn handle(&self, query: Q) -> Result<Q::Output, Q::Error>`
    - Ensure trait is object-safe for dynamic dispatch
    - Update all existing query handler implementations
    - Add documentation with examples
    - _Requirements: F11-4_

- [x] 3. Implement Validation and Error Handling in Handlers

  - Create validation frameworks for both commands and queries. Enhance error handling in handlers to wrap business logic errors with context information and return appropriate error variants.
  - _Requirements: F11-3, F11-4_

  - [x] 3.1 Add validation framework for commands

    - Create validation trait for command validation
    - Implement validation for all existing command types
    - Return `CommandError::ValidationError` for invalid inputs
    - Document validation rules for each command
    - _Requirements: F11-3_

  - [x] 3.2 Add validation framework for queries

    - Create validation trait for query validation
    - Implement validation for all existing query types
    - Return `QueryError::ValidationError` for invalid inputs
    - Document validation rules for each query
    - _Requirements: F11-4_

  - [x] 3.3 Enhance error handling in command handlers

    - Wrap business logic errors with context information
    - Return appropriate `CommandError` variants
    - Include command type, failure reason, and affected resource in error messages
    - Add error logging with trace context
    - _Requirements: F11-3_

  - [x] 3.4 Enhance error handling in query handlers

    - Wrap business logic errors with context information
    - Return appropriate `QueryError` variants
    - Include query type and failure reason in error messages
    - Add error logging with trace context
    - _Requirements: F11-4_

- [x] 4. Write Property-Based Tests for Correctness Properties

  - Implement comprehensive property-based tests using proptest to verify command immutability, handler registration uniqueness, dispatch routing, validation enforcement, and CQRS isolation. Verify error context preservation through error propagation.
  - _Requirements: F11-2, F11-3, F11-4_

  - [x] 4.1 Write property test for command immutability

    - **Feature: automation-refactor, Property 1: Command Immutability**
    - **Validates: Requirements F11-2**

    - Generate random command instances and verify fields cannot be modified after creation
    - Test with multiple command types (CreateProjectCommand, CreateEntityCommand, etc.)
    - Use proptest for property generation
    - _Requirements: F11-2_

  - [x] 4.2 Write property test for handler registration uniqueness
    - **Feature: automation-refactor, Property 2: Handler Registration Uniqueness**
    - **Validates: Requirements F11-2**
    - Register multiple handlers for same command type and verify most recent is used
    - Test handler replacement behavior with different handler implementations
    - Verify old handlers are properly replaced
    - _Requirements: F11-2_

  - [x] 4.3 Write property test for command dispatch routing
    - **Feature: automation-refactor, Property 3: Command Dispatch Routing**
    - **Validates: Requirements F11-2**
    - Register handlers for multiple command types and verify correct routing
    - Test with various command types and verify correct handler invocation
    - Verify dispatch errors for unregistered command types
    - _Requirements: F11-2_

  - [x] 4.4 Write property test for handler validation enforcement

    - **Feature: automation-refactor, Property 4: Handler Validation Enforcement**
    - **Validates: Requirements F11-3**
    - Generate invalid commands and verify handlers return validation errors
    - Verify no state modifications occur on validation failure
    - Test with various invalid input combinations
    - _Requirements: F11-3_

  - [x] 4.5 Write property test for CQRS command isolation
    - **Feature: automation-refactor, Property 5: CQRS Command Isolation**
    - **Validates: Requirements F11-4**
    - Verify command handlers modify state and return `Result<Output, Error>`
    - Test that commands do not return data to caller (only state changes)
    - Verify command handlers are separate from query handlers
    - _Requirements: F11-4_

  - [x] 4.6 Write property test for CQRS query isolation
    - **Feature: automation-refactor, Property 6: CQRS Query Isolation**
    - **Validates: Requirements F11-4**
    - Verify query handlers do not modify state
    - Test that queries only return data without side effects
    - Verify query handlers are separate from command handlers
    - _Requirements: F11-4_

  - [x] 4.7 Write property test for error context preservation

    - **Feature: automation-refactor, Property 7: Error Context Preservation**
    - **Validates: Requirements F11-3**
    - Generate various error conditions and verify error messages contain sufficient context
    - Test error message format and content (command type, failure reason, resource)
    - Verify error context is preserved through error propagation
    - _Requirements: F11-3_

- [x] 5. Integrate Command Bus with CLI Infrastructure

  - Create CLI integration layer for command bus. Update CLI router to dispatch through command bus. Initialize command bus in main with all handlers registered.
  - _Requirements: F11-2_

  - [x] 5.1 Create CLI command bus integration layer

    - Create `automation/src/cli/command_bus_integration.rs`
    - Implement conversion from CLI arguments to command objects
    - Implement conversion from command results to CLI output
    - Handle error conversion and display
    - _Requirements: F11-2_

  - [x] 5.2 Update CLI router to use command bus

    - Modify `automation/src/cli/router.rs` to dispatch through command bus
    - Register all command handlers at CLI startup
    - Route CLI commands through command bus dispatcher
    - Maintain backward compatibility with existing CLI
    - _Requirements: F11-2_

  - [x] 5.3 Update main.rs to initialize command bus

    - Create command bus instance in `main` function
    - Register all command handlers
    - Pass command bus to CLI router
    - Initialize with proper error handling
    - _Requirements: F11-2_

- [x] 6. Checkpoint - Verify Core Implementation

  - Verify all tests pass with property-based tests running 100+ iterations. Ensure compilation with zero warnings. Confirm all exit criteria are satisfied.
  - _Requirements: F11-1, F11-2, F11-3, F11-4_

  - [x] 6.1 Ensure all tests pass

    - Run `cargo test --all` and verify all tests pass
    - Verify property-based tests pass with 100+ iterations
    - Verify no test failures or quarantined tests
    - _Requirements: F11-2, F11-3, F11-4_

  - [x] 6.2 Verify compilation with zero warnings

    - Run `cargo build` and verify no warnings
    - Run `cargo clippy -- -D warnings` and verify no clippy warnings
    - Fix any compilation issues or warnings
    - _Requirements: F11-2_

  - [x] 6.3 Verify exit criteria

    - Confirm all exit criteria checkboxes are complete
    - Document any deviations from plan
    - Verify all requirements are satisfied
    - _Requirements: F11-1, F11-2, F11-3, F11-4_

- [x] 7. Documentation and Examples

  - Create comprehensive documentation for command bus architecture and CQRS patterns. Add inline documentation to all public types and methods with examples.
  - _Requirements: F11-1, F11-4_

  - [x] 7.1 Create command bus documentation

    - Document command bus architecture and design
    - Provide examples of creating and registering handlers
    - Document error handling patterns
    - Create in `automation/docs/command-bus-guide.md`
    - _Requirements: F11-1_

  - [x] 7.2 Create CQRS pattern documentation

    - Document command vs. query separation
    - Provide examples of command and query handlers
    - Document when to use commands vs. queries
    - Create in `automation/docs/cqrs-patterns.md`
    - _Requirements: F11-4_

  - [x] 7.3 Add inline documentation to command bus code

    - Add doc comments to all public types and methods
    - Include examples in doc comments
    - Ensure documentation builds without warnings
    - Update module-level documentation
    - _Requirements: F11-1_

## Validation Commands

After feature completion, run:

```bash
cargo build
cargo test --all
cargo clippy -- -D warnings
```
