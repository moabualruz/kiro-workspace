# External LSP Integration - Implementation Tasks

**Status**: Phase 4 - Beta Polishing (End of Phase)

**Date**: December 4, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

---

## Overview

This document provides the implementation plan for External LSP Integration. Tasks are organized hierarchically and build incrementally on previous work.

---

## Implementation Tasks

- [x] 1. LSP Server Registry and Configuration

  - [x] 1.1 Create ricecoder-external-lsp crate and set up infrastructure

    - Create new crate: `crates/ricecoder-external-lsp/`
    - Define LspServerConfig and LspServerRegistry types
    - Set up module structure (client/, process/, registry/, mapping/, merger/)
    - _Requirements: ELSP-0, ELSP-2.1_

  - [x] 1.2 Implement configuration loading from YAML

    - Load LSP server definitions from `lsp-servers.yaml`
    - Support configuration hierarchy (Runtime → Project → User → Built-in)
    - Validate configuration schema
    - _Requirements: ELSP-2.1, ELSP-7.1, ELSP-7.3_

  - [x] 1.3 Implement LSP server discovery

    - Check common installation paths for LSP executables
    - Verify executable exists and is runnable
    - Report clear errors with installation instructions
    - _Requirements: ELSP-2.5, ELSP-7.4_

  - [x] 1.4 Create default configurations for Tier 1 servers

    - rust-analyzer configuration
    - typescript-language-server configuration
    - pylsp configuration
    - _Requirements: ELSP-2.1_

  - [x] 1.5 Write property tests for configuration

    - **Property 4: Configuration Consistency**
    - **Validates: Requirements ELSP-2.4**

- [x] 2. Process Manager

  - [x] 2.1 Implement process spawning

    - Spawn LSP server process with configured executable and args
    - Set up stdio communication (stdin/stdout)
    - Handle spawn failures gracefully
    - _Requirements: ELSP-1.1, ELSP-1.2_

  - [x] 2.2 Implement process lifecycle management

    - Track process state (Stopped, Starting, Running, etc.)
    - Implement graceful shutdown on ricecoder exit
    - Ensure no orphaned processes
    - _Requirements: ELSP-1.4, ELSP-1.6_

  - [x] 2.3 Implement health checking

    - Periodic health check requests to LSP servers
    - Detect unresponsive servers
    - Mark unhealthy servers for restart
    - _Requirements: ELSP-1.5_

  - [x] 2.4 Implement auto-restart with exponential backoff

    - Restart crashed servers automatically
    - Use exponential backoff between restart attempts
    - Limit maximum restart attempts
    - _Requirements: ELSP-1.3_

  - [x] 2.5 Implement client pool management

    - Reuse LSP server instances for same language
    - Limit concurrent processes to configured maximum
    - Implement idle timeout shutdown
    - _Requirements: ELSP-1.6, NFR-3.1, NFR-3.2_

  - [x] 2.6 Write property tests for process manager

    - **Property 1: Process Lifecycle Consistency**
    - **Validates: Requirements ELSP-1.1, ELSP-1.4**

- [x] 2.7 Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 3. Output Mapping and Transformation
  - [x] 3.1 Implement JSON path expression parser

    - Parse JSON path expressions (e.g., `$.result.items[*].label`)
    - Support nested field access and array indexing
    - Handle edge cases and invalid paths gracefully
    - _Requirements: ELSP-2.5.6_

  - [x] 3.2 Implement output transformation engine
    - Load transformation rules from configuration
    - Apply JSON path expressions to extract fields
    - Support custom transformation functions
    - Handle transformation errors with clear messages
    - _Requirements: ELSP-2.5.1, ELSP-2.5.2, ELSP-2.5.3, ELSP-2.5.4_

  - [x] 3.3 Implement completion output mapping

    - Map LSP completion responses to ricecoder CompletionItem
    - Support custom field mappings via configuration
    - Apply transformation functions if configured
    - _Requirements: ELSP-2.5.1, ELSP-2.5.7_

  - [x] 3.4 Implement diagnostics output mapping
    - Map LSP diagnostic responses to ricecoder Diagnostic
    - Support custom field mappings via configuration
    - Apply transformation functions if configured
    - _Requirements: ELSP-2.5.2, ELSP-2.5.7_

  - [x] 3.5 Implement hover output mapping
    - Map LSP hover responses to ricecoder HoverInfo
    - Support custom field mappings via configuration
    - Apply transformation functions if configured
    - _Requirements: ELSP-2.5.3, ELSP-2.5.7_

  - [x] 3.6 Write property tests for output mapping

    - **Property 5: Output Mapping Correctness**
    - **Validates: Requirements ELSP-2.5**

- [x] 4. LSP Client Communication

  - [x] 4.1 Implement JSON-RPC 2.0 protocol handler

    - Serialize requests to JSON-RPC format
    - Parse responses and notifications
    - Handle protocol errors
    - _Requirements: ELSP-3.2, ELSP-3.3_

  - [x] 4.2 Implement capability negotiation

    - Send initialize request with client capabilities
    - Parse server capabilities from response
    - Store capabilities for feature detection
    - _Requirements: ELSP-3.1_

  - [x] 4.3 Implement request/response correlation

    - Track pending requests by ID
    - Match responses to pending requests
    - Handle request timeouts
    - _Requirements: ELSP-3.3, ELSP-3.4_

  - [x] 4.4 Implement notification handling

    - Process server notifications asynchronously
    - Handle textDocument/publishDiagnostics
    - Handle window/logMessage and window/showMessage
    - _Requirements: ELSP-3.5_

  - [x] 4.5 Implement document synchronization

    - Send textDocument/didOpen on file open
    - Send textDocument/didChange on edits
    - Send textDocument/didClose on file close
    - _Requirements: ELSP-3.6_

  - [x] 4.6 Write property tests for LSP client

    - **Property 2: Request-Response Correlation**
    - **Validates: Requirements ELSP-3.3, ELSP-3.4**

- [x] 5. Semantic Feature Integration

  - [x] 5.1 Implement completion forwarding

    - Forward textDocument/completion to external LSP
    - Parse completion response
    - Handle completion timeout with fallback
    - _Requirements: ELSP-4.1, ELSP-4.3_

  - [x] 5.2 Implement completion merging

    - Merge external completions with internal
    - Deduplicate by label
    - Preserve snippet syntax and documentation
    - _Requirements: ELSP-4.2, ELSP-4.4, ELSP-4.5_

  - [x] 5.3 Implement diagnostics forwarding

    - Receive textDocument/publishDiagnostics notifications
    - Parse and convert to ricecoder Diagnostic type
    - Handle stale diagnostics
    - _Requirements: ELSP-5.1, ELSP-5.2, ELSP-5.5_

  - [x] 5.4 Implement diagnostics merging

    - Merge external diagnostics with internal
    - Deduplicate by range and message
    - Include code actions from external LSP
    - _Requirements: ELSP-5.3, ELSP-5.6_

  - [x] 5.5 Implement hover forwarding

    - Forward textDocument/hover to external LSP
    - Parse hover response with markdown
    - Fall back to internal on failure
    - _Requirements: ELSP-6.1, ELSP-6.5, ELSP-6.6_

  - [x] 5.6 Implement navigation forwarding

    - Forward textDocument/definition to external LSP
    - Forward textDocument/references to external LSP
    - Navigate to returned locations
    - _Requirements: ELSP-6.2, ELSP-6.3, ELSP-6.4_

  - [x] 5.7 Write property tests for semantic features

    - **Property 3: Graceful Degradation**
    - **Validates: Requirements ELSP-4.3, ELSP-5.4, ELSP-6.5**

- [x] 6. Integration with Existing Crates



  - [x] 6.1 Integrate with ricecoder-lsp


    - Extend LspServer to use external LSP proxy
    - Route requests based on language
    - Maintain backward compatibility
    - _Requirements: ELSP-0.1_


  - [x] 6.2 Integrate with ricecoder-completion

    - Extend completion engine to query external LSP
    - Use merger for combining results
    - Preserve existing internal completion behavior
    - _Requirements: ELSP-0.1, ELSP-4.2_


  - [x] 6.3 Integrate with ricecoder-storage

    - Load registry from storage
    - Use PathResolver for executable paths
    - Cache server state
    - _Requirements: ELSP-7.1, ELSP-7.2, ELSP-7.5_


  - [x] 6.4 Write integration tests

    - Test with mock LSP server
    - Test graceful degradation
    - Test configuration reload
    - _Requirements: All ELSP requirements_

- [-] 7. Tier 1 Server Support


  - [x] 7.1 Implement rust-analyzer support


    - Test spawn and initialization
    - Verify completion, diagnostics, hover
    - Document any rust-analyzer specific handling
    - _Requirements: ELSP-1, ELSP-4, ELSP-5, ELSP-6_

  - [x] 7.2 Implement typescript-language-server support


    - Test spawn and initialization
    - Verify completion, diagnostics, hover
    - Handle tsconfig.json detection
    - _Requirements: ELSP-1, ELSP-4, ELSP-5, ELSP-6_



  - [x] 7.3 Implement pylsp support

    - Test spawn and initialization
    - Verify completion, diagnostics, hover
    - Handle virtual environment detection
    - _Requirements: ELSP-1, ELSP-4, ELSP-5, ELSP-6_

- [x] 8. Documentation and Final Checkpoint




  - [x] 8.1 Create new wiki documentation


    - Create `projects/ricecoder.wiki/External-LSP-Integration.md`
    - Create `projects/ricecoder.wiki/External-LSP-Configuration.md`
    - Create `projects/ricecoder.wiki/Custom-LSP-Servers.md` (guide for adding custom LSP servers with output mapping)
    - Update `projects/ricecoder.wiki/Home.md` with links
    - _Requirements: ELSP-8.3, ELSP-8.4, ELSP-8.5_


  - [x] 8.2 Write API documentation

    - Document LspServerRegistry interface
    - Document ProcessManager interface
    - Document LspClient interface
    - Document OutputMappingConfig and transformation rules
    - Add usage examples for custom LSP servers
    - _Requirements: All ELSP requirements_


  - [x] 8.3 Update existing wiki documentation

    - Update `projects/ricecoder.wiki/Code-Completion.md` with external LSP integration section
    - Update `projects/ricecoder.wiki/Architecture-Overview.md` with LSP proxy layer diagram
    - Create or update `projects/ricecoder.wiki/LSP-Integration.md` with external LSP support
    - Add migration notes section to relevant pages
    - Verify all cross-references and links are valid
    - Update "Last Updated" dates on all modified pages
    - _Requirements: ELSP-9.1, ELSP-9.2, ELSP-9.3, ELSP-9.4, ELSP-9.5, ELSP-9.6_


  - [x] 8.4 Final checkpoint - Ensure all tests pass

    - Run full test suite: `cargo test --all`
    - Verify all property tests pass
    - Verify no clippy warnings
    - Verify performance targets met
    - _Requirements: All ELSP requirements_


- [x] 9. Code Cleanup and Refactoring



  - [x] 9.1 Mark internal providers as fallback


    - Update `ricecoder-completion/src/providers.rs` with fallback documentation
    - Add doc comments explaining when fallback is used
    - Update module-level documentation in `ricecoder-completion/src/lib.rs`
    - _Requirements: ELSP-10.1, ELSP-10.3, ELSP-10.6_



  - [x] 9.2 Update completion engine documentation

    - Update `ricecoder-completion/src/engine.rs` to document external LSP routing
    - Add architecture comments explaining the completion flow
    - Document the merge strategy for external + internal completions
    - _Requirements: ELSP-10.3, ELSP-10.6_


  - [x] 9.3 Update LSP module documentation

    - Update `ricecoder-lsp/src/lib.rs` with external LSP proxy documentation
    - Update `ricecoder-lsp/src/completion.rs` with routing documentation
    - Document fallback behavior in diagnostics and hover modules
    - _Requirements: ELSP-10.3, ELSP-10.6_


  - [x] 9.4 Identify and remove redundant code

    - Review completion providers for redundant code paths
    - Consolidate duplicate logic between internal and external paths
    - Remove dead code that is no longer needed
    - _Requirements: ELSP-10.2_


  - [x] 9.5 Verify backward compatibility

    - Ensure all existing public APIs remain unchanged
    - Verify existing tests still pass
    - Test that internal-only mode works when no external LSP configured
    - _Requirements: ELSP-10.4, ELSP-10.5_


  - [x] 9.6 Write migration guide

    - Create `projects/ricecoder.wiki/Migration-External-LSP.md`
    - Document what changed from internal-only to external LSP
    - Document configuration requirements
    - Document fallback behavior
    - Link from main documentation pages
    - _Requirements: ELSP-9.4_

---

## Task Marking Convention

- **No asterisk** (`- [ ] 1.1`): Required task for core functionality
- **Asterisk** (`- [ ] 1.1`): Optional task (testing, documentation) that can be deferred
- **Checked** (`- [x] 1.1`): Completed task

---

## Task Summary

| Task Group | Tasks | Focus |
|------------|-------|-------|
| 1. LSP Server Registry | 1.1-1.5 | Configuration and discovery |
| 2. Process Manager | 2.1-2.7 | Process lifecycle and health |
| 3. Output Mapping | 3.1-3.6 | JSON path parsing and transformation |
| 4. LSP Client Communication | 4.1-4.6 | JSON-RPC protocol |
| 5. Semantic Feature Integration | 5.1-5.7 | Completion, diagnostics, hover |
| 6. Integration with Existing Crates | 6.1-6.4 | ricecoder-lsp, ricecoder-completion |
| 7. Tier 1 Server Support | 7.1-7.3 | rust-analyzer, tsserver, pylsp |
| 8. Documentation | 8.1-8.4 | New and updated wiki pages |
| 9. Code Cleanup | 9.1-9.6 | Refactoring and migration |

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-external-lsp/requirements.md`
- **Design**: `.kiro/specs/ricecoder-external-lsp/design.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **Current LSP Spec**: `.kiro/specs/ricecoder-lsp/`
- **Current Completion Spec**: `.kiro/specs/ricecoder-completion/`
