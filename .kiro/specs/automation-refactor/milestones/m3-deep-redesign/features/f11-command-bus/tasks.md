# Tasks: M3.F11 - Command Bus Implementation

## Overview

Feature F11 implements a command bus pattern for centralized CLI command dispatch and CQRS (Command Query Responsibility Segregation) pattern separation. Tasks are organized to build incrementally from core abstractions through integration with existing CLI infrastructure.

## Exit Criteria

- [ ] Command patterns analyzed and documented
- [ ] Command bus core implemented with trait-based design
- [ ] Command handlers created with validation and error handling
- [ ] CQRS patterns applied with clear separation
- [ ] Property-based tests verify correctness properties
- [ ] `cargo build` succeeds with zero warnings
- [ ] `cargo test --all` passes
- [ ] Command bus documentation provided

## Tasks

### F11.1: Analyze Command Patterns and Design Core Abstractions

- [ ] 1.1 Analyze existing CLI command handling in `automation/src/commands/` and `automation/src/cli/`
  - Document current command dispatch patterns
  - Identify all command types (state-modifying vs. data-retrieval)
  - _Requirements: F11-1_

- [ ] 1.2 Research CQRS patterns and document separation strategy
  - Document command vs. query responsibilities
  - Plan handler module organization
  - Document error handling approach
  - _Requirements: F11-1_

- [ ] 1.3 Create core command bus module structure
  - Create `automation/src/core/command_bus/mod.rs`
  - Create `automation/src/core/command_bus/command.rs` for Command trait
  - Create `automation/src/core/command_bus/handler.rs` for CommandHandler trait
  - Create `automation/src/core/command_bus/bus.rs` for CommandBus implementation
  - Create `automation/src/core/command_bus/error.rs` for CommandError type
  - Update `automation/src/core/mod.rs` to re-export command bus types
  - _Requirements: F11-2_

### F11.2: Implement Command Bus Core

- [ ] 2.1 Implement Command trait with associated types
  - Define `Command` trait with `Output` and `Error` associated types
  - Ensure `Send + Sync` bounds for thread safety
  - Add documentation with examples
  - _Requirements: F11-2_

- [ ] 2.2 Implement CommandHandler trait
  - Define `CommandHandler<C: Command>` trait with async `handle` method
  - Ensure `Send + Sync` bounds
  - Add documentation with examples
  - _Requirements: F11-3_

- [ ] 2.3 Implement CommandError enum
  - Define error variants: `ValidationError`, `ExecutionError`, `NotFound`, `Conflict`
  - Implement `Display` and `Error` traits
  - Add context information to errors
  - _Requirements: F11-3_

- [ ] 2.4 Implement CommandBus dispatcher
  - Create `CommandBus` struct with handler registry (using `DashMap` for thread-safe access)
  - Implement `register_handler` method for registering handlers
  - Implement `dispatch` method for routing commands to handlers
  - Use `TypeId` for type-safe handler lookup
  - Handle type resolution and routing errors
  - _Requirements: F11-2_

- [ ]* 2.5 Write property test for command immutability
  - **Feature: automation-refactor, Property 1: Command Immutability**
  - **Validates: Requirements F11-2**
  - Generate random command instances and verify fields cannot be modified after creation
  - Test with multiple command types

- [ ]* 2.6 Write property test for handler registration uniqueness
  - **Feature: automation-refactor, Property 2: Handler Registration Uniqueness**
  - **Validates: Requirements F11-2**
  - Register multiple handlers for same command type and verify most recent is used
  - Test handler replacement behavior

- [ ]* 2.7 Write property test for command dispatch routing
  - **Feature: automation-refactor, Property 3: Command Dispatch Routing**
  - **Validates: Requirements F11-2**
  - Register handlers for multiple command types and verify correct routing
  - Test with various command types and verify correct handler invocation

### F11.3: Implement Command Handlers with Validation and Error Handling

- [ ] 3.1 Create command handler trait implementations
  - Create example command handlers in `automation/src/core/command_bus/handlers/`
  - Implement handlers for existing CLI commands (scaffold, generate, test, lint)
  - Each handler implements `CommandHandler` trait
  - _Requirements: F11-3_

- [ ] 3.2 Implement validation in command handlers
  - Add validation logic to each handler's `handle` method
  - Validate command fields before processing
  - Return `CommandError::ValidationError` for invalid inputs
  - Document validation rules
  - _Requirements: F11-3_

- [ ] 3.3 Implement error handling and context propagation
  - Wrap business logic errors with context information
  - Return appropriate `CommandError` variants
  - Include command type, failure reason, and affected resource in error messages
  - _Requirements: F11-3_

- [ ]* 3.4 Write property test for handler validation enforcement
  - **Feature: automation-refactor, Property 4: Handler Validation Enforcement**
  - **Validates: Requirements F11-3**
  - Generate invalid commands and verify handlers return validation errors
  - Verify no state modifications occur on validation failure

- [ ]* 3.5 Write property test for error context preservation
  - **Feature: automation-refactor, Property 7: Error Context Preservation**
  - **Validates: Requirements F11-3**
  - Generate various error conditions and verify error messages contain sufficient context
  - Test error message format and content

### F11.4: Apply CQRS Patterns and Separate Concerns

- [ ] 4.1 Create Query trait and QueryHandler trait
  - Define `Query` trait with `Output` and `Error` associated types
  - Define `QueryHandler<Q: Query>` trait with async `handle` method
  - Ensure `Send + Sync` bounds
  - Place in separate module: `automation/src/core/command_bus/query.rs`
  - _Requirements: F11-4_

- [ ] 4.2 Separate command and query handlers into distinct modules
  - Create `automation/src/core/command_bus/commands/` for command handlers
  - Create `automation/src/core/command_bus/queries/` for query handlers
  - Move existing command handlers to commands module
  - Create query handlers for read-only operations
  - _Requirements: F11-4_

- [ ] 4.3 Implement QueryBus for query dispatch
  - Create `QueryBus` struct similar to `CommandBus`
  - Implement `register_handler` and `dispatch` methods
  - Ensure queries cannot modify state (enforced through type system)
  - _Requirements: F11-4_

- [ ]* 4.4 Write property test for CQRS command isolation
  - **Feature: automation-refactor, Property 5: CQRS Command Isolation**
  - **Validates: Requirements F11-4**
  - Verify command handlers modify state and return `Result<(), Error>`
  - Test that commands do not return data to caller

- [ ]* 4.5 Write property test for CQRS query isolation
  - **Feature: automation-refactor, Property 6: CQRS Query Isolation**
  - **Validates: Requirements F11-4**
  - Verify query handlers do not modify state
  - Test that queries only return data without side effects

### F11.5: Integrate Command Bus with CLI Infrastructure

- [ ] 5.1 Create CLI command bus integration layer
  - Create `automation/src/cli/command_bus_integration.rs`
  - Implement conversion from CLI arguments to command objects
  - Implement conversion from command results to CLI output
  - _Requirements: F11-2_

- [ ] 5.2 Update CLI router to use command bus
  - Modify `automation/src/cli/router.rs` to dispatch through command bus
  - Register all command handlers at CLI startup
  - Route CLI commands through command bus dispatcher
  - Maintain backward compatibility with existing CLI
  - _Requirements: F11-2_

- [ ] 5.3 Update main.rs to initialize command bus
  - Create command bus instance in `main` function
  - Register all command handlers
  - Pass command bus to CLI router
  - _Requirements: F11-2_

### F11.6: Checkpoint - Verify Core Implementation

- [ ] 6.1 Ensure all tests pass
  - Run `cargo test --all` and verify all tests pass
  - Verify property-based tests pass with 100+ iterations
  - _Requirements: F11-2, F11-3, F11-4_

- [ ] 6.2 Verify compilation with zero warnings
  - Run `cargo build` and verify no warnings
  - Run `cargo clippy -- -D warnings` and verify no clippy warnings
  - _Requirements: F11-2_

- [ ] 6.3 Verify exit criteria
  - Confirm all exit criteria checkboxes are complete
  - Document any deviations from plan
  - _Requirements: F11-1, F11-2, F11-3, F11-4_

### F11.7: Documentation and Examples

- [ ] 7.1 Create command bus documentation
  - Document command bus architecture and design
  - Provide examples of creating and registering handlers
  - Document error handling patterns
  - Create in `automation/docs/command-bus-guide.md`
  - _Requirements: F11-1_

- [ ] 7.2 Create CQRS pattern documentation
  - Document command vs. query separation
  - Provide examples of command and query handlers
  - Document when to use commands vs. queries
  - Create in `automation/docs/cqrs-patterns.md`
  - _Requirements: F11-4_

- [ ] 7.3 Add inline documentation to command bus code
  - Add doc comments to all public types and methods
  - Include examples in doc comments
  - Ensure documentation builds without warnings
  - _Requirements: F11-1_

## Validation Commands

After feature completion, run:

```bash
cargo build
cargo test --all
cargo clippy -- -D warnings
```
