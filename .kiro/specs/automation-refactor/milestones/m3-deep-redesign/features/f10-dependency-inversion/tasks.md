# Tasks: M3.F10 - Dependency Inversion

## Overview

Feature F10 applies dependency inversion principles to decouple high-level business logic (commands) from low-level implementations (infrastructure services). This refactoring introduces trait-based abstractions and dependency injection to improve testability, maintainability, and flexibility.

## Exit Criteria

- [ ] Dependencies analyzed and documented
- [ ] Trait abstractions created for all identified opportunities
- [ ] Dependency injection implemented throughout codebase
- [ ] Tests updated to use mocks and dependency injection
- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo test --all` passes with maintained or improved coverage
- [ ] Inversion documentation provided with examples

## Tasks

### F10.1: Analyze Dependencies and Create Dependency Graph (2 hours)

Analyze the current codebase to identify all instances where high-level modules (commands) depend on low-level modules (infrastructure services), creating a comprehensive dependency graph and prioritized list of refactoring opportunities.

- [ ] 1.1 Analyze command module dependencies
  - Review `src/commands/` to identify all infrastructure service imports
  - Document direct imports from `src/infrastructure/` in command modules
  - Identify concrete type instantiation in command code
  - Create list of all dependencies with file locations
  - _Requirements: F10-1.1_

- [ ] 1.2 Identify high-priority DIP violations
  - Focus on most-used infrastructure services (generation, standards, storage)
  - Identify which commands directly depend on concrete implementations
  - Document violations with file paths and line numbers
  - Prioritize by number of dependents and coupling strength
  - _Requirements: F10-1.3_

- [ ] 1.3 Generate dependency analysis report
  - Create `.kiro/specs/automation-refactor/milestones/m3-deep-redesign/features/f10-dependency-inversion/context/dependency-analysis.md`
  - Document identified violations with locations and impact
  - List prioritized refactoring opportunities (High/Medium/Low)
  - Provide recommendations for each violation
  - _Requirements: F10-1.5_

### F10.2: Create Core Abstractions Module and Trait Definitions (3 hours)

Create a centralized `core/abstractions` module and define trait-based abstractions for the most critical infrastructure services.

- [ ] 2.1 Create core abstractions module structure
  - Create `src/core/abstractions/mod.rs` with module organization
  - Create `src/core/abstractions/code_generator.rs` for code generation trait
  - Create `src/core/abstractions/standards_validator.rs` for standards validation trait
  - Create `src/core/abstractions/storage_provider.rs` for storage trait
  - Add re-exports in `mod.rs` for public API
  - _Requirements: F10-2.2_

- [ ] 2.2 Define CodeGenerator trait abstraction
  - Analyze `infrastructure::generation::orchestrator` to understand contract
  - Define `CodeGenerator` trait with all required methods
  - Document each method with clear contracts and error handling
  - Include examples of trait usage
  - _Requirements: F10-2.1, F10-2.2_

- [ ] 2.3 Define StandardsValidator trait abstraction
  - Analyze `infrastructure::standards` module to understand contract
  - Define `StandardsValidator` trait with all required methods
  - Document each method with clear contracts and error handling
  - Include examples of trait usage
  - _Requirements: F10-2.1, F10-2.2_

- [ ] 2.4 Define StorageProvider trait abstraction
  - Analyze `infrastructure::storage` module to understand contract
  - Define `StorageProvider` trait with all required methods
  - Document each method with clear contracts and error handling
  - Include examples of trait usage
  - _Requirements: F10-2.1, F10-2.2_

- [ ] 2.5 Implement traits on existing infrastructure types
  - Update `infrastructure::generation::orchestrator` to implement `CodeGenerator`
  - Update `infrastructure::standards` to implement `StandardsValidator`
  - Update `infrastructure::storage` to implement `StorageProvider`
  - Verify implementations compile and satisfy trait contracts
  - _Requirements: F10-2.3_

- [ ] 2.6 Document abstractions with design guide
  - Create `src/core/abstractions/DESIGN.md` with trait documentation
  - Include implementation examples for each trait
  - Document error handling patterns
  - Provide guidance on adding new trait implementations
  - _Requirements: F10-2.5_

### F10.3: Implement Dependency Injection Container (2 hours)

Create a dependency injection container to manage trait implementations and provide them to command modules.

- [ ] 3.1 Create DI container module
  - Create `src/infrastructure/di/mod.rs` with DI container
  - Implement `ServiceContainer` struct to hold trait implementations
  - Implement builder pattern for configuration
  - Support both concrete and trait object injection
  - _Requirements: F10-3.1_

- [ ] 3.2 Refactor command modules to accept injected dependencies
  - Update `commands::project` to accept `CodeGenerator` trait object
  - Update `commands::generate` to accept `CodeGenerator` trait object
  - Update `commands::standards` to accept `StandardsValidator` trait object
  - Remove direct instantiation of infrastructure types
  - _Requirements: F10-3.1, F10-3.2, F10-3.3_

- [ ] 3.3 Update CLI initialization to use DI container
  - Modify CLI parser to create and initialize `ServiceContainer`
  - Pass container to command handlers
  - Ensure all commands receive required dependencies
  - Verify no direct instantiation of concrete types in commands
  - _Requirements: F10-3.1, F10-3.2_

### F10.4: Create Mock Implementations for Testing (2 hours)

Implement mock versions of trait abstractions to enable isolated unit testing without external dependencies.

- [ ] 4.1 Create mock implementations module
  - Create `tests/mocks/mod.rs` with mock implementations
  - Create `tests/mocks/mock_code_generator.rs` with `CodeGenerator` mock
  - Create `tests/mocks/mock_standards_validator.rs` with `StandardsValidator` mock
  - Create `tests/mocks/mock_storage_provider.rs` with `StorageProvider` mock
  - _Requirements: F10-4.1, F10-4.2_

- [ ] 4.2 Create test utilities for DI setup
  - Create `tests/test_utils.rs` with helper functions
  - Implement `create_test_container()` to build container with mocks
  - Implement `create_mock_context()` for test setup
  - Document test setup patterns and usage
  - _Requirements: F10-4.1_

### F10.5: Update Existing Tests to Use Dependency Injection (2 hours)

Refactor existing tests to use the new dependency injection system with mock implementations.

- [ ] 5.1 Update command tests to use DI container
  - Locate existing tests for project, generate, and standards commands
  - Refactor tests to use `create_test_container()` with mocks
  - Replace any direct service instantiation with injected mocks
  - Verify all tests pass with mock implementations
  - _Requirements: F10-4.1, F10-4.3_

- [ ] 5.2 Verify test coverage and functionality
  - Run `cargo test --all` to verify all tests pass
  - Verify no tests require external services
  - Verify all tests use mock implementations
  - Document any coverage changes
  - _Requirements: F10-4.5_

### F10.6: Write Property-Based Tests for Dependency Inversion (1 hour)

Implement property-based tests to verify that dependency inversion principles are correctly applied.

- [ ] 6.1 Write property test for abstraction completeness
  - Create `tests/properties/abstraction_properties.rs`
  - Implement property: "For any trait abstraction, all required methods are present"
  - Run property test with minimum 100 iterations
  - **Feature: automation-refactor, Property 1: Abstraction Completeness**
  - **Validates: Requirements F10-2**
  - _Requirements: F10-2_

- [ ] 6.2 Write property test for dependency injection enforcement
  - Create `tests/properties/injection_properties.rs`
  - Implement property: "For any refactored module, all trait implementations are injected"
  - Run property test with minimum 100 iterations
  - **Feature: automation-refactor, Property 2: Dependency Injection Enforcement**
  - **Validates: Requirements F10-3**
  - _Requirements: F10-3_

- [ ] 6.3 Write property test for test isolation
  - Create `tests/properties/test_isolation_properties.rs`
  - Implement property: "For any test using DI, behavior can be verified without external dependencies"
  - Run property test with minimum 100 iterations
  - **Feature: automation-refactor, Property 3: Test Isolation**
  - **Validates: Requirements F10-4**
  - _Requirements: F10-4_

### F10.7: Final Validation and Documentation (1 hour)

Validate that all code compiles, all tests pass, and create final documentation.

- [ ] 7.1 Run full build and test suite
  - Execute `cargo build` and verify no compilation errors
  - Execute `cargo test --all` and verify all tests pass
  - Execute `cargo clippy -- -D warnings` and verify no warnings
  - _Requirements: F10-1, F10-2, F10-3, F10-4_

- [ ] 7.2 Create final inversion guide
  - Create `src/core/abstractions/INVERSION_GUIDE.md` with complete guide
  - Document all trait abstractions and their purposes
  - Include examples of how to implement and use each trait
  - Document the dependency injection container and how to use it
  - _Requirements: F10-2.5_

- [ ] 7.3 Verify all exit criteria are met
  - Confirm dependencies analyzed and documented
  - Confirm abstractions created
  - Confirm dependency injection implemented
  - Confirm tests updated
  - Confirm `cargo build` succeeds
  - Confirm `cargo test --all` passes
  - Confirm inversion documentation provided
  - _Requirements: F10-1, F10-2, F10-3, F10-4_

## Validation Commands

After feature completion, run:

```bash
cargo build
cargo test --all
cargo clippy -- -D warnings
cargo tarpaulin --out Html
```
