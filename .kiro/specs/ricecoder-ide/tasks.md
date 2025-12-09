# Ricecoder IDE Integration - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Last Updated**: December 9, 2025

**Phase**: Phase 2

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

**Dependencies**:

- ✅ `ricecoder-lsp` (COMPLETE - see `.kiro/specs/ricecoder-lsp/`)
- ✅ `ricecoder-completion` (COMPLETE - see `.kiro/specs/ricecoder-completion/`)
- ✅ `ricecoder-external-lsp` (COMPLETE - Tier 1 server support)
- ✅ `ricecoder-storage` (COMPLETE - Path resolution)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-ide/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-ide/tests/`
- ✅ Configuration: `projects/ricecoder/config/ide-integration.yaml`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Implementation Plan

- [x] 1. IDE Integration Foundation and Data Models

  - Create IDE integration crate structure
  - Define core data models and configuration types
  - Set up error handling and logging
  - _Requirements: 1.1, 1.2, 1.5, 1.6_

  - [x] 1.1 Create `ricecoder-ide` crate structure

    - Create `projects/ricecoder/crates/ricecoder-ide/` directory with `Cargo.toml`
    - Add dependencies: `ricecoder-external-lsp`, `ricecoder-completion`, `ricecoder-storage`, `serde`, `tokio`, `thiserror`, `async-trait`
    - Create module structure: `lib.rs`, `config.rs`, `manager.rs`, `provider.rs`, `error.rs`
    - Add `ricecoder-ide` to workspace members in `projects/ricecoder/Cargo.toml`
    - _Requirements: 1.1_

  - [x] 1.2 Define IDE integration data models and error types

    - Create `IdeIntegrationConfig` struct for configuration
    - Create `VsCodeConfig`, `TerminalConfig` for IDE-specific settings
    - Create `ProviderChainConfig` for provider configuration
    - Create `CompletionParams`, `DiagnosticsParams`, `HoverParams` for IDE requests
    - Create `Diagnostic`, `CompletionItem`, `Hover` for IDE responses
    - Define `IdeError` enum with `thiserror` for all error cases
    - _Requirements: 1.2, 1.6_

  - [x] 1.3 Implement configuration loading and validation

    - Create `ConfigManager` to load IDE configuration from YAML/JSON files
    - Use `ricecoder_storage::PathResolver` for all path resolution (no hardcoded paths)
    - Validate configuration against schema using `jsonschema`
    - Support configuration from `projects/ricecoder/config/ide-integration.yaml`
    - Provide clear error messages with remediation steps for invalid configuration
    - _Requirements: 1.6, 2.8_

  - [x] 1.4 Write unit tests for data models and configuration

    - Test configuration loading from YAML/JSON
    - Test configuration validation with valid and invalid configs
    - Test error handling for invalid configuration with clear error messages
    - Test path resolution using `ricecoder_storage::PathResolver`
    - _Requirements: 1.2, 1.6_

- [x] 2. Provider Chain Architecture

  - Implement LSP-first provider priority chain
  - Create provider traits and registry
  - Integrate with ricecoder-external-lsp
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5, 2.6_

  - [x] 2.1 Create provider chain traits and interfaces

    - Define `IdeProvider` trait for IDE features (completion, diagnostics, hover, definition)
    - Define `ProviderChain` trait for managing provider priority
    - Create `ProviderRegistry` for registering and querying providers
    - Support provider availability queries by language
    - _Requirements: 2.1, 2.2_

  - [x] 2.2 Implement external LSP provider integration

    - Create `ExternalLspProvider` that queries `ricecoder-external-lsp`
    - Implement completion, diagnostics, hover, definition methods
    - Handle LSP server failures gracefully
    - Map LSP responses to IDE response types
    - _Requirements: 2.1, 2.2, 2.6_

  - [x] 2.3 Implement configured rules provider

    - Create `ConfiguredRulesProvider` that loads rules from YAML/JSON
    - Support custom IDE rules for each language
    - Implement completion, diagnostics, hover methods based on rules
    - Fall back to next provider if rules unavailable
    - _Requirements: 2.3_

  - [x] 2.4 Implement built-in language providers

    - Create `BuiltinProvider` for Rust, TypeScript, Python
    - Implement basic completion, diagnostics, hover for each language
    - Use language-specific pattern matching and analysis
    - Fall back to generic provider if built-in unavailable
    - _Requirements: 2.4_

  - [x] 2.5 Implement generic text-based provider

    - Create `GenericProvider` for any language
    - Implement basic text-based completion (word suggestions)
    - Implement basic diagnostics (syntax errors)
    - Implement basic hover (symbol information)
    - _Requirements: 2.5_

  - [x] 2.6 Implement provider chain orchestration

    - Create `ProviderChainManager` that implements priority chain
    - Query providers in order: LSP → Rules → Built-in → Generic
    - Handle provider failures and fall back gracefully
    - Merge results from multiple providers if applicable
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5, 2.6_

  - [x] 2.7 Write property tests for provider chain

    - **Property 1: External LSP-First Provider Chain**
    - **Validates: Requirements 2.1, 2.2, 2.3, 2.4, 2.5**
    - Test that LSP is queried first for all IDE features
    - Test that fallback chain is followed correctly
    - Test with 100+ random provider availability scenarios

  - [x] 2.8 Write property tests for graceful fallback

    - **Property 2: Graceful Fallback on LSP Failure**
    - **Validates: Requirements 2.6**
    - Test that system falls back when LSP fails
    - Test that functionality is preserved through fallback chain
    - Test with 100+ random failure scenarios

- [x] 3. Hot-Reload and Configuration Management

  - Implement hot-reload of configuration and provider availability
  - Monitor LSP server availability changes
  - Support runtime configuration updates
  - _Requirements: 2.7, 2.9, 2.10_

  - [x] 3.1 Implement configuration hot-reload
    - Watch configuration files for changes
    - Reload configuration without restarting
    - Update provider chain when configuration changes
    - Notify IDE extensions of configuration changes
    - _Requirements: 2.7_

  - [x] 3.2 Implement LSP availability monitoring
    - Monitor external LSP server availability
    - Detect when LSP servers become available/unavailable
    - Automatically switch providers when availability changes
    - Support periodic health checks
    - _Requirements: 2.9, 2.10_

  - [x] 3.3 Implement provider availability callbacks
    - Create callback mechanism for provider availability changes
    - Notify IDE extensions when providers change
    - Support hot-reload without IDE restart
    - _Requirements: 2.9, 2.10_

  - [x] 3.4 Write property tests for hot-reload
    - **Property 3: Hot-Reload Configuration**
    - **Validates: Requirements 2.7, 2.9, 2.10**
    - Test configuration reload without restart
    - Test provider switching on availability changes
    - Test with 100+ random configuration change scenarios

- [x] 4. IDE Integration Manager

  - Implement central IDE request handler
  - Create IDE-specific communication protocols
  - Handle IDE requests and format responses
  - _Requirements: 1.1, 1.3, 1.4, 1.5_

  - [x] 4.1 Implement IDE Integration Manager

    - Create `IdeIntegrationManager` that receives IDE requests
    - Route requests through provider chain
    - Format responses for IDE consumption
    - Handle IDE-specific communication protocols
    - _Requirements: 1.1, 1.5_

  - [x] 4.2 Implement IDE request handlers

    - Implement `handle_completion_request` method
    - Implement `handle_diagnostics_request` method
    - Implement `handle_hover_request` method
    - Implement `handle_definition_request` method
    - _Requirements: 1.3, 1.4_

  - [x] 4.3 Implement IDE response formatting

    - Format completion items for IDE consumption
    - Format diagnostics for IDE display
    - Format hover information for IDE display
    - Format definition locations for IDE navigation
    - _Requirements: 1.5_

  - [x] 4.4 Write property tests for IDE request handling

    - **Property 5: IDE Request Handling**
    - **Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5**
    - Test that IDE requests are processed correctly
    - Test that responses are formatted correctly
    - Test with 100+ random IDE request scenarios

- [-] 5. VS Code Extension Integration

  - Create VS Code extension for IDE integration
  - Implement VS Code-specific communication protocol
  - Support VS Code settings and configuration
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

  - [x] 5.1 Create VS Code extension scaffold

    - Create `projects/ricecoder/extensions/vscode/` directory
    - Set up `package.json` with extension metadata
    - Create TypeScript project structure
    - Implement extension activation and deactivation
    - _Requirements: 3.1_

  - [x] 5.2 Implement VS Code communication protocol

    - Create JSON-RPC client for communicating with ricecoder
    - Implement request/response handling
    - Support streaming responses for long-running operations
    - _Requirements: 3.2_

  - [x] 5.3 Implement VS Code completion provider

    - Register completion provider with VS Code
    - Forward completion requests to ricecoder
    - Format ricecoder responses for VS Code
    - Support snippet expansion
    - _Requirements: 3.2, 3.3_

  - [x] 5.4 Implement VS Code diagnostics provider

    - Register diagnostics provider with VS Code
    - Forward diagnostics requests to ricecoder
    - Display diagnostics in VS Code editor
    - Support quick fixes from diagnostics
    - _Requirements: 3.2, 3.3_

  - [x] 5.5 Implement VS Code hover provider

    - Register hover provider with VS Code
    - Forward hover requests to ricecoder
    - Display hover information in VS Code
    - _Requirements: 3.2, 3.3_

  - [x] 5.6 Implement VS Code command palette integration

    - Register ricecoder commands in command palette
    - Support common ricecoder operations (chat, review, generate)
    - Provide keyboard shortcuts
    - _Requirements: 3.3_

  - [x] 5.7 Implement VS Code settings integration

    - Read VS Code settings for ricecoder configuration
    - Support settings for provider selection, timeouts, etc.
    - Validate settings and provide error messages
    - _Requirements: 3.5_

  - [x] 5.8 Write integration tests for VS Code extension

    - Test VS Code communication protocol
    - Test completion, diagnostics, hover providers

    - Test command palette integration
    - Test settings integration
    - _Requirements: 3.1-3.6_

- [x] 6. Terminal Editor Integration

  - Create vim/neovim/emacs integration
  - Implement editor-specific communication protocols
  - Support editor configuration
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

  - [x] 6.1 Implement vim/neovim plugin

    - Create `projects/ricecoder/extensions/vim/` directory
    - Implement vim plugin in VimScript/Lua
    - Create JSON-RPC client for communicating with ricecoder
    - Support vim completion, diagnostics, hover
    - _Requirements: 4.1_

  - [x] 6.2 Implement emacs integration

    - Create `projects/ricecoder/extensions/emacs/` directory
    - Implement emacs integration in Elisp
    - Create JSON-RPC client for communicating with ricecoder
    - Support emacs completion, diagnostics, hover
    - _Requirements: 4.2_

  - [x] 6.3 Implement editor-specific configuration

    - Support vim/neovim configuration files
    - Support emacs configuration files
    - Load editor-specific settings
    - _Requirements: 4.4_

  - [x] 6.4 Write integration tests for terminal editors

    - Test vim/neovim plugin communication
    - Test emacs integration communication
    - Test editor-specific configuration
    - _Requirements: 4.1-4.5_

- [x] 7. Configuration Validation and Error Handling

  - Implement comprehensive error handling
  - Validate all configuration
  - Provide clear error messages
  - _Requirements: 2.8, 1.6_

  - [x] 7.1 Implement configuration validation
    - Validate IDE configuration against schema
    - Check for required fields
    - Validate field values
    - Provide clear error messages with remediation steps
    - _Requirements: 2.8_

  - [x] 7.2 Implement error handling for provider chain

    - Handle LSP server failures
    - Handle configuration errors
    - Handle IDE communication errors
    - Provide clear error messages
    - _Requirements: 2.6, 2.8_

  - [x] 7.3 Write property tests for configuration validation

    - **Property 4: Configuration Validation**
    - **Validates: Requirements 2.8**
    - Test that invalid configuration is rejected
    - Test that error messages are clear
    - Test with 100+ random invalid configuration scenarios

- [x] 8. IDE-Specific Configuration Support

  - Implement IDE-specific configuration
  - Support IDE settings and preferences
  - Apply IDE-specific behavior
  - _Requirements: 1.6, 3.5_

  - [x] 8.1 Implement IDE-specific configuration

    - Create IDE-specific configuration types
    - Load IDE-specific settings
    - Apply IDE-specific behavior

    - _Requirements: 1.6, 3.5_

  - [x] 8.2 Write property tests for IDE-specific configuration

    - **Property 6: IDE-Specific Configuration**
    - **Validates: Requirements 1.6**
    - Test that IDE-specific settings are applied
    - Test with 100+ random IDE configuration scenarios

- [x] 9. Checkpoint - Ensure all tests pass




  - Run all unit tests
  - Run all property-based tests
  - Run all integration tests
  - Verify code coverage > 80%
  - Verify zero clippy warnings

- [x] 10. Documentation and Wiki Updates

  - Create IDE integration documentation
  - Update wiki with IDE integration guides
  - Document configuration options
  - Document troubleshooting
  - _Requirements: All_

  - [x] 10.1 Create IDE integration documentation

    - Create `projects/ricecoder.wiki/IDE-Integration.md`
    - Document IDE integration architecture
    - Document provider chain
    - Document configuration options
    - _Requirements: All_

  - [x] 10.2 Create VS Code extension guide

    - Create `projects/ricecoder.wiki/VS-Code-Extension.md`
    - Document installation and setup
    - Document features and usage
    - Document troubleshooting
    - _Requirements: 3.1-3.6_

  - [x] 10.3 Create terminal editor integration guide

    - Create `projects/ricecoder.wiki/Terminal-Editor-Integration.md`
    - Document vim/neovim plugin setup
    - Document emacs integration setup
    - Document troubleshooting
    - _Requirements: 4.1-4.5_

  - [x] 10.4 Update main wiki home page

    - Add links to IDE integration documentation
    - Update feature list
    - Update status indicators
    - _Requirements: All_
