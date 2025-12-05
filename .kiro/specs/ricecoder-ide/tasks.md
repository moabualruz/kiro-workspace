# Ricecoder IDE Integration - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Last Updated**: December 4, 2025

**Phase**: Post-MVP (Phase 4)

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

**Dependencies**: 
- ✅ `ricecoder-lsp` (COMPLETE - see `.kiro/specs/ricecoder-lsp/`)
- ✅ `ricecoder-completion` (COMPLETE - see `.kiro/specs/ricecoder-completion/`)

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

## Implementation Plan

- [ ] 1. Core IDE Infrastructure
  - Set up crate structure
  - Define IDE data models
  - _Requirements: 1.1, 1.2_

  - [ ] 1.1 Create IDE data models
  - [ ] 1.2 Create IdeManager

- [x] 2. LSP Server ✅ COMPLETE (See ricecoder-lsp spec)
  - **Note**: LSP functionality is fully implemented in `ricecoder-lsp` crate
  - **Spec**: `.kiro/specs/ricecoder-lsp/`
  - **Crate**: `projects/ricecoder/crates/ricecoder-lsp/`
  - All 10 phases complete with 214 tests passing
  - Supports: Rust, TypeScript, Python, Go, Java, Kotlin, Dart
  - _Requirements: 2.1-2.4 satisfied by ricecoder-lsp_

- [ ] 2.5. LSP-First Architecture for IDE Integration
  - Implement provider priority chain for IDE features
  - _Requirements: IDE-LSP-FIRST (Requirement 2)_

  - [ ] 2.5.1 Create LSP provider trait and registry
    - Define `LspProvider` trait for IDE features (completion, diagnostics, hover)
    - Create `ProviderRegistry` for managing LSP and fallback providers
    - Support hot-reload of provider availability
    - **Exit Criteria**: Trait compiles, registry supports provider queries by language

  - [ ] 2.5.2 Integrate with ricecoder-lsp for IDE features
    - Query ricecoder-lsp for available LSP servers
    - Delegate IDE operations (completion, diagnostics, hover) to LSP
    - Handle LSP failures gracefully
    - **Exit Criteria**: IDE features use LSP when available, tests pass

  - [ ] 2.5.3 Implement provider priority chain
    - Priority 1: External LSP servers (language-specific)
    - Priority 2: Configured IDE rules (YAML/JSON)
    - Priority 3: Built-in language-specific providers
    - Priority 4: Generic text-based IDE features
    - **Exit Criteria**: All 4 provider levels implemented, tests verify chain order

  - [ ] 2.5.4 Add hot-reload monitoring for LSP availability
    - Detect LSP server availability changes
    - Automatically switch providers without restart
    - Monitor configuration changes
    - **Exit Criteria**: Hot-reload works, tests verify provider switching

  - [ ] 2.5.5 Write integration tests for LSP-first provider chain
    - Test all provider chain scenarios
    - Test LSP availability detection
    - Test graceful fallback on LSP failure
    - Test configuration reload
    - **Exit Criteria**: All integration tests pass, coverage > 80%

  - [ ] 2.5.6 Update IDE documentation with LSP-first architecture
    - Create wiki page: `projects/ricecoder.wiki/IDE-LSP-First-Architecture.md`
    - Document provider priority chain
    - Document configuration options
    - Add examples for each provider level
    - **Exit Criteria**: Documentation complete, links updated in wiki home

- [ ] 3. VS Code Extension
  - Create VS Code extension
  - _Requirements: 3.1-3.3_

  - [ ] 3.1 Create extension scaffold
  - [ ] 3.2 Implement commands
  - [ ] 3.3 Implement UI components

- [ ] 4. Terminal Integration
  - Integrate with terminal editors
  - _Requirements: 4.1-4.2_

  - [ ] 4.1 Implement TerminalIntegration
  - [ ] 4.2 Support vim/neovim

- [ ] 5. Command Handling
  - Handle IDE commands
  - _Requirements: 5.1-5.2_

  - [ ] 5.1 Implement CommandHandler
  - [ ]* 5.2 Write property test for command execution
    - **Property 2: Command Execution Consistency**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 6. Status and Notifications
  - Provide status and notifications
  - _Requirements: 6.1-6.2_

  - [ ] 6.1 Implement StatusProvider
  - [ ] 6.2 Implement NotificationService

- [ ] 7. Checkpoint - Ensure all tests pass

- [ ]* 8. Testing
  - [ ]* 8.1 Unit tests for LSP server
  - [ ]* 8.2 Unit tests for command handling
  - [ ]* 8.3 Integration tests for VS Code extension
