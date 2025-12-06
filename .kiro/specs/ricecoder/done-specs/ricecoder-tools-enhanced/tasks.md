# Enhanced Tools - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 6, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-tools/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-tools/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement webfetch, patch, todowrite, todoread, and websearch tools with hybrid MCP provider architecture. Tools are implemented as a new crate `ricecoder-tools` that integrates with the existing ricecoder ecosystem.

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-tools-enhanced/requirements.md`
- Design: `.kiro/specs/ricecoder-tools-enhanced/design.md`

---

## Implementation Plan

- [x] 1. Create ricecoder-tools Crate and Core Infrastructure

  - [x] 1.1 Create ricecoder-tools crate structure and error types

    - Create `projects/ricecoder/crates/ricecoder-tools/` directory with `Cargo.toml`
    - Add dependencies: reqwest, tokio, serde, thiserror, tracing, similar (for diff parsing)
    - Create `src/lib.rs` with module organization
    - Create modules: `error.rs`, `result.rs`, `provider.rs`, `webfetch.rs`, `patch.rs`, `todo.rs`, `search.rs`
    - Implement `ToolError` struct with code, message, details, suggestion fields
    - Implement `ToolResult<T>` struct with success, data, error, metadata fields
    - Implement `ResultMetadata` struct with duration_ms, provider, timestamp fields
    - Implement `Display` and `Error` traits for `ToolError`
    - Implement `From` conversions for common error types (reqwest, io, serde_json)
    - Add ricecoder-tools to workspace `Cargo.toml` members list
    - _Requirements: 1.1, 1.4, 2.1, 2.4, 3.1, 4.1, 4.4_

  - [x] 1.2 Implement provider trait and registry

    - Create `Provider` trait with `execute()` method and associated types
    - Create `ProviderRegistry` struct for tool lookup and management
    - Implement provider priority chain (MCP → Built-in → Error)
    - Add MCP server availability checking via ricecoder-mcp integration
    - Support hot-reload of MCP server availability with TTL caching (5 seconds)
    - Implement graceful fallback when MCP unavailable
    - Add tracing for provider selection and fallback events
    - _Requirements: 1.1, 1.7, 2.1, 2.7, 3.1, 3.7, 4.1, 4.7_

- [x] 2. Webfetch Tool Implementation

  - [x] 2.1 Implement webfetch URL validation and HTTP client

    - Create `WebfetchInput` struct with url and optional max_size fields
    - Implement URL format validation (http/https only, reject private IPs, localhost)
    - Implement SSRF prevention checks
    - Create HTTP client with 10-second timeout using reqwest
    - Handle network errors with detailed context
    - Support content truncation at 50KB with truncation indicator in metadata
    - Return structured `WebfetchOutput` with content and metadata
    - _Requirements: 1.1, 1.2, 1.5, 1.6_

  - [x] 2.2 Implement webfetch MCP integration

    - Query ricecoder-mcp for available webfetch servers
    - Delegate to MCP server if available
    - Fall back to built-in implementation on MCP failure
    - Log fallback events with trace IDs for debugging
    - _Requirements: 1.1, 1.7_

  - [x] 2.3 Write property tests for webfetch

    - **Property 1**: Webfetch content retrieval - For any valid URL, webfetch returns content or specific error
    - **Property 2**: Webfetch timeout enforcement - Operations exceeding 10 seconds timeout
    - **Property 3**: Webfetch content truncation - Content >50KB is truncated with indicator
    - **Validates: Requirements 1.1, 1.2, 1.5, 1.6**

- [x] 3. Patch Tool Implementation
  - [x] 3.1 Implement unified diff parser and patch application

    - Create `PatchInput` struct with file_path and patch_content fields
    - Implement unified diff format parser using `similar` crate (extract hunks with line numbers)
    - Validate patch structure and report format errors with line numbers
    - Implement hunk application engine with conflict detection
    - Apply hunks sequentially to target file
    - Preserve file on failure (atomic per hunk)
    - Report failed hunks with line numbers and context
    - Return `PatchOutput` with applied_hunks, failed_hunks, and detailed error info
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5, 2.6_

  - [x] 3.2 Implement patch MCP integration
    - Query ricecoder-mcp for available patch servers
    - Delegate to MCP server if available
    - Fall back to built-in implementation on MCP failure
    - _Requirements: 2.1, 2.7_

  - [x] 3.3 Write property tests for patch

    - **Property 4**: Patch safety - Patch application succeeds completely or fails without modifying file
    - **Property 5**: Patch conflict detection - Conflicting patches report which hunks failed
    - **Property 6**: Patch format validation - Invalid patches are rejected without file modification
    - **Validates: Requirements 2.2, 2.3, 2.4, 2.5, 2.6**

- [x] 4. Todo Tools Implementation

  - [x] 4.1 Implement todo data model and storage

    - Create `Todo` struct with id, title, description, status, priority fields
    - Implement serialization/deserialization using serde
    - Create validation for todo fields (non-empty title, valid status/priority enums)
    - Integrate with ricecoder-storage for persistence at `~/.ricecoder/todos.json`
    - Implement `load_todos()` function with error handling
    - Implement `save_todos()` function with atomic writes
    - Handle storage errors gracefully with detailed error messages
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

  - [x] 4.2 Implement todowrite and todoread tools

    - Create `TodowriteInput` struct accepting list of todos
    - Implement todowrite: create new todos or update existing todos by id
    - Persist changes immediately to storage
    - Return `TodowriteOutput` with created/updated counts
    - Create `TodoreadInput` struct with optional filters (status, priority)
    - Implement todoread: read todos from storage with optional filtering
    - Handle empty todo list gracefully
    - Return `TodoreadOutput` with filtered todos list
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

  - [x] 4.3 Implement todo MCP integration

    - Query ricecoder-mcp for available todo servers
    - Delegate to MCP server if available
    - Fall back to built-in implementation on MCP failure
    - _Requirements: 3.1, 3.7_

  - [x] 4.4 Write property tests for todos

    - **Property 7**: Todo persistence - Todos created via todowrite are returned identically by todoread
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5, 3.6**

- [x] 5. Web Search Tool Implementation

  - [x] 5.1 Implement web search query validation and built-in search

    - Create `SearchInput` struct with query, limit, offset fields
    - Implement query format validation and injection prevention
    - Integrate with free API (SearXNG or similar public search API)
    - No authentication required for built-in search
    - Return `SearchResult` with title, url, snippet, rank fields
    - Support pagination (limit + offset)
    - Implement 10-second timeout
    - Rank results by relevance (order from API)
    - Return `SearchOutput` with results list and total_count for pagination
    - _Requirements: 4.1, 4.2, 4.3, 4.5, 4.6, 4.8_

  - [x] 5.2 Implement web search MCP integration

    - Query ricecoder-mcp for available search servers
    - Support local search engines (Meilisearch, Typesense) via MCP
    - Delegate to MCP server if available
    - Fall back to built-in free search on MCP failure
    - _Requirements: 4.1, 4.7, 4.9_

  - [x] 5.3 Write property tests for web search

    - **Property 8**: Web search result ranking - Results are ranked by relevance
    - **Property 9**: Web search pagination - Queries with >100 results paginate correctly
    - **Property 10**: Web search timeout enforcement - Operations exceeding 10 seconds timeout
    - **Validates: Requirements 4.1, 4.2, 4.3, 4.5, 4.6**

- [x] 6. MCP Provider Architecture and Integration

  - [x] 6.1 Implement MCP provider priority chain and hot-reload

    - Create provider trait with execute() method for each tool type
    - Implement provider registry with fallback logic
    - Support multiple providers per tool type
    - Implement MCP server detection via ricecoder-mcp
    - Cache availability with TTL (5 seconds)
    - Support hot-reload of availability without restart
    - Handle MCP server failures gracefully with fallback
    - Log fallback events with trace IDs for debugging
    - _Requirements: 1.1, 1.7, 2.1, 2.7, 3.1, 3.7, 4.1, 4.7_

  - [x] 6.2 Write property tests for MCP integration

    - **Property 11**: MCP provider priority - MCP servers are used when available
    - **Property 12**: Graceful fallback - Built-in implementation used when MCP unavailable
    - **Validates: Requirements 1.1, 1.7, 2.1, 2.7, 3.1, 3.7, 4.1, 4.7**

- [x] 7. Error Handling and Validation

  - [x] 7.1 Implement comprehensive error handling

    - Create error types for all failure modes (validation, timeout, network, storage, etc.)
    - Implement error context with suggestions for corrective actions
    - Add error logging with trace IDs
    - Ensure all errors include actionable messages
    - _Requirements: 1.4, 2.4, 3.1, 4.4_

  - [x] 7.2 Implement timeout handling

    - Enforce 10-second timeout for webfetch using tokio::time::timeout
    - Enforce 1-second timeout for patch operations
    - Enforce 500ms timeout for todo operations
    - Enforce 10-second timeout for web search
    - Return timeout errors with clear messages
    - _Requirements: 1.6, 4.6_

- [x] 8. Integration with ricecoder Ecosystem

  - [x] 8.1 Register tools with ricecoder-agents

    - Create tool registry entries for webfetch, patch, todowrite, todoread, websearch
    - Implement tool invocation interface compatible with agent system
    - Handle tool results and errors in agent context
    - Add tools to agent registry
    - _Requirements: 1.1, 2.1, 3.1, 4.1_

  - [x] 8.2 Update workspace Cargo.toml

    - Add ricecoder-tools to workspace members list
    - Ensure all dependencies are in workspace.dependencies
    - Verify compilation and no warnings
    - _Requirements: 1.1_

- [x] 9. Unit Testing

  - [x] 9.1 Write unit tests for webfetch

    - Test valid URL retrieval with mock HTTP responses
    - Test invalid URL rejection (malformed, non-http/https)
    - Test timeout handling (mock slow responses)
    - Test content truncation at 50KB
    - Test error reporting with context
    - _Requirements: 1.1, 1.2, 1.5, 1.6_

  - [x] 9.2 Write unit tests for patch

    - Test valid patch application
    - Test conflict detection with overlapping hunks
    - Test invalid patch rejection (malformed format)
    - Test file preservation on failure
    - Test hunk-level reporting
    - _Requirements: 2.2, 2.3, 2.4, 2.5, 2.6_

  - [x] 9.3 Write unit tests for todos
    - Test create todos with valid data
    - Test read todos from storage
    - Test update todos with new values
    - Test persistence across restarts (using temp files)
    - Test storage error handling
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

  - [x] 9.4 Write unit tests for web search

    - Test query execution with mock search results
    - Test result ranking by relevance
    - Test pagination with limit and offset
    - Test timeout handling
    - Test query validation (injection prevention)
    - _Requirements: 4.1, 4.2, 4.3, 4.5, 4.6_

- [x] 10. Checkpoint - Ensure all tests pass

  - Ensure all unit tests pass
  - Ensure all property tests pass
  - Verify no compiler warnings
  - Ask the user if questions arise

- [x] 11. Documentation and Wiki Updates
  - [x] 11.1 Create wiki documentation
    - Create Enhanced Tools feature guide in wiki
    - Document webfetch tool usage with examples
    - Document patch tool usage with examples
    - Document todo tools usage with examples
    - Document web search tool usage with examples
    - Document MCP integration and configuration
    - _Requirements: All_

  - [x] 11.2 Update project README and status

    - Add Enhanced Tools to feature list
    - Update development status
    - Add links to wiki documentation
    - Update Project Status wiki page
    - _Requirements: All_


- [x] 12. Final Checkpoint - Ensure all tests pass


  - Ensure all tests pass
  - Verify no compiler warnings
  - Verify documentation is complete
  - Ask the user if questions arise

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **Agents**: `.kiro/specs/ricecoder-agents/tasks.md`
