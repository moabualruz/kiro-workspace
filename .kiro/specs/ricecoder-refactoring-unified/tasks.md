# Ricecoder Refactoring Engine - Unified Tasks

**Status**: TASKS PHASE

**Date**: December 4, 2025

**Phase**: Post-MVP (Phase 2)

**Architecture**: Language-Agnostic, Configuration-Driven, Storage-Integrated

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

This document provides the implementation plan for the Refactoring Engine. Tasks are organized hierarchically and build incrementally on previous work. The implementation follows a bottom-up approach: core data structures and traits first, then configuration loading, then impact analysis, then refactoring execution, then safety and rollback, and finally integration.

**IMPORTANT**: All implementation MUST be language-agnostic by default with configuration-driven language support. Language-specific behavior is provided through pluggable providers and configuration files, not hardcoded in code. See requirements REF-4.1 through REF-4.5 for details.

---

## Implementation Tasks

- [ ] 1. Core Refactoring Infrastructure (Language-Agnostic)

  **Purpose**: Establish foundation for language-agnostic refactoring with configuration support

  - [ ] 1.1 Create ricecoder-refactoring crate with language-agnostic architecture

    - Create new crate: `projects/ricecoder/crates/ricecoder-refactoring/`
    - Add dependencies: tree-sitter, async-trait, thiserror, serde, tokio
    - Create module structure: `src/lib.rs`, `src/types.rs`, `src/engine.rs`, `src/providers.rs`, `src/config.rs`
    - Implement core data structures: `Refactoring`, `RefactoringType`, `RefactoringTarget`, `RefactoringResult`
    - Implement `RefactoringProvider` trait for language-specific providers
    - Implement configuration loader for language definitions
    - Add ricecoder-refactoring to workspace members in `projects/ricecoder/Cargo.toml`
    - _Requirements: REF-0.1, REF-4.1, REF-4.2, REF-5.1_

  - [ ] 1.2 Implement refactoring data models with configuration support

    - Define `RefactoringConfig` struct for language-specific rules
    - Define `RefactoringRule` struct for pattern-based rules
    - Define `RefactoringTransformation` struct for transformations
    - Support loading configurations from YAML/JSON files
    - Implement configuration validation
    - _Requirements: REF-4.1, REF-4.2_

  - [ ] 1.3 Create RefactoringManager with pluggable providers

    - Implement `RefactoringProvider` trait for language-specific behavior
    - Create configuration loader for language definitions
    - Implement provider registry for managing multiple languages
    - Support fallback to generic refactoring for unconfigured languages
    - Implement provider hot-reload without restart
    - _Requirements: REF-4.1, REF-4.2, REF-4.3, REF-4.5_

  - [ ] 1.4 Write unit tests for core infrastructure

    - Test data model creation and serialization
    - Test configuration loading and validation
    - Test provider registry
    - Test error handling for invalid inputs
    - _Requirements: REF-0.1, REF-4.1, REF-4.2_

---

- [ ] 2. Storage Integration

  **Purpose**: Integrate refactoring configuration with centralized storage system

  - [ ] 2.1 Integrate with ricecoder-storage

    - Add `ricecoder-storage` dependency to `ricecoder-refactoring/Cargo.toml`
    - Refactor configuration loading to use `StorageManager` trait
    - Use `PathResolver` for cross-platform path resolution
    - Implement configuration hierarchy: Runtime → Project → User → Built-in → Fallback
    - _Requirements: REF-5.1, REF-5.2, REF-5.3, REF-5.4_

  - [ ] 2.2 Move configuration files to ricecoder-storage

    - Create `ricecoder-storage/src/refactoring/` module
    - Create `ricecoder-storage/src/refactoring/languages/` directory
    - Move built-in language configurations (rust.yaml, typescript.yaml, python.yaml)
    - Add `ResourceType::RefactoringLanguageConfig` to storage types
    - Implement configuration discovery in storage manager
    - _Requirements: REF-5.1, REF-5.2, REF-5.3_

  - [ ] 2.3 Update configuration manager for storage integration

    - Refactor `config_manager.rs` to use `StorageManager`
    - Implement configuration hierarchy with proper fallback
    - Support configuration hot-reload
    - Add configuration validation with clear error messages
    - _Requirements: REF-5.1, REF-5.2, REF-5.3, REF-5.4_

  - [ ] 2.4 Write unit tests for storage integration

    - Test configuration loading from storage
    - Test configuration hierarchy
    - Test path resolution
    - Test configuration hot-reload
    - _Requirements: REF-5.1, REF-5.2, REF-5.3_

---

- [ ] 3. Impact Analysis Engine

  **Purpose**: Analyze impact of refactoring changes across codebase

  - [ ] 3.1 Implement ImpactAnalyzer trait and basic dependency detection

    - Create `ImpactAnalyzer` trait with methods for impact analysis
    - Implement basic dependency detection using tree-sitter
    - Build dependency graph from code analysis
    - Detect affected files and symbols
    - Calculate risk levels (low/medium/high)
    - _Requirements: REF-1.1, REF-1.2, REF-1.3_

  - [ ] 3.2 Implement dependency graph construction

    - Build complete dependency graph from codebase
    - Track symbol references and imports
    - Detect circular dependencies
    - Calculate transitive dependencies
    - _Requirements: REF-1.1, REF-1.2_

  - [ ] 3.3 Implement impact reporting

    - Generate detailed impact reports
    - Show affected files and symbols
    - Show risk levels and complexity estimates
    - Provide actionable recommendations
    - _Requirements: REF-1.4, REF-1.5, REF-1.6_

  - [ ] 3.4 Write unit tests for impact analysis

    - Test dependency detection
    - Test dependency graph construction
    - Test risk level calculation
    - Test impact reporting
    - _Requirements: REF-1.1, REF-1.2, REF-1.3_

  - [ ] 3.5 Write property test for impact analysis consistency

    - **Feature: ricecoder-refactoring, Property 2: Semantic Preservation**
    - **Validates: Requirements REF-1.1, REF-1.2**
    - Property: For any code change, impact analysis correctly identifies all affected symbols
    - Generate random code changes and verify impact analysis completeness
    - Run 100+ iterations with different code patterns
    - _Requirements: REF-1.1, REF-1.2_

---

- [ ] 4. Refactoring Engine

  **Purpose**: Execute refactoring operations safely

  - [ ] 4.1 Implement RefactoringEngine with generic refactoring support

    - Create `RefactoringEngine` struct with language-agnostic architecture
    - Implement generic refactoring for text-based transformations
    - Support multiple refactoring types (rename, extract, inline, move, change signature)
    - Implement refactoring execution with error handling
    - _Requirements: REF-2.1, REF-2.2, REF-4.1, REF-4.3_

  - [ ] 4.2 Implement language-specific refactoring adapters

    - Implement Rust-specific refactoring adapter
    - Implement TypeScript-specific refactoring adapter
    - Implement Python-specific refactoring adapter
    - Apply language-specific transformations from configuration
    - _Requirements: REF-4.1, REF-4.2, REF-4.3_

  - [ ] 4.3 Implement refactoring pattern matching

    - Implement pattern matching for refactoring rules
    - Support regex-based pattern matching
    - Support AST-based pattern matching
    - Apply transformations based on matched patterns
    - _Requirements: REF-3.1, REF-3.2, REF-4.1_

  - [ ] 4.4 Write unit tests for refactoring engine

    - Test generic refactoring operations
    - Test language-specific refactoring
    - Test pattern matching
    - Test error handling
    - _Requirements: REF-2.1, REF-2.2, REF-4.1_

---

- [ ] 5. Preview Generation

  **Purpose**: Generate previews of refactoring changes

  - [ ] 5.1 Implement PreviewGenerator

    - Create `PreviewGenerator` struct
    - Generate diff of refactoring changes
    - Support multiple diff formats (unified, side-by-side)
    - Preserve line numbers and positions
    - _Requirements: REF-2.1, REF-2.3_

  - [ ] 5.2 Implement diff generation

    - Generate unified diff format
    - Generate side-by-side diff format
    - Highlight syntax in diffs
    - Support hunk-level preview
    - _Requirements: REF-2.1, REF-2.3_

  - [ ] 5.3 Write unit tests for preview generation

    - Test diff generation
    - Test diff formatting
    - Test syntax highlighting
    - _Requirements: REF-2.1, REF-2.3_

---

- [ ] 6. Safety and Rollback

  **Purpose**: Ensure safe refactoring with automatic rollback

  - [ ] 6.1 Implement SafetyChecker

    - Create `SafetyChecker` struct
    - Validate refactoring before execution
    - Check for breaking changes
    - Verify code validity after refactoring
    - _Requirements: REF-2.1, REF-2.5_

  - [ ] 6.2 Implement backup and restore

    - Create automatic backups before refactoring
    - Implement atomic operations for refactoring
    - Implement restore from backup
    - Track backup metadata
    - _Requirements: REF-2.1, REF-2.4_

  - [ ] 6.3 Implement RollbackHandler

    - Create `RollbackHandler` struct
    - Implement rollback on failure
    - Implement rollback on test failure
    - Verify rollback restores original state
    - _Requirements: REF-2.1, REF-2.4_

  - [ ] 6.4 Write unit tests for safety and rollback

    - Test safety checking
    - Test backup creation
    - Test rollback functionality
    - Test atomic operations
    - _Requirements: REF-2.1, REF-2.4, REF-2.5_

  - [ ] 6.5 Write property test for refactoring reversibility

    - **Feature: ricecoder-refactoring, Property 1: Refactoring Reversibility**
    - **Validates: Requirements REF-2.1, REF-2.4**
    - Property: For any refactoring, rollback SHALL restore the original state
    - Generate random refactorings and verify rollback restores original
    - Run 100+ iterations with different refactoring types
    - _Requirements: REF-2.1, REF-2.4_

---

- [ ] 7. Validation Engine

  **Purpose**: Validate refactoring results

  - [ ] 7.1 Implement ValidationEngine

    - Create `ValidationEngine` struct
    - Validate code syntax after refactoring
    - Validate semantic correctness
    - Run automated tests after refactoring
    - _Requirements: REF-2.3, REF-2.6_

  - [ ] 7.2 Implement test execution

    - Run automated tests after refactoring
    - Track test results
    - Provide test failure diagnostics
    - Support test filtering
    - _Requirements: REF-2.3, REF-2.6_

  - [ ] 7.3 Write unit tests for validation

    - Test syntax validation
    - Test semantic validation
    - Test test execution
    - _Requirements: REF-2.3, REF-2.6_

---

- [ ] 8. Refactoring Patterns

  **Purpose**: Support reusable refactoring patterns

  - [ ] 8.1 Implement pattern storage and retrieval

    - Create pattern storage system
    - Support global and project patterns
    - Implement pattern discovery
    - _Requirements: REF-3.1, REF-3.3_

  - [ ] 8.2 Implement pattern customization

    - Support pattern templates with placeholders
    - Implement pattern parameter substitution
    - Support pattern composition
    - _Requirements: REF-3.1, REF-3.2_

  - [ ] 8.3 Implement pattern export/import

    - Support pattern export to files
    - Support pattern import from files
    - Implement pattern sharing
    - _Requirements: REF-3.4_

  - [ ] 8.4 Write unit tests for patterns

    - Test pattern storage and retrieval
    - Test pattern customization
    - Test pattern export/import
    - _Requirements: REF-3.1, REF-3.2, REF-3.3_

---

- [ ] 9. Module Organization and Documentation

  **Purpose**: Follow Rust standards and centralize documentation

  - [ ] 9.1 Update module organization for Rust standards

    - Reorganize configuration module: `src/config/` with `mod.rs`, `types.rs`, `loader.rs`, `manager.rs`
    - Create impact module: `src/impact/` with `mod.rs`, `analyzer.rs`, `graph.rs`
    - Create preview module: `src/preview/` with `mod.rs`, `generator.rs`
    - Create safety module: `src/safety/` with `mod.rs`, `checker.rs`, `rollback.rs`
    - Create adapters module: `src/adapters/` with `mod.rs`, `rust.rs`, `typescript.rs`, `python.rs`
    - Add proper re-exports in `src/lib.rs`
    - Update all imports to use re-exported types
    - _Requirements: REF-6.1, REF-6.2_

  - [ ] 9.2 Move documentation to ricecoder.wiki

    - Create `projects/ricecoder.wiki/Refactoring-Engine.md` - Main guide
    - Create `projects/ricecoder.wiki/Refactoring-Configuration.md` - Configuration guide
    - Create `projects/ricecoder.wiki/Refactoring-Architecture.md` - Architecture documentation
    - Create `projects/ricecoder.wiki/Refactoring-Patterns.md` - Pattern guide
    - Update `projects/ricecoder.wiki/Home.md` with refactoring links
    - Delete old documentation from feature crates
    - _Requirements: REF-6.3, REF-6.4, REF-6.5_

  - [ ] 9.3 Write API documentation

    - Document RefactoringEngine trait and implementations
    - Document ImpactAnalyzer trait and implementations
    - Document RefactoringProvider trait and implementations
    - Add usage examples for each component
    - _Requirements: REF-6.1, REF-6.2_

---

- [ ] 10. Integration and Testing

  **Purpose**: Integrate with ricecoder and verify all functionality

  - [ ] 10.1 Integrate refactoring engine with ricecoder

    - Register refactoring engine with ricecoder-lsp
    - Add refactoring configuration options to ricecoder config
    - Add refactoring enable/disable toggle
    - Integrate with ricecoder-storage for configuration management
    - _Requirements: REF-0.1, REF-5.1_

  - [ ] 10.2 Write integration tests

    - Test refactoring workflow end-to-end
    - Test multi-language support (Rust, TypeScript, Python)
    - Test impact analysis workflow
    - Test safety and rollback workflow
    - Test configuration loading and hierarchy
    - _Requirements: All REF requirements_

  - [ ] 10.3 Write property tests for configuration-driven behavior

    - **Feature: ricecoder-refactoring, Property 3: Configuration-Driven Language Support**
    - **Validates: Requirements REF-4.1, REF-4.3**
    - Property: For any language with configured refactoring provider, rules are applied correctly
    - Generate random code in each language and verify rule application
    - Run 100+ iterations with different language patterns
    - _Requirements: REF-4.1, REF-4.3_

  - [ ] 10.4 Write property test for graceful degradation

    - **Feature: ricecoder-refactoring, Property 4: Generic Fallback for Unconfigured Languages**
    - **Validates: Requirements REF-4.4, REF-4.5**
    - Property: For any language without configured provider, generic refactoring works
    - Generate random code in unknown languages and verify generic refactoring
    - Run 100+ iterations with different language patterns
    - _Requirements: REF-4.4, REF-4.5_

  - [ ] 10.5 Performance testing and optimization

    - Profile impact analysis time (target: < 2s for typical projects)
    - Profile preview generation time (target: < 1s)
    - Profile refactoring execution time
    - Optimize hot paths identified by profiling
    - Validate all performance targets are met
    - _Requirements: NFR-1 (Performance)_

---

- [ ] 11. Final Checkpoint

  **Purpose**: Verify all functionality and quality standards

  - [ ] 11.1 Ensure all tests pass

    - Run full test suite: `cargo test --all`
    - Verify all property tests pass (100+ iterations each)
    - Check code coverage for refactoring crate
    - Verify no clippy warnings: `cargo clippy --all -- -D warnings`
    - Verify all requirements are satisfied
    - _Requirements: All REF requirements_

  - [ ] 11.2 Verify backward compatibility

    - Verify all existing tests pass without modification
    - Verify no breaking changes to public APIs
    - Verify old configurations still work
    - Verify graceful degradation for missing configurations
    - _Requirements: REF-6.1, REF-6.2_

  - [ ] 11.3 Verify storage integration

    - Verify configuration loading from storage works
    - Verify configuration hierarchy works correctly
    - Verify path resolution works cross-platform
    - Verify configuration hot-reload works
    - _Requirements: REF-5.1, REF-5.2, REF-5.3, REF-5.4_

  - [ ] 11.4 Verify documentation completeness

    - Verify all documentation is in wiki
    - Verify all links are valid
    - Verify API documentation is complete
    - Verify user documentation is complete
    - _Requirements: REF-6.3, REF-6.4, REF-6.5_

---

## Task Marking Convention

- **No asterisk** (`- [ ] 1.1`): Required task for core functionality
- **Asterisk** (`- [ ]* 1.1`): Optional task (testing, documentation) that can be deferred
- **Checked** (`- [x] 1.1`): Completed task

---

## Implementation Phases Summary

| Phase | Tasks | Duration | Status |
|-------|-------|----------|--------|
| **Phase 1** | Core Infrastructure | 2-3 hours | 📋 Planned |
| **Phase 2** | Storage Integration | 2-3 hours | 📋 Planned |
| **Phase 3** | Impact Analysis | 3-4 hours | 📋 Planned |
| **Phase 4** | Refactoring Engine | 4-5 hours | 📋 Planned |
| **Phase 5** | Preview & Safety | 3-4 hours | 📋 Planned |
| **Phase 6** | Validation & Patterns | 2-3 hours | 📋 Planned |
| **Phase 7** | Module Organization | 1-2 hours | 📋 Planned |
| **Phase 8** | Documentation | 2-3 hours | 📋 Planned |
| **Phase 9** | Integration & Testing | 3-4 hours | 📋 Planned |
| **Phase 10** | Final Checkpoint | 1-2 hours | 📋 Planned |

**Total Estimated Duration**: 23-33 hours

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-refactoring-unified/requirements.md`
- **Design**: `.kiro/specs/ricecoder-refactoring-unified/design.md`
- **Architecture Standards**: `.kiro/steering/architecture-standards.md`
- **Module Organization**: `.kiro/steering/rust-module-organization.md`
- **Configuration-Driven Architecture**: `.kiro/steering/configuration-driven-architecture.md`
- **Agent Architecture**: `.kiro/steering/agent-architecture.md`
