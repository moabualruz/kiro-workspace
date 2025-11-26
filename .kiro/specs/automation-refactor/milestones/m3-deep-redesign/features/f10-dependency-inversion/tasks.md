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

### F10.1: Analyze Dependencies and Create Dependency Graph (3 hours)

Analyze the current codebase to identify all instances where high-level modules (commands) depend on low-level modules (infrastructure services), creating a comprehensive dependency graph and prioritized list of refactoring opportunities.

- [ ] 1.1 Parse Rust source code to extract module structure and dependencies
  - Analyze `src/commands/` to identify all infrastructure service imports
  - Analyze `src/infrastructure/` to identify internal dependencies
  - Document all direct dependencies between modules
  - _Requirements: F10-1.1_

- [ ] 1.2 Build dependency graph showing all module relationships
  - Create data structure representing module nodes and edges
  - Identify module levels (high-level vs low-level)
  - Calculate coupling metrics (number of dependents, dependency depth)
  - Generate graph in JSON format for analysis
  - _Requirements: F10-1.2_

- [ ] 1.3 Identify DIP violations (high-level → low-level dependencies)
  - Scan for direct imports of infrastructure types in command modules
  - Identify concrete type instantiation in high-level code
  - Document each violation with file path and line number
  - Categorize violations by severity and impact
  - _Requirements: F10-1.3_

- [ ] 1.4 Prioritize inversion opportunities by impact
  - Calculate number of dependents for each violation
  - Measure coupling strength (how tightly coupled)
  - Assign priority (High, Medium, Low) based on impact
  - Create prioritized list of refactoring candidates
  - _Requirements: F10-1.4_

- [ ] 1.5 Generate analysis report documenting findings
  - Create `.kiro/specs/automation-refactor/milestones/m3-deep-redesign/features/f10-dependency-inversion/context/dependency-analysis.md`
  - Document all violations with locations and impact metrics
  - Include dependency graph visualization
  - Provide recommendations for each violation
  - _Requirements: F10-1.5_

### F10.2: Create Trait Abstractions for Core Services (4 hours)

Design and implement trait-based abstractions for the most critical infrastructure services that are heavily depended upon by high-level modules.

- [ ] 2.1 Design trait abstractions for code generation service
  - Analyze `infrastructure::generation` module to understand contract
  - Identify all methods required by command modules
  - Design `CodeGenerator` trait with clear method signatures
  - Document trait contract with examples
  - _Requirements: F10-2.1, F10-2.2_

- [ ] 2.2 Design trait abstractions for standards enforcement service
  - Analyze `infrastructure::standards` module to understand contract
  - Identify all methods required by command modules
  - Design `StandardsValidator` trait with clear method signatures
  - Document trait contract with examples
  - _Requirements: F10-2.1, F10-2.2_

- [ ] 2.3 Design trait abstractions for storage service
  - Analyze `infrastructure::storage` module to understand contract
  - Identify all methods required by command modules
  - Design `StorageProvider` trait with clear method signatures
  - Document trait contract with examples
  - _Requirements: F10-2.1, F10-2.2_

- [ ] 2.4 Create trait definitions in new `src/core/abstractions/` module
  - Create `src/core/abstractions/mod.rs` with trait re-exports
  - Create `src/core/abstractions/code_generator.rs` with `CodeGenerator` trait
  - Create `src/core/abstractions/standards_validator.rs` with `StandardsValidator` trait
  - Create `src/core/abstractions/storage_provider.rs` with `StorageProvider` trait
  - Add comprehensive documentation and examples for each trait
  - _Requirements: F10-2.2_

- [ ] 2.5 Refactor existing implementations to implement new traits
  - Update `infrastructure::generation::orchestrator` to implement `CodeGenerator` trait
  - Update `infrastructure::standards` to implement `StandardsValidator` trait
  - Update `infrastructure::storage` to implement `StorageProvider` trait
  - Verify all implementations satisfy trait contracts
  - _Requirements: F10-2.3_

- [ ] 2.6 Document trait abstractions with usage examples
  - Create `src/core/abstractions/DESIGN.md` documenting all traits
  - Include examples showing how to implement each trait
  - Include examples showing how to use each trait
  - Document error handling patterns for each trait
  - _Requirements: F10-2.5_

### F10.3: Implement Dependency Injection for Command Modules (4 hours)

Refactor command modules to accept trait implementations as constructor parameters rather than creating them internally, enabling true dependency injection.

- [ ] 3.1 Create dependency injection container
  - Create `src/infrastructure/di/mod.rs` with DI container implementation
  - Implement `ServiceContainer` struct to hold trait implementations
  - Implement builder pattern for easy configuration
  - Support both concrete and trait object injection
  - _Requirements: F10-3.1_

- [ ] 3.2 Refactor project command to use dependency injection
  - Update `commands::project` to accept `CodeGenerator` trait object
  - Remove direct instantiation of `GenerationOrchestrator`
  - Update constructor to accept injected dependencies
  - Verify command still functions correctly
  - _Requirements: F10-3.1, F10-3.2, F10-3.3_

- [ ] 3.3 Refactor generate command to use dependency injection
  - Update `commands::generate` to accept `CodeGenerator` trait object
  - Remove direct instantiation of generation services
  - Update constructor to accept injected dependencies
  - Verify command still functions correctly
  - _Requirements: F10-3.1, F10-3.2, F10-3.3_

- [ ] 3.4 Refactor standards command to use dependency injection
  - Update `commands::standards` to accept `StandardsValidator` trait object
  - Remove direct instantiation of standards services
  - Update constructor to accept injected dependencies
  - Verify command still functions correctly
  - _Requirements: F10-3.1, F10-3.2, F10-3.3_

- [ ] 3.5 Update CLI parser to initialize dependency injection container
  - Modify `cli::parser::CliParser` to create `ServiceContainer`
  - Initialize all trait implementations with production implementations
  - Pass container to command handlers
  - Ensure all commands receive required dependencies
  - _Requirements: F10-3.1, F10-3.2_

- [ ] 3.6 Verify no direct instantiation of concrete types in commands
  - Scan command modules for `new()` calls on infrastructure types
  - Replace any remaining direct instantiation with injected dependencies
  - Verify all dependencies flow through constructor parameters
  - _Requirements: F10-3.3_

### F10.4: Create Mock Implementations for Testing (3 hours)

Implement mock versions of trait abstractions to enable isolated unit testing without external dependencies.

- [ ] 4.1 Create mock `CodeGenerator` implementation
  - Create `tests/mocks/mock_code_generator.rs`
  - Implement `CodeGenerator` trait with test-friendly behavior
  - Support configurable return values for testing different scenarios
  - Document mock usage patterns
  - _Requirements: F10-4.1, F10-4.2_

- [ ] 4.2 Create mock `StandardsValidator` implementation
  - Create `tests/mocks/mock_standards_validator.rs`
  - Implement `StandardsValidator` trait with test-friendly behavior
  - Support configurable validation results for testing
  - Document mock usage patterns
  - _Requirements: F10-4.1, F10-4.2_

- [ ] 4.3 Create mock `StorageProvider` implementation
  - Create `tests/mocks/mock_storage_provider.rs`
  - Implement `StorageProvider` trait with in-memory storage
  - Support configurable storage behavior for testing
  - Document mock usage patterns
  - _Requirements: F10-4.1, F10-4.2_

- [ ] 4.4 Create test utilities module for mock setup
  - Create `tests/test_utils.rs` with helper functions
  - Implement `create_test_container()` to build container with mocks
  - Implement `create_mock_context()` for test setup
  - Document test setup patterns
  - _Requirements: F10-4.1_

### F10.5: Update Existing Tests to Use Dependency Injection (3 hours)

Refactor existing tests to use the new dependency injection system with mock implementations, enabling isolated testing without external dependencies.

- [ ] 5.1 Update project command tests to use mocks
  - Locate existing tests in `tests/commands/project_tests.rs`
  - Refactor tests to use `create_test_container()` with mocks
  - Replace any direct service instantiation with injected mocks
  - Verify all tests pass with mock implementations
  - _Requirements: F10-4.1, F10-4.3_

- [ ] 5.2 Update generate command tests to use mocks
  - Locate existing tests in `tests/commands/generate_tests.rs`
  - Refactor tests to use `create_test_container()` with mocks
  - Replace any direct service instantiation with injected mocks
  - Verify all tests pass with mock implementations
  - _Requirements: F10-4.1, F10-4.3_

- [ ] 5.3 Update standards command tests to use mocks
  - Locate existing tests in `tests/commands/standards_tests.rs`
  - Refactor tests to use `create_test_container()` with mocks
  - Replace any direct service instantiation with injected mocks
  - Verify all tests pass with mock implementations
  - _Requirements: F10-4.1, F10-4.3_

- [ ] 5.4 Verify test coverage is maintained or improved
  - Run `cargo tarpaulin` to measure code coverage
  - Compare coverage before and after refactoring
  - Ensure coverage percentage does not decrease
  - Document any coverage improvements
  - _Requirements: F10-4.5_

- [ ] 5.5 Ensure all tests pass without external dependencies
  - Run `cargo test --all` to verify all tests pass
  - Verify no tests require external services (databases, network, etc.)
  - Verify all tests use mock implementations
  - Document any tests that still require external resources
  - _Requirements: F10-4.5_

### F10.6: Write Property-Based Tests for Dependency Inversion (2 hours)

Implement property-based tests to verify that dependency inversion principles are correctly applied throughout the codebase.

- [ ] 6.1 Write property test for dependency graph acyclicity
  - Create `tests/properties/dependency_graph_properties.rs`
  - Implement property: "For any refactored codebase, dependency graph is acyclic"
  - Generate random module configurations and verify no cycles
  - Run property test with minimum 100 iterations
  - **Feature: automation-refactor, Property 1: Dependency Graph Acyclicity**
  - **Validates: Requirements F10-1**
  - _Requirements: F10-1_

- [ ] 6.2 Write property test for abstraction completeness
  - Create `tests/properties/abstraction_properties.rs`
  - Implement property: "For any trait abstraction, all required methods are present"
  - Generate random trait definitions and verify completeness
  - Run property test with minimum 100 iterations
  - **Feature: automation-refactor, Property 2: Abstraction Completeness**
  - **Validates: Requirements F10-2**
  - _Requirements: F10-2_

- [ ] 6.3 Write property test for dependency injection enforcement
  - Create `tests/properties/injection_properties.rs`
  - Implement property: "For any refactored module, all trait implementations are injected"
  - Generate random module configurations and verify no direct instantiation
  - Run property test with minimum 100 iterations
  - **Feature: automation-refactor, Property 3: Dependency Injection Enforcement**
  - **Validates: Requirements F10-3**
  - _Requirements: F10-3_

- [ ] 6.4 Write property test for test isolation
  - Create `tests/properties/test_isolation_properties.rs`
  - Implement property: "For any test using DI, behavior can be verified without external dependencies"
  - Generate random test scenarios and verify mock implementations work
  - Run property test with minimum 100 iterations
  - **Feature: automation-refactor, Property 4: Test Isolation**
  - **Validates: Requirements F10-4**
  - _Requirements: F10-4_

### F10.7: Checkpoint - Verify All Tests Pass (1 hour)

Validate that all code compiles, all tests pass, and the refactoring is complete.

- [ ] 7.1 Run full build and test suite
  - Execute `cargo build` and verify no compilation errors
  - Execute `cargo test --all` and verify all tests pass
  - Execute `cargo clippy -- -D warnings` and verify no warnings
  - Document any issues found and fixes applied
  - _Requirements: F10-1, F10-2, F10-3, F10-4_

- [ ] 7.2 Verify dependency inversion principles are applied
  - Review refactored code to confirm high-level modules depend only on abstractions
  - Verify no direct instantiation of concrete types in command modules
  - Confirm all dependencies are injected through constructors
  - Document verification results
  - _Requirements: F10-1, F10-2, F10-3_

- [ ] 7.3 Generate final inversion documentation
  - Create `src/core/abstractions/INVERSION_GUIDE.md` with complete guide
  - Document all trait abstractions and their purposes
  - Include examples of how to implement and use each trait
  - Include examples of how to add new implementations
  - Document the dependency injection container and how to use it
  - _Requirements: F10-2.5_

- [ ] 7.4 Ensure all exit criteria are met
  - Verify dependencies analyzed and documented ✓
  - Verify abstractions created ✓
  - Verify dependency injection implemented ✓
  - Verify tests updated ✓
  - Verify `cargo build` succeeds ✓
  - Verify `cargo test --all` passes ✓
  - Verify inversion documentation provided ✓
  - _Requirements: F10-1, F10-2, F10-3, F10-4_

## Validation Commands

After feature completion, run:

```bash
cargo build
cargo test --all
cargo clippy -- -D warnings
cargo tarpaulin --out Html
```
