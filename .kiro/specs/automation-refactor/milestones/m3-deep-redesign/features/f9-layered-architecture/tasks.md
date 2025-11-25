# Implementation Plan: M3.F9 - Modular Layered Architecture

## Overview

This implementation plan establishes clear architectural layers with explicit separation of concerns. The plan follows a bottom-up approach: establish layer definitions and module organization, then refactor existing code into layers, then implement layer boundary enforcement, and finally verify and document the architecture.

## Phase 1: Layer Definition and Module Organization

- [ ] 1. Define layer structure and module organization

  - Create `src/domain/` directory for domain layer
  - Create `src/application/` directory for application layer
  - Reorganize existing `src/infrastructure/` for clarity
  - Reorganize existing `src/cli/` as presentation layer
  - Create `src/lib.rs` re-exports for each layer
  - _Requirements: F9-1, F9-3_

  - [ ] 1.1 Create domain layer module structure
    - Create `src/domain/mod.rs` with layer documentation
    - Create `src/domain/entity.rs` for entity trait
    - Create `src/domain/value_object.rs` for value object trait
    - Create `src/domain/service.rs` for domain service trait
    - Create `src/domain/repository.rs` for repository interface
    - Create `src/domain/error.rs` for domain errors
    - Set up re-exports in `src/domain/mod.rs`
    - _Requirements: F9-1, F9-4_

  - [ ] 1.2 Create application layer module structure
    - Create `src/application/mod.rs` with layer documentation
    - Create `src/application/use_case.rs` for use case trait
    - Create `src/application/service.rs` for application service trait
    - Create `src/application/dto.rs` for request/response DTOs
    - Create `src/application/error.rs` for application errors
    - Set up re-exports in `src/application/mod.rs`
    - _Requirements: F9-1, F9-4_

  - [ ] 1.3 Reorganize infrastructure layer for clarity
    - Review existing `src/infrastructure/` structure
    - Ensure all infrastructure modules are properly organized
    - Create `src/infrastructure/repository/` for repository implementations
    - Create `src/infrastructure/client/` for API clients
    - Create `src/infrastructure/config/` for configuration
    - Update `src/infrastructure/mod.rs` with clear documentation
    - _Requirements: F9-1, F9-3_

  - [ ] 1.4 Document presentation layer (CLI)
    - Review existing `src/cli/` structure
    - Create `src/cli/LAYER_DOCUMENTATION.md` explaining presentation layer
    - Document CLI command handlers as presentation components
    - Document CLI error handling as presentation concern
    - _Requirements: F9-1, F9-4_


- [ ] 2. Checkpoint - Module structure in place
  - Ensure all tests pass, ask the user if questions arise.

## Phase 2: Refactor Existing Code into Layers


- [ ] 3. Refactor core module into domain layer
  - Move `src/core/entity.rs` concepts to `src/domain/entity.rs`
  - Move `src/core/error.rs` domain errors to `src/domain/error.rs`
  - Create domain entity trait with identity and validation
  - Create value object trait with equality and validation
  - Create domain service trait for cross-entity logic
  - Create repository interface trait (abstract persistence)
  - Update `src/core/mod.rs` to re-export domain types
  - _Requirements: F9-1, F9-3, F9-4_

  - [ ]* 3.1 Write property tests for domain layer structure
    - **Property 1: Layer Dependency Acyclicity** - Verify no circular dependencies in domain layer
    - **Property 2: Single Responsibility per Module** - Verify each domain module has one concern
    - **Validates: Requirements F9-2, F9-3**

- [ ] 4. Create application layer from existing commands

  - Analyze existing `src/commands/` for use case patterns
  - Create use case trait in `src/application/use_case.rs`
  - Create application service trait in `src/application/service.rs`
  - Create DTOs for common command patterns
  - Refactor command handlers to use application layer
  - _Requirements: F9-1, F9-3, F9-4_

  - [ ]* 4.1 Write property tests for application layer
    - **Property 1: Layer Dependency Acyclicity** - Verify application only depends on domain and infrastructure
    - **Property 3: Layer Boundary Enforcement** - Verify application doesn't depend on presentation
    - **Validates: Requirements F9-2, F9-3**


- [ ] 5. Refactor infrastructure implementations
  - Review existing infrastructure modules for layer compliance
  - Ensure all infrastructure modules only depend on domain
  - Create repository implementations in `src/infrastructure/repository/`
  - Create API client implementations in `src/infrastructure/client/`
  - Create configuration provider in `src/infrastructure/config/`
  - Verify no infrastructure module depends on application or presentation
  - _Requirements: F9-1, F9-3_

  - [ ]* 5.1 Write property tests for infrastructure layer
    - **Property 1: Layer Dependency Acyclicity** - Verify no circular dependencies in infrastructure
    - **Property 3: Layer Boundary Enforcement** - Verify infrastructure only depends on domain
    - **Validates: Requirements F9-2, F9-3**


- [ ] 6. Verify presentation layer (CLI) boundaries
  - Ensure CLI only depends on application layer
  - Verify CLI doesn't directly depend on infrastructure
  - Verify CLI doesn't directly depend on domain
  - Document CLI as presentation layer
  - _Requirements: F9-1, F9-2_

  - [ ]* 6.1 Write property tests for presentation layer
    - **Property 1: Layer Dependency Acyclicity** - Verify no circular dependencies in CLI
    - **Property 3: Layer Boundary Enforcement** - Verify presentation only depends on application
    - **Validates: Requirements F9-2, F9-3**


- [ ] 7. Checkpoint - Code refactored into layers
  - Ensure all tests pass, ask the user if questions arise.

## Phase 3: Layer Boundary Enforcement

- [ ] 8. Implement compilation-time dependency verification
  - Create `src/architecture/mod.rs` for architecture verification
  - Set up cargo features for layer isolation (optional)
  - Configure visibility rules to enforce boundaries
  - Add compile-time checks using `#[deny(unsafe_code)]` and visibility
  - Document layer dependency rules in code comments
  - _Requirements: F9-2_

  - [ ] 8.1 Create architecture verification module
    - Create `src/architecture/mod.rs` with layer definitions
    - Document allowed dependencies between layers
    - Add compile-time assertions for layer boundaries
    - Create documentation of dependency rules
    - _Requirements: F9-2, F9-4_

  - [ ] 8.2 Verify no cross-layer violations
    - Run `cargo check` to verify compilation
    - Run `cargo clippy` to check for violations
    - Manually verify no presentation depends on infrastructure
    - Manually verify no domain depends on other layers
    - Document any exceptions with justification
    - _Requirements: F9-2_

- [ ] 9. Write integration tests for layer boundaries
  - Create `tests/layer_boundaries_test.rs`
  - Test that application layer works with real infrastructure
  - Test that presentation layer works with real application layer
  - Test complete workflows through all layers
  - Verify error propagation across layers
  - _Requirements: F9-1, F9-2, F9-3_

  - [ ]* 9.1 Write property tests for layer boundaries
    - **Property 3: Layer Boundary Enforcement** - Verify all dependencies follow layer rules
    - **Property 5: Module Classification Completeness** - Verify all modules are classified
    - **Validates: Requirements F9-2, F9-1**

- [ ] 10. Checkpoint - Layer boundaries enforced
  - Ensure all tests pass, ask the user if questions arise.

## Phase 4: Module Interface Documentation

- [ ] 11. Document domain layer interfaces
  - Create `src/domain/INTERFACES.md` documenting public API
  - Document entity trait with examples
  - Document value object trait with examples
  - Document domain service trait with examples
  - Document repository interface with examples
  - Document domain error types
  - _Requirements: F9-4_

  - [ ] 11.1 Create domain layer interface specifications
    - Document all public types in domain layer
    - Document all public functions in domain layer
    - Provide usage examples for each interface
    - Document error handling patterns
    - _Requirements: F9-4_

- [ ] 12. Document application layer interfaces
  - Create `src/application/INTERFACES.md` documenting public API
  - Document use case trait with examples
  - Document application service trait with examples
  - Document DTO structures with examples
  - Document application error types
  - _Requirements: F9-4_

  - [ ] 12.1 Create application layer interface specifications
    - Document all public types in application layer
    - Document all public functions in application layer
    - Provide usage examples for each interface
    - Document error handling patterns
    - _Requirements: F9-4_

- [ ] 13. Document infrastructure layer interfaces
  - Create `src/infrastructure/INTERFACES.md` documenting public API
  - Document repository implementations
  - Document API client implementations
  - Document configuration provider
  - Document error handling patterns
  - _Requirements: F9-4_

  - [ ] 13.1 Create infrastructure layer interface specifications
    - Document all public types in infrastructure layer
    - Document all public functions in infrastructure layer
    - Provide usage examples for each interface
    - Document error handling patterns
    - _Requirements: F9-4_

- [ ] 14. Document presentation layer interfaces
  - Create `src/cli/INTERFACES.md` documenting public API
  - Document CLI command handlers
  - Document error response formatting
  - Document output formatting
  - _Requirements: F9-4_

  - [ ] 14.1 Create presentation layer interface specifications
    - Document all public types in presentation layer
    - Document all public functions in presentation layer
    - Provide usage examples for each interface
    - Document error handling patterns
    - _Requirements: F9-4_

- [ ] 15. Checkpoint - Interfaces documented
  - Ensure all tests pass, ask the user if questions arise.

## Phase 5: Final Verification and Documentation

- [ ] 16. Run comprehensive test suite
  - Run `cargo test --all` to verify all tests pass
  - Run `cargo test --all --doc` to verify documentation examples
  - Run `cargo clippy --all-targets` to verify code quality
  - Verify code coverage for each layer
  - _Requirements: F9-1, F9-2, F9-3_

  - [ ] 16.1 Verify architectural compliance
    - Check that all modules are classified into exactly one layer
    - Verify no circular dependencies exist
    - Verify each module has single responsibility
    - Verify all public interfaces are documented
    - _Requirements: F9-1, F9-2, F9-3, F9-4_

  - [ ] 16.2 Generate architecture documentation
    - Create `ARCHITECTURE.md` documenting layer structure
    - Document layer responsibilities and boundaries
    - Document component interactions across layers
    - Document error handling across layers
    - Provide architecture diagrams
    - _Requirements: F9-1, F9-4_

- [ ] 17. Final checkpoint - All tests passing
  - Ensure all tests pass, ask the user if questions arise.

## Exit Criteria Verification

- [ ] Architectural layers defined (domain, application, infrastructure, presentation)
- [ ] Dependency boundaries enforced (no violations)
- [ ] Separation of concerns applied (each module has single responsibility)
- [ ] Module interfaces documented (all public APIs documented)
- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo test --all` passes
- [ ] Architecture documentation provided (ARCHITECTURE.md)
