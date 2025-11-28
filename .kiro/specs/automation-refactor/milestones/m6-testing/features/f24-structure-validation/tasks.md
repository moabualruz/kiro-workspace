# Implementation Plan: M6.F24 - Structure Validation

## Overview

Implementation plan for the Structure Validation feature (F24). This feature provides comprehensive validation of workspace structure, test file locations, documentation completeness, and import dependencies. The implementation follows a modular architecture with four independent validators that can be composed together.

## Milestone Dependencies

- **Depends on**: M6 core infrastructure (validation framework, reporting)
- **Blocks**: M6.F25+ (other validation features)
- **Parallel with**: M6.F23 (Test Automation)

## Implementation Approach

The structure validation system requires implementation of:

1. **Core module setup** - Module structure, types, configuration, error handling
2. **Workspace structure validator** - Directory verification with language-specific patterns
3. **Test file location validator** - Test file discovery and location verification
4. **Documentation verification** - Required documentation file checking
5. **Import validation** - Import graph construction and circular dependency detection
6. **Orchestrator integration** - Wire validators with proper configuration and reporting
7. **CLI integration** - Create CLI command for structure validation
8. **Testing and validation** - Comprehensive test suite and exit criteria validation

**Total Estimated Time**: 16 hours

## Exit Criteria

- [ ] All four validators fully implemented and functional
- [ ] Validation orchestrator coordinates all validators with proper configuration
- [ ] Report generation supports multiple formats (console, JSON, GitHub)
- [ ] Exit codes properly signal validation results (0, 1, 2, 3, 4)
- [ ] Property-based tests pass for all 6 correctness properties (100+ iterations each)
- [ ] CLI command integrated and working
- [ ] All tests passing (unit, integration, property-based)
- [ ] Feature documentation complete

---

- [x] 1. Set up structure validation module and core types

  - [x] 1.1 Create module structure and organization

    - Create `src/structure_validation/` module directory
    - Create `mod.rs` with module exports
    - Create submodules: `validators/`, `orchestrator/`, `config/`, `error/`, `report/`
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 1.2 Define core types and traits
    - Define `ValidationResult` struct with validator name, status, violations, timestamp, duration
    - Define `Violation` struct with type, severity, message, location, suggestion
    - Define `Validator` trait with `validate()` method
    - Define `StructureValidationOrchestrator` trait
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 1.3 Implement configuration types and loading
    - Define `StructureValidationConfig` struct with workspace, tests, documentation, imports sections
    - Implement configuration loading from YAML/JSON files
    - Implement configuration validation
    - Provide sensible defaults for all validators

    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 1.4 Implement error handling
    - Define custom error types for configuration, file system, parse errors
    - Implement error messages with context and suggestions
    - Implement error recovery strategies
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 1.5 Write unit tests for core types and configuration

    - Test configuration loading from files
    - Test configuration validation
    - Test error handling for invalid configurations
    - Test default configuration values
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

- [ ] 2. Implement workspace structure validator

  - [x] 2.1 Create workspace structure validator module

  - [ ] 2.1 Create workspace structure validator module
    - Create `src/structure_validation/validators/workspace.rs`
    - Implement `WorkspaceStructureValidator` struct
    - Implement `Validator` trait for workspace validator
    - _Requirements: F24-1_

  - [ ] 2.2 Implement directory discovery and verification
    - Implement directory existence checking
    - Implement recursive directory traversal
    - Implement directory comparison against required directories
    - _Requirements: F24-1_

  - [ ] 2.3 Add language-specific directory patterns
    - Define required directories for Rust projects (src, tests, benches, docs)
    - Define required directories for TypeScript projects (src, tests, docs)
    - Define required directories for Python projects (src, tests, docs)
    - Support custom directory patterns via configuration
    - _Requirements: F24-1_

  - [ ] 2.4 Implement error handling for workspace validator
    - Handle missing project root
    - Handle permission denied errors
    - Handle symbolic link issues
    - Return appropriate error messages with suggestions
    - _Requirements: F24-1_

  - [ ] 2.5 Write property test for workspace structure validation
    - **Feature: f24-structure-validation, Property 1: Structure Validation Completeness**
    - Generate random project structures with various directory configurations
    - Verify validator checks all required directories
    - Verify validator reports all missing directories
    - Run 100+ iterations
    - **Validates: Requirements F24-1.1, F24-1.3**

  - [ ] 2.6 Write unit tests for workspace validator
    - Test with all required directories present
    - Test with missing directories
    - Test with extra directories (should pass)
    - Test error conditions (missing project root, permission denied)
    - _Requirements: F24-1_

- [ ] 3. Implement test file location validator

  - [x] 3.1 Create test file location validator module

    - Create `src/structure_validation/validators/test_files.rs`
    - Implement `TestFileLocationValidator` struct
    - Implement `Validator` trait for test file validator
    - _Requirements: F24-2_

  - [ ] 3.2 Implement test file discovery
    - Implement glob pattern matching for test files
    - Implement recursive file discovery
    - Implement language detection from file extensions
    - _Requirements: F24-2_

  - [ ] 3.3 Add language-specific test file patterns
    - TypeScript/JavaScript: `*.test.ts`, `*.spec.ts`, `*.test.js`, `*.spec.js`
    - Python: `test_*.py`, `*_test.py`
    - Rust: `*_test.rs` (in same file or `tests/` directory)
    - Go: `*_test.go`
    - Kotlin/Java: `*Test.kt`, `*Test.java`
    - _Requirements: F24-2_

  - [ ] 3.4 Implement test file location verification
    - Verify test files are in expected test directories
    - Verify test file naming conventions are correct
    - Report violations with file paths and expected locations
    - _Requirements: F24-2_

  - [ ] 3.5 Implement error handling for test file validator
    - Handle missing project root
    - Handle permission denied errors
    - Handle invalid glob patterns
    - Return appropriate error messages
    - _Requirements: F24-2_

  - [ ] 3.6 Write property test for test file discovery accuracy
    - **Feature: f24-structure-validation, Property 2: Test File Discovery Accuracy**
    - Generate random project structures with test files in various locations
    - Verify validator discovers all test files matching language patterns
    - Verify validator reports correct file locations
    - Run 100+ iterations
    - **Validates: Requirements F24-2.1, F24-2.3**

  - [ ] 3.7 Write unit tests for test file validator
    - Test with all test files in correct locations
    - Test with test files in incorrect locations
    - Test with missing test files (should pass if none expected)
    - Test with different languages
    - Test error conditions
    - _Requirements: F24-2_

- [-] 4. Implement documentation verification

  - [x] 4.1 Create documentation verification module

    - Create `src/structure_validation/validators/documentation.rs`
    - Implement `DocumentationValidator` struct
    - Implement `Validator` trait for documentation validator

    - _Requirements: F24-3_

  - [ ] 4.2 Implement documentation file checking
    - Implement file existence checking
    - Implement file content verification (not empty)
    - Implement file path resolution
    - _Requirements: F24-3_

  - [x] 4.3 Add default documentation requirements

    - Define required files: README.md, CONTRIBUTING.md, CHANGELOG.md
    - Support optional files: API.md, docs/api/
    - Support custom documentation requirements via configuration
    - _Requirements: F24-3_

  - [ ] 4.4 Implement error handling for documentation validator
    - Handle missing project root
    - Handle permission denied errors
    - Handle empty documentation files
    - Return appropriate error messages with suggestions
    - _Requirements: F24-3_

  - [x] 4.5 Write property test for documentation completeness verification

    - **Feature: f24-structure-validation, Property 5: Documentation Completeness Verification**
    - Generate random project structures with various documentation configurations
    - Verify validator reports all missing required files
    - Verify validator doesn't report optional files as missing
    - Run 100+ iterations
    - **Validates: Requirements F24-3.1, F24-3.2**

  - [x] 4.6 Write unit tests for documentation validator

    - Test with all required documentation present
    - Test with missing documentation files
    - Test with empty documentation files
    - Test with partial documentation
    - Test error conditions (missing project root, permission denied)
    - _Requirements: F24-3_
-

- [x] 5. Implement import validation

  - [x] 5.1 Create import validator module

    - Create `src/structure_validation/validators/imports.rs`
    - Implement `ImportValidator` struct
    - Implement `Validator` trait for import validator
    - _Requirements: F24-4_

  - [x] 5.2 Implement import discovery and parsing
    - Implement language-specific import statement parsing
    - Implement import extraction from source files
    - Implement module reference extraction
    - Support TypeScript/JavaScript, Python, Rust, Go, Kotlin/Java
    - _Requirements: F24-4_

  - [x] 5.3 Implement import graph construction
    - Build directed graph of module dependencies
    - Implement graph node and edge structures
    - Implement graph traversal algorithms

    - _Requirements: F24-4_

  - [x] 5.4 Implement circular import detection
    - Implement depth-first search (DFS) for cycle detection
    - Extract complete cycle paths (e.g., "A → B → C → A")

    - Report all circular dependencies found
    - _Requirements: F24-4_

  - [x] 5.5 Implement invalid import detection
    - Verify all imports reference existing modules
    - Check for typos in import paths

    - Verify relative paths resolve correctly
    - Report invalid imports with file locations
    - _Requirements: F24-4_

  - [x] 5.6 Implement error handling for import validator
    - Handle missing project root
    - Handle permission denied errors
    - Handle parse errors in source files
    - Continue processing other files on parse errors
    - Return appropriate error messages
    - _Requirements: F24-4_

  - [x] 5.7 Write property test for circular import detection

    - **Feature: f24-structure-validation, Property 3: Circular Import Detection**
    - Generate random import graphs with and without cycles
    - Verify validator detects all circular dependencies
    - Verify validator reports complete cycle paths
    - Run 100+ iterations
    - **Validates: Requirements F24-4.2**

  - [x] 5.8 Write property test for invalid import detection
    - **Feature: f24-structure-validation, Property 4: Invalid Import Detection**
    - Generate random import statements with valid and invalid references
    - Verify validator detects all invalid imports
    - Verify validator reports file locations and module names
    - Run 100+ iterations
    - **Validates: Requirements F24-4.3**

  - [x] 5.9 Write unit tests for import validator

    - Test with valid imports
    - Test with circular imports (direct and indirect)
    - Test with invalid imports
    - Test with different languages
    - Test error conditions (missing project root, parse errors)
    - _Requirements: F24-4_
-

- [x] 6. Integrate validators into orchestrator

  - [x] 6.1 Implement validation orchestrator

    - Create `src/structure_validation/orchestrator/mod.rs`
    - Implement `DefaultStructureValidationOrchestrator` struct
    - Implement `StructureValidationOrchestrator` trait
    - Implement validator instantiation and execution
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 6.2 Implement report generation with multiple formats

    - Create `src/structure_validation/report/mod.rs`
    - Implement console report formatting (human-readable)
    - Implement JSON report formatting (machine-readable)
    - Implement GitHub Actions report formatting (annotations)
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 6.3 Implement exit code logic

    - Exit code 0: All validations passed
    - Exit code 1: Validation failed (violations found)
    - Exit code 2: Configuration error
    - Exit code 3: File system error
    - Exit code 4: Parse error
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 6.4 Write integration tests for orchestrator

    - Test running all validators together
    - Test running individual validators
    - Test report generation in different formats
    - Test exit codes for various scenarios (all pass, some fail, errors)
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

- [-] 7. Create CLI command for structure validation

  - [x] 7.1 Add structure-validate command to CLI

    - Create command handler in CLI router
    - Implement command-line argument parsing
    - Support `--validator` flag to run specific validator
    - Support `--format` flag for output format (console, json, github)
    - Support `--config` flag for configuration file
    - Support `--project-root` flag to specify project root
    - Implement `--help` flag with usage examples
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [ ] 7.2 Integrate CLI command with orchestrator
    - Wire CLI arguments to orchestrator configuration
    - Handle configuration loading from file or defaults
    - Format and output validation results
    - Exit with appropriate exit codes
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [ ] 7.3 Write CLI integration tests
    - Test command with various argument combinations
    - Test output formatting for different formats
    - Test exit codes
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

- [-] 8. Final testing and validation

  - [x] 8.1 Run comprehensive test suite

    - Run all unit tests with `cargo test`
    - Run all integration tests
    - Run all property-based tests (minimum 100 iterations each)
    - Verify code coverage (target: 80%+)
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [ ] 8.2 Validate exit criteria
    - Verify all four validators implemented and functional
    - Verify orchestrator coordinates validators correctly
    - Verify report generation works in all formats
    - Verify exit codes are correct for all scenarios
    - Verify property tests pass with 100+ iterations
    - Verify CLI command works end-to-end
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [x] 8.3 Create feature documentation

    - Create user guide for structure validation in docs/
    - Document configuration options and examples
    - Create troubleshooting guide for common issues
    - Provide example configurations for different languages
    - _Requirements: F24-1, F24-2, F24-3, F24-4_

  - [ ] 8.4 Final checkpoint - Ensure all tests pass
    - Ensure all tests pass, ask the user if questions arise.
