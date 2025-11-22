# Tasks: M1.F2 - Directory Reorganization

## Overview

Feature F2 tasks for reorganizing the project directory structure to follow Rust best practices and improve maintainability.

## Exit Criteria

- [x] Directory structure reorganized
- [x] All modules properly organized
- [x] Source files in correct locations
- [x] Configuration and resources organized
- [x] `cargo build` succeeds
- [ ] `cargo test --all` passes
- [ ] No functionality lost
- [ ] All compiler warnings fixed

## Tasks

- [x] 1. Research and Plan Directory Structure
  - Analyze current directory structure and module organization
  - Review Rust best practices from [architecture-patterns/rust/modular-composition.md](../../../../../../architecture-patterns/rust/modular-composition.md)
  - Review project structure best practices from [best-practices/project-structures/rust-axum.md](../../../../../../best-practices/project-structures/rust-axum.md)
  - Document target structure following Rust conventions
  - Identify configuration files that need organization
  - Identify resource files that need organization
  - _Requirements: F2-1, F2-2, F2-3_

- [x] 2. Create Directory Infrastructure
  - Create `config/` directory for configuration files
  - Create `resources/` directory for resource files
  - Create `benches/` directory for benchmark files
  - Verify directory structure matches design
  - _Requirements: F2-3_

- [x] 3. Organize Module Structure
  - Review current module organization in `src/`
  - Ensure modules follow Rust naming conventions (snake_case)
  - Verify module hierarchy reflects domain structure
  - Add or update module documentation comments
  - Ensure public/private boundaries are clear
  - _Requirements: F2-1_

- [x] 4. Organize Source Files
  - Review file sizes and split large files if needed
  - Ensure consistent file naming conventions
  - Verify no circular dependencies exist
  - Update module declarations in `mod.rs` files
  - _Requirements: F2-2_

- [x] 5. Update Import Paths and Module Declarations
  - Audit all import statements for correctness
  - Update relative imports to match new structure
  - Verify all module paths are correct
  - Check for any broken imports
  - _Requirements: F2-2_

- [x] 6. Organize Configuration Files
  - Identify all configuration files in project root
  - Move configuration files to `config/` directory
  - Update file references in code
  - Update Cargo.toml if needed for config paths
  - _Requirements: F2-3_

- [x] 7. Organize Resource Files
  - Identify all resource files (templates, schemas, examples)
  - Move resource files to `resources/` directory
  - Update file references in code
  - Verify resource loading paths are correct
  - _Requirements: F2-3_

- [x] 8. Verify Compilation and Tests
  - Run `cargo build` to verify compilation
  - Run `cargo test --all` to verify all tests pass
  - Run `cargo clippy -- -D warnings` to check for warnings
  - Run `cargo fmt --check` to verify formatting
  - _Requirements: F2-1, F2-2, F2-3_

- [x] 9. Document Final Structure
  - Create or update ARCHITECTURE.md with final structure
  - Document module organization and purposes
  - Document configuration file locations
  - Document resource file locations
  - Add module-level documentation comments
  - _Requirements: F2-1, F2-2, F2-3_

- [x] 10. Fix Test Compilation Errors

  - Fix missing imports in `tests/graphql_generator_test.rs`
  - Fix missing imports in other test files with compilation errors
  - Ensure all test types are properly imported from the crate
  - Verify no unused imports remain
  - _Requirements: F2-1, F2-2, F2-3_

- [x] 11. Final Validation and Build Verification

  - Fix any remaining compiler warnings (unused imports, etc.)
  - Run `cargo build --release` to verify full compilation
  - Run `cargo test --all` to verify all tests pass
  - Run `cargo clippy -- -D warnings` to ensure zero warnings
  - Run `cargo fmt --check` to verify code formatting
  - Verify no functionality has been lost
  - Check that all imports are correct
  - Verify directory structure matches design
  - _Requirements: F2-1, F2-2, F2-3_

- [x] 12. Fix Test Compilation Errors - Learning System Integration Tests






  - Fix missing imports in `tests/learning_system_integration_tests.rs`
  - Resolve `ResourceMetadata` type not found errors
  - Resolve `LoadedResource` type not found errors
  - Resolve `LearningSystemConfig` type not found errors
  - Remove unused imports (e.g., `workspace_tools::learning::prelude::*`)
  - Verify all test types are properly imported from the crate
  - _Requirements: F2-1, F2-2_





- [ ] 13. Fix Test Compilation Errors - Validation Phase Tests

  - Fix missing imports in `tests/validation_phase_test.rs`
  - Resolve `ValidationPhaseIssue` type not found errors (use `ValidationPhaseResult` or correct type)
  - Verify all validation phase types are properly imported
  - Ensure test code matches the actual API
  - _Requirements: F2-1, F2-2_


- [x] 14. Fix Test Compilation Errors - AI Automation Interaction Tests




  - Fix missing imports in `tests/ai_automation_interaction_integration_test.rs`
  - Resolve any type not found errors
  - Verify all AI automation types are properly imported
  - _Requirements: F2-1, F2-2_



- [x] 15. Fix Compiler Warnings




  - Fix unused variable warning in `src/infrastructure/testing/fs_snapshot.rs:316`
  - Prefix unused variables with underscore or remove if not needed
  - Run `cargo clippy -- -D warnings` to ensure zero warnings
  - _Requirements: F2-1_



- [ ] 16. Final Test Verification

  - Run `cargo test --all` to verify all tests pass
  - Run `cargo build --release` to verify full compilation
  - Run `cargo clippy -- -D warnings` to ensure zero warnings
  - Run `cargo fmt --check` to verify code formatting
  - Verify no functionality has been lost
  - _Requirements: F2-1, F2-2, F2-3_

## Validation Commands

After feature completion, run:

```bash
cargo build --release
cargo test --all
cargo clippy -- -D warnings
cargo fmt --check
```
