# Code Completion - Implementation Tasks

**Status**: Phase 3 - MVP Features

**Date**: December 4, 2025

**Architecture**: Language-Agnostic, Configuration-Driven

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

This document provides the implementation plan for Code Completion. Tasks are organized hierarchically and build incrementally on previous work. The implementation follows a bottom-up approach: core data structures and traits first, then context analysis, then completion generation, then ranking, and finally integration.

**IMPORTANT**: All implementation MUST be language-agnostic by default with configuration-driven language support. Language-specific behavior is provided through pluggable providers and configuration files, not hardcoded in code. See requirements LSP-4.1 through LSP-6.2 for details.

---

## Implementation Tasks

- [x] 1. Completion Engine Foundation (Language-Agnostic)



  - [x] 1.1 Create ricecoder-completion crate with language-agnostic architecture


    - Create new crate: `crates/ricecoder-completion/`
    - Add dependencies: tree-sitter, async-trait, thiserror, serde (for config)
    - Create module structure: `src/lib.rs`, `src/types.rs`, `src/engine.rs`, `src/config.rs`, `src/providers.rs`
    - Implement core data structures: `CompletionItem`, `CompletionItemKind`, `CompletionContext`, `Position`, `Range`
    - Implement `CompletionEngine` trait with generic language support (language: &str parameter)
    - Implement `CompletionProvider` trait for language-specific providers
    - Implement configuration loader for language definitions
    - _Requirements: Completion-1.1, Completion-1.2, Completion-4.1, Completion-6.1_


  - [x] 1.2 Implement completion request handling in LSP

    - Add `textDocument/completion` request handler to ricecoder-lsp
    - Parse completion parameters (position, context, partial text)
    - Call completion engine with parsed parameters
    - Return completion items in LSP format
    - _Requirements: Completion-1.1, Completion-1.2_


  - [x] 1.3 Implement completion item resolution in LSP

    - Add `completionItem/resolve` request handler to ricecoder-lsp
    - Resolve completion item details (documentation, additional edits)
    - Apply completion item to code at cursor position
    - Maintain code validity after insertion
    - _Requirements: Completion-1.1, Completion-1.2_


  - [x] 1.4 Write unit tests for completion engine core

    - Test CompletionItem creation and serialization
    - Test CompletionContext creation
    - Test error handling for invalid inputs
    - _Requirements: Completion-1.1, Completion-1.2_


- [ ] 2. Context Analysis
  - [ ] 2.1 Implement ContextAnalyzer trait and basic scope detection
    - Create `ContextAnalyzer` trait with methods for scope detection and symbol resolution
    - Implement basic scope detection using tree-sitter
    - Detect function, class/struct, module, and block scopes
    - Return scope information in `CompletionContext`
    - _Requirements: Completion-3.1, Completion-3.2_

  - [ ] 2.2 Implement symbol resolution for available symbols
    - Implement symbol collection from current scope
    - Implement symbol collection from imported modules
    - Implement built-in symbol collection per language
    - Track symbol types (variable, function, type, constant)
    - _Requirements: Completion-3.1, Completion-3.2_

  - [ ] 2.3 Implement type inference for expected types
    - Infer expected type at cursor position from context
    - Infer variable types from assignments and declarations
    - Infer function return types from signatures
    - Handle generic type parameters
    - _Requirements: Completion-3.1, Completion-3.2_

  - [ ] 2.4 Write unit tests for context analysis
    - Test scope detection for each language (Rust, TypeScript, Python)
    - Test symbol resolution accuracy
    - Test type inference correctness
    - Test error handling for invalid code
    - _Requirements: Completion-3.1, Completion-3.2_

  - [ ] 2.5 Write property test for context-aware filtering
    - **Feature: ricecoder-completion, Property 3: Context-aware filtering**
    - **Validates: Requirements Completion-3.1, Completion-3.2**
    - Property: For any code context, only available symbols are suggested
    - Generate random code with various scopes and verify symbol availability
    - Run 100+ iterations with different code patterns
    - _Requirements: Completion-3.1, Completion-3.2_

- [ ] 3. Completion Generation

  - [ ] 3.1 Implement symbol completion suggestions
    - Generate completions for available symbols from context
    - Include variable completions with types
    - Include function completions with signatures
    - Include type completions with documentation
    - _Requirements: Completion-1.1, Completion-1.2_

  - [ ] 3.2 Implement keyword completion suggestions
    - Generate completions for language keywords
    - Include control flow keywords (if, while, for, match, etc.)
    - Include declaration keywords (fn, struct, impl, etc.)
    - Include type keywords (i32, String, bool, etc.)
    - _Requirements: Completion-1.1, Completion-1.2_

  - [ ] 3.3 Implement snippet completion suggestions
    - Generate completions for common code patterns
    - Include function templates with parameter placeholders
    - Include loop templates (for, while, iterator patterns)
    - Include conditional templates (if/else, match patterns)
    - _Requirements: Completion-1.1, Completion-1.2_

  - [ ] 3.4 Implement language-specific completions
    - Implement Rust-specific completions (traits, macros, derive attributes)
    - Implement TypeScript-specific completions (interfaces, generics, decorators)
    - Implement Python-specific completions (decorators, type hints, context managers)
    - Apply language-specific naming conventions to suggestions
    - _Requirements: Completion-4.1, Completion-4.2_

  - [ ] 3.5 Write unit tests for completion generation
    - Test symbol completion generation
    - Test keyword completion generation
    - Test snippet completion generation
    - Test language-specific completions for each language
    - _Requirements: Completion-1.1, Completion-1.2, Completion-4.1_

  - [ ] 3.6 Write property test for language-specific completions
    - **Feature: ricecoder-completion, Property 4: Language-specific completions**
    - **Validates: Requirements Completion-4.1, Completion-4.2**
    - Property: For any supported language, completions follow language conventions
    - Generate random code in each language and verify convention compliance
    - Run 100+ iterations with different language patterns
    - _Requirements: Completion-4.1, Completion-4.2_

- [ ] 4. Completion Ranking

  - [ ] 4.1 Implement CompletionRanker trait and prefix matching
    - Create `CompletionRanker` trait with ranking methods
    - Implement prefix matching filter
    - Implement fuzzy matching algorithm
    - Implement case-insensitive matching
    - Sort completions by match quality
    - _Requirements: Completion-5.1, Completion-5.2_

  - [ ] 4.2 Implement relevance scoring
    - Score completions by context relevance
    - Score by type compatibility with expected type
    - Score by scope proximity (closer scopes rank higher)
    - Combine scores into final ranking
    - _Requirements: Completion-5.1, Completion-5.2_

  - [ ] 4.3 Implement frequency and recency tracking
    - Track completion usage frequency in storage
    - Track completion usage recency (last used timestamp)
    - Update scores based on usage history
    - Persist history to ricecoder-storage
    - _Requirements: Completion-5.1, Completion-5.2_

  - [ ] 4.4 Write unit tests for completion ranking
    - Test prefix matching and filtering
    - Test fuzzy matching accuracy
    - Test relevance scoring
    - Test frequency and recency scoring
    - _Requirements: Completion-5.1, Completion-5.2_

  - [ ] 4.5 Write property test for prefix matching
    - **Feature: ricecoder-completion, Property 5: Prefix matching**
    - **Validates: Requirements Completion-5.1, Completion-5.2**
    - Property: For any typed prefix, only matching completions are returned
    - Generate random completions and prefixes, verify all results match prefix
    - Run 100+ iterations with various prefix patterns
    - _Requirements: Completion-5.1, Completion-5.2_


- [ ] 5. Ghost Text Display
  - [ ] 5.1 Implement ghost text data model and generation
    - Create `GhostText` data structure with text and range
    - Implement ghost text generation from top completion
    - Implement ghost text styling (lighter color, different formatting)
    - Handle multi-line ghost text
    - _Requirements: Completion-2.1, Completion-2.2_

  - [ ] 5.2 Implement ghost text acceptance and dismissal
    - Implement Tab key handler to accept ghost text
    - Implement Escape key handler to dismiss ghost text
    - Implement partial acceptance (accept word, line, etc.)
    - Update ghost text on context change (new typing)
    - _Requirements: Completion-2.1, Completion-2.2_

  - [ ] 5.3 Write unit tests for ghost text
    - Test ghost text generation from completions
    - Test ghost text acceptance
    - Test ghost text dismissal
    - Test ghost text updates on context change
    - _Requirements: Completion-2.1, Completion-2.2_

  - [ ] 5.4 Write property test for ghost text accuracy
    - **Feature: ricecoder-completion, Property 2: Ghost text accuracy**
    - **Validates: Requirements Completion-2.1, Completion-2.2**
    - Property: For any completion, ghost text accurately represents what will be inserted
    - Generate random completions and verify ghost text matches insertion
    - Run 100+ iterations with various completion types
    - _Requirements: Completion-2.1, Completion-2.2_


- [ ] 6. Completion Relevance Validation
  - [ ] 6.1 Write property test for completion relevance
    - **Feature: ricecoder-completion, Property 1: Completion relevance**
    - **Validates: Requirements Completion-1.1, Completion-3.1**
    - Property: For any code context, top-ranked completion is relevant and applicable
    - Generate random code contexts and verify top completion relevance
    - Run 100+ iterations with various code patterns
    - _Requirements: Completion-1.1, Completion-3.1_

- [ ] 7. Integration and Performance

  - [ ] 7.1 Integrate completion engine with ricecoder
    - Register completion engine with ricecoder-lsp
    - Add completion configuration options to ricecoder config
    - Add completion enable/disable toggle
    - Integrate with ricecoder-storage for history persistence
    - _Requirements: Completion-1.1, Completion-1.2_

  - [ ] 7.2 Write integration tests
    - Test completion workflow end-to-end
    - Test multi-language support (Rust, TypeScript, Python)
    - Test rapid typing handling (queue and process requests)
    - Test memory usage under load
    - _Requirements: All Completion requirements_

  - [ ] 7.3 Performance testing and optimization
    - Profile completion generation time (target: < 100ms)
    - Profile ghost text update time (target: < 50ms)
    - Profile prefix filtering time (target: < 50ms)
    - Optimize hot paths identified by profiling
    - Validate all performance targets are met
    - _Requirements: NFR-1 (Performance)_

- [ ] 8. Documentation and Final Checkpoint

  - [ ] 8.1 Write API documentation
    - Document CompletionEngine trait and implementations
    - Document ContextAnalyzer trait and implementations
    - Document CompletionRanker trait and implementations
    - Add usage examples for each component
    - _Requirements: All Completion requirements_

  - [ ] 8.2 Create user documentation
    - Create Code Completion guide in wiki
    - Document configuration options
    - Document keyboard shortcuts (Tab, Escape, etc.)
    - Add troubleshooting guide
    - _Requirements: All Completion requirements_

  - [ ] 8.3 Final checkpoint - Ensure all tests pass
    - Run full test suite: `cargo test --all`
    - Verify all property tests pass (100+ iterations each)
    - Check code coverage for completion crate
    - Verify no clippy warnings: `cargo clippy --all -- -D warnings`
    - Verify all requirements are satisfied
    - _Requirements: All Completion requirements_

- [ ] 9. Refactor for Storage Integration and Architecture Alignment


  **Status**: 📋 Planned - Architectural alignment with workspace standards

  **Purpose**: Integrate completion configuration with ricecoder-storage crate and move documentation to wiki. Ensures consistency with workspace architecture and improves maintainability.

  **Related Steering**: [Architecture Standards](../../.kiro/steering/architecture-standards.md), [Module Organization](../../.kiro/steering/rust-module-organization.md)

  - [ ] 9.1 Integrate completion configuration with ricecoder-storage

    - Add `ricecoder-storage` dependency to `ricecoder-completion/Cargo.toml`
    - Refactor configuration loading to use `StorageManager` trait
    - Use `PathResolver` for cross-platform path resolution
    - Implement configuration hierarchy: Runtime → Project → User → Built-in → Fallback
    - _Requirements: Completion-4.1, Completion-6.1_

  - [ ] 9.2 Move configuration files to ricecoder-storage

    - Create `ricecoder-storage/src/completion/` module
    - Create `ricecoder-storage/src/completion/languages/` directory
    - Move built-in language configurations
    - Add `ResourceType::CompletionLanguageConfig` to storage types
    - _Requirements: Completion-6.1, Completion-6.2_

  - [ ] 9.3 Update module organization for Rust standards

    - Reorganize configuration module with proper re-exports
    - Add re-exports in `src/lib.rs`
    - Update all imports to use re-exported types
    - _Requirements: Architecture standards_

  - [ ] 9.4 Move documentation to ricecoder.wiki

    - Create `projects/ricecoder.wiki/Code-Completion.md` - Main guide
    - Create `projects/ricecoder.wiki/Completion-Configuration.md` - Configuration guide
    - Create `projects/ricecoder.wiki/Completion-Architecture.md` - Architecture documentation
    - Update `projects/ricecoder.wiki/Home.md` with completion links
    - _Requirements: Documentation standards_

  - [ ] 9.5 Update tests for storage integration

    - Update configuration tests to use storage paths
    - Update integration tests to use storage manager
    - Verify all tests pass with new system
    - _Requirements: All Completion requirements_

  - [ ] 9.6 Checkpoint - Verify architecture alignment

    - Run full test suite: `cargo test --all`
    - Verify no clippy warnings: `cargo clippy --all -- -D warnings`
    - Verify storage integration works correctly
    - Verify backward compatibility maintained
    - _Requirements: All Completion requirements_

---

## Task Marking Convention

- **No asterisk** (`- [ ] 1.1`): Required task for core functionality
- **Asterisk** (`- [ ]* 1.1`): Optional task (testing, documentation) that can be deferred
- **Checked** (`- [x] 1.1`): Completed task

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-completion/requirements.md`
- **Design**: `.kiro/specs/ricecoder-completion/design.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
