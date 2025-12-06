# MCP Integration - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 6, 2025

**Last Updated**: December 6, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-mcp/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-mcp/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement Model Context Protocol support to enable custom tools and service integrations. This includes MCP client implementation, tool registry, permission system integration, and error handling.

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-mcp/requirements.md`
- Design: `.kiro/specs/ricecoder-mcp/design.md`

**Implementation Status**: Starting from scratch - no ricecoder-mcp crate exists yet

---

## Implementation Plan

- [-] 1. MCP Core Infrastructure

  - [x] 1.1 Create ricecoder-mcp crate structure

    - Create `projects/ricecoder/crates/ricecoder-mcp/` directory
    - Create `Cargo.toml` with workspace dependencies
    - Set up module organization: `client`, `registry`, `config`, `marshaler`, `executor`, `error`
    - Add to workspace members in `projects/ricecoder/Cargo.toml`
    - Create `src/lib.rs` with module declarations and public exports
    - _Requirements: 1.1_

  - [x] 1.2 Implement error types and protocol structures

    - Define `MCPError` enum with specific error variants (ServerError, ConfigError, ValidationError, TimeoutError, etc.)
    - Implement `thiserror` integration for error handling
    - Define protocol message types (ToolCall, ToolResult, ToolError)
    - Create serialization/deserialization for protocol messages
    - _Requirements: 1.1, 1.2, 5.1_

  - [ ] 1.3 Implement Tool Marshaler component
    - Create `marshaler.rs` module with `ToolMarshaler` struct
    - Implement input marshaling (agent format to MCP format)
    - Implement output unmarshaling (MCP format to agent format)
    - Add parameter validation before marshaling
    - Add output validation after unmarshaling
    - Support type conversion for JSON values
    - _Requirements: 1.2, 1.3, 5.4, 5.5_

  - [x] 1.4 Write property test for tool marshaling round-trip

    - **Property 1**: Tool registration consistency
    - **Validates: Requirements 1.1, 4.1**

- [x] 2. MCP Client Implementation

  - [x] 2.1 Implement MCP client core

    - Create `client.rs` module with `MCPClient` struct
    - Implement client connection management (connect, disconnect)
    - Implement server discovery mechanism
    - Add tool discovery from servers
    - Support multiple concurrent server connections
    - _Requirements: 1.1, 1.2_

  - [x] 2.2 Implement server connection pooling

    - Create `connection_pool.rs` module
    - Implement connection pool with configurable size
    - Add connection lifecycle management (acquire, release, reuse)
    - Implement connection validation and health checks
    - _Requirements: 1.4, 5.2_

  - [x] 2.3 Implement server health checking and reconnection

    - Create `health_check.rs` module
    - Add periodic availability detection
    - Detect server disconnection and unavailability
    - Implement reconnection logic with exponential backoff
    - Report persistent failures to user
    - _Requirements: 1.4, 5.2_

  - [x] 2.4 Write property test for error isolation

    - **Property 3**: Error isolation
    - **Validates: Requirements 5.1, 5.2**

- [x] 3. Tool Registry and Management

  - [x] 3.1 Implement tool registry

    - Create `registry.rs` module with `ToolRegistry` struct
    - Implement registry data structure with tool metadata
    - Implement tool registration from MCP servers
    - Add tool lookup and discovery by ID
    - Implement tool organization by category and server
    - Detect and handle naming conflicts across servers
    - _Requirements: 1.1, 1.5, 4.1, 4.2, 4.5_

  - [x] 3.2 Implement tool metadata management

    - Create `metadata.rs` module with `ToolMetadata` struct
    - Store tool descriptions, parameters, and return types
    - Implement tool documentation retrieval
    - Add tool categorization and organization
    - Support tool querying with detailed information
    - _Requirements: 4.2, 4.3, 4.4_

  - [x] 3.3 Implement Permission Manager integration

    - Create `permissions.rs` module with `PermissionManager` struct
    - Integrate with `ricecoder-permissions` crate
    - Implement permission checking (allow/ask/deny levels)
    - Support wildcard pattern matching for tool IDs
    - Handle per-agent permission overrides
    - Log permission decisions
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

  - [x] 3.4 Write property test for permission enforcement

    - **Property 2**: Permission enforcement
    - **Validates: Requirements 3.1, 3.3**

  - [x] 3.5 Write property test for permission wildcard matching

    - **Property 6**: Permission wildcard matching
    - **Validates: Requirements 3.4**

  - [x] 3.6 Write property test for per-agent permission override

    - **Property 7**: Per-agent permission override
    - **Validates: Requirements 3.5**

- [x] 4. Configuration and Lifecycle

  - [x] 4.1 Implement configuration loader using ricecoder-storage

    - Create `config.rs` module with `MCPConfig` struct
    - Use `ricecoder-storage` to parse MCP server configurations (YAML/JSON)
    - Use `ricecoder-storage` to parse custom tool definitions (JSON/Markdown)
    - Use `ricecoder-storage` to parse permission configurations (YAML/JSON)
    - Define configuration schemas for validation
    - Leverage `ricecoder-storage`'s loading precedence (project → user → defaults)
    - _Requirements: 2.1, 2.2, 2.4, 2.5, 3.1_

  - [x] 4.2 Implement server lifecycle management

    - Create `lifecycle.rs` module with `ServerLifecycle` struct
    - Create server startup logic with timeout handling
    - Implement server shutdown and cleanup
    - Add server health checking and availability detection
    - Implement reconnection with exponential backoff
    - Support configurable max retries
    - _Requirements: 1.4, 1.5, 5.2_

  - [x] 4.3 Implement Custom Tool Executor component

    - Create `executor.rs` module with `CustomToolExecutor` struct
    - Support custom tool registration from configuration
    - Implement custom tool execution with parameter validation
    - Add custom tool error handling
    - Support custom tool output validation
    - _Requirements: 2.1, 2.2, 2.3, 5.4, 5.5_

  - [x] 4.4 Implement configuration hot-reload

    - Create `hot_reload.rs` module with `ConfigWatcher` struct
    - Use `ricecoder-storage` file watching capabilities
    - Detect configuration file changes
    - Reload configurations without restart
    - Validate new configurations before applying
    - Update tool registry with new tools
    - _Requirements: 4.1_

- [ ] 5. Error Handling and Recovery

  - [x] 5.1 Implement comprehensive error handling

    - Expand `MCPError` enum with all error variants
    - Catch tool execution errors with specific error types
    - Catch MCP server errors and disconnections
    - Catch configuration validation errors
    - Catch parameter validation errors
    - Catch output validation errors
    - Implement naming conflict detection and reporting
    - _Requirements: 1.5, 5.1, 5.2, 5.3, 5.4, 5.5_

  - [x] 5.2 Implement error recovery

    - Implement server reconnection with exponential backoff
    - Add comprehensive error logging with context using `tracing`
    - Implement graceful degradation (continue with available servers)
    - Support timeout handling and interruption
    - _Requirements: 5.2, 5.3_

  - [x] 5.3 Implement error reporting

    - Create user-friendly error messages
    - Add error context (tool ID, parameters, stack trace)
    - Implement structured error logging
    - Support error reporting to user
    - _Requirements: 5.1, 5.4, 5.5_

- [x] 6. Integration with Agent System

  - [x] 6.1 Integrate with ricecoder-agents

    - Create `agent_integration.rs` module
    - Add tool invocation capability to agent system
    - Implement tool execution in agent workflow
    - Add tool discovery to agent capabilities
    - _Requirements: 1.2, 1.3_

  - [x] 6.2 Integrate with ricecoder-permissions

    - Use `ricecoder-permissions` for permission checking
    - Implement permission prompts in agent workflow
    - Add permission logging
    - _Requirements: 3.1, 3.2, 3.3_

  - [x] 6.3 Integrate with ricecoder-storage

    - Use `ricecoder-storage` for configuration management
    - Implement tool registry persistence
    - _Requirements: 4.1_

- [x] 7. Testing and Validation

  - [x] 7.1 Write unit tests

    - Test tool registration and discovery from MCP servers
    - Test custom tool registration from JSON and Markdown
    - Test permission checking with all levels (allow/ask/deny)
    - Test wildcard pattern matching
    - Test per-agent permission overrides
    - Test configuration parsing (YAML/JSON/Markdown)
    - Test parameter validation
    - Test output validation
    - Test error handling for all error types
    - Test naming conflict detection
    - _Requirements: 1.1, 2.1, 3.1, 5.1_

  - [x] 7.2 Write property test for custom tool registration

    - **Property 5**: Custom tool registration
    - **Validates: Requirements 2.1, 2.4, 2.5**

  - [x] 7.3 Write property test for tool discovery completeness
    - **Property 4**: Tool discovery completeness
    - **Validates: Requirements 1.1, 4.1, 4.2**

  - [x] 7.4 Write integration tests

    - Test MCP server integration and full lifecycle
    - Test tool execution end-to-end
    - Test permission system integration with agent system
    - Test error recovery and reconnection
    - Test configuration hot-reload
    - Test per-agent permission overrides
    - Test tool organization by category and server
    - Test naming conflict resolution
    - Test custom tool execution with parameter validation
    - Test tool marshaling with various data types
    - _Requirements: 1.1, 1.2, 2.1, 3.1_

  - [x] 7.5 Write performance tests
    - Verify tool execution completes in < 5 seconds
    - Verify tool discovery completes in < 1 second
    - Verify MCP server connection establishes in < 2 seconds
    - Verify permission checks complete in < 100ms
    - Verify configuration hot-reload completes in < 500ms
    - _Requirements: Non-Functional Requirements_

- [x] 8. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 9. Documentation and Examples

  - [x] 9.1 Create MCP integration documentation

    - Document MCP server setup and configuration
    - Document custom tool definition (JSON/Markdown formats)
    - Document permission configuration and wildcard patterns
    - Document tool discovery and querying
    - Document error handling and recovery
    - Document naming conflict resolution
    - _Requirements: 4.2, 4.3, 4.4_

  - [x] 9.2 Create example configurations

    - Create example MCP server configuration (YAML/JSON)
    - Create example custom tool configuration (JSON/Markdown)
    - Create example permission configuration
    - Create example database server integration
    - Create example API service integration
    - _Requirements: 1.1, 2.1, 2.4, 2.5_

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **Permissions System**: `.kiro/specs/ricecoder-permissions/tasks.md`
