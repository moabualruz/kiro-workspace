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
