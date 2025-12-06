# MCP Integration - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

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

MCP Integration provides a standardized protocol for extending RiceCoder with custom tools and services. This design implements the Model Context Protocol to enable seamless integration of external capabilities.

**Inspired by**: OpenCode's MCP support (<https://opencode.ai/docs/tools/>)

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Agent Layer                             │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              Agent Orchestrator                       │  │
│  │  ┌──────────────────────────────────────────────┐   │  │
│  │  │         Tool Invocation Request              │   │  │
│  │  └──────────────────────────────────────────────┘   │  │
│  └──────────────────────────────────────────────────────┘  │
│                           │                                  │
├───────────────────────────┼──────────────────────────────────┤
│                           ▼                                  │
│  ┌──────────────────────────────────────────────────────┐  │
│  │           MCP Tool Manager                           │  │
│  │  ┌──────────────────────────────────────────────┐   │  │
│  │  │  Tool Registry                               │   │  │
│  │  │  - Tool Metadata                             │   │  │
│  │  │  - Tool Permissions                          │   │  │
│  │  │  - Tool Routing                              │   │  │
│  │  └──────────────────────────────────────────────┘   │  │
│  └──────────────────────────────────────────────────────┘  │
│                           │                                  │
├───────────────────────────┼──────────────────────────────────┤
│                           ▼                                  │
│  ┌──────────────────────────────────────────────────────┐  │
│  │        MCP Client & Server Management               │  │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────┐  │  │
│  │  │ MCP Client   │  │ Server Pool  │  │ Protocol │  │  │
│  │  │ Connection   │  │ Management   │  │ Handler  │  │  │
│  │  └──────────────┘  └──────────────┘  └──────────┘  │  │
│  └──────────────────────────────────────────────────────┘  │
│                           │                                  │
├───────────────────────────┼──────────────────────────────────┤
│                           ▼                                  │
│  ┌──────────────────────────────────────────────────────┐  │
│  │         External MCP Servers                         │  │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────┐  │  │
│  │  │ Database     │  │ API Service  │  │ Custom   │  │  │
│  │  │ Server       │  │ Server       │  │ Server   │  │  │
│  │  └──────────────┘  └──────────────┘  └──────────┘  │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

---

## Components and Interfaces

### MCP Tool Manager

- **Purpose**: Central management of all tools (built-in, custom, MCP)
- **Responsibilities**:
  - Tool registration and discovery from MCP servers and custom configurations
  - Tool routing and invocation with marshaling
  - Permission checking and enforcement
  - Error handling and recovery
  - Tool organization by category/server
  - Naming conflict detection and resolution
- **Dependencies**: ricecoder-permissions, ricecoder-agents, ricecoder-storage

### MCP Client

- **Purpose**: Client for communicating with MCP servers
- **Responsibilities**:
  - Server connection management with reconnection logic
  - Protocol message handling and marshaling (Requirement 1.2, 1.3)
  - Tool discovery from servers (Requirement 1.1)
  - Tool execution with timeout handling (Requirement 1.2)
  - Server health checking and availability detection
  - Error handling for server unavailability (Requirement 1.4)
- **Dependencies**: None (core)

### Tool Registry

- **Purpose**: Maintain registry of all available tools with metadata
- **Responsibilities**:
  - Store tool metadata (description, parameters, return type, category)
  - Manage tool permissions (allow/ask/deny with wildcard support)
  - Provide tool discovery and querying
  - Handle tool routing and organization
  - Support per-agent permission overrides
  - Persist registry across sessions
  - Detect and handle naming conflicts across servers
- **Dependencies**: ricecoder-storage

### MCP Configuration Loader

- **Purpose**: Load and manage MCP server and custom tool configurations
- **Responsibilities**:
  - Parse MCP server definitions (YAML/JSON) using ricecoder-storage (Requirement 1.1)
  - Parse custom tool definitions (JSON/Markdown) using ricecoder-storage (Requirement 2.4, 2.5)
  - Parse permission configurations (YAML/JSON) using ricecoder-storage (Requirement 3.1-3.5)
  - Validate configurations against schema
  - Manage server lifecycle (startup, shutdown, health checks)
  - Handle configuration hot-reload using ricecoder-storage file watching
  - Support multiple configuration sources (project, user, defaults) via ricecoder-storage
- **Dependencies**: ricecoder-storage, ricecoder-files

### Permission Manager

- **Purpose**: Enforce tool access control
- **Responsibilities**:
  - Check permissions before tool execution (Requirement 3.1, 3.2, 3.3)
  - Support permission levels: allow (execute), ask (prompt), deny (reject)
  - Support wildcard patterns for permission rules (Requirement 3.4)
  - Handle per-agent permission overrides (Requirement 3.5)
  - Log permission decisions
- **Dependencies**: ricecoder-storage

### Tool Marshaler

- **Purpose**: Convert tool inputs/outputs between formats
- **Responsibilities**:
  - Marshal tool inputs from agent format to MCP format (Requirement 1.2)
  - Unmarshal tool outputs from MCP format to agent format (Requirement 1.3)
  - Validate parameters before marshaling (Requirement 5.4)
  - Validate outputs after unmarshaling (Requirement 5.5)
  - Support type conversion for various data types
- **Dependencies**: None (core)

### Custom Tool Executor

- **Purpose**: Execute custom tools defined in configuration
- **Responsibilities**:
  - Register custom tools from configuration (Requirement 2.1)
  - Execute custom tools with parameter validation (Requirement 2.2, 5.4)
  - Handle custom tool errors (Requirement 2.3, 5.1)
  - Support custom tool output validation (Requirement 5.5)
- **Dependencies**: ricecoder-storage

---

## Data Models

### Tool Definition

```rust
pub struct Tool {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub parameters: Vec<Parameter>,
    pub return_type: String,
    pub source: ToolSource,  // Built-in, Custom, MCP
    pub server_id: Option<String>,  // MCP server ID if from MCP
}

pub struct Parameter {
    pub name: String,
    pub type_: String,
    pub description: String,
    pub required: bool,
    pub default: Option<String>,
}

pub enum ToolSource {
    BuiltIn,
    Custom,
    Mcp(String),  // MCP server name
}
```

### MCP Server Configuration

```rust
pub struct MCPServerConfig {
    pub id: String,
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub timeout_ms: u64,
    pub auto_reconnect: bool,
    pub max_retries: u32,
}
```

### Custom Tool Configuration

```rust
pub struct CustomToolConfig {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub parameters: Vec<ParameterConfig>,
    pub return_type: String,
    pub handler: String,  // Function name or script path
}

pub struct ParameterConfig {
    pub name: String,
    pub type_: String,
    pub description: String,
    pub required: bool,
    pub default: Option<serde_json::Value>,
}
```

### Tool Execution Request

```rust
pub struct ToolExecutionRequest {
    pub tool_id: String,
    pub parameters: HashMap<String, serde_json::Value>,
    pub timeout_ms: Option<u64>,
    pub agent_id: Option<String>,  // For per-agent permissions
}

pub struct ToolExecutionResult {
    pub success: bool,
    pub output: serde_json::Value,
    pub error: Option<String>,
    pub duration_ms: u64,
}
```

### Permission Configuration

```rust
pub struct PermissionRule {
    pub pattern: String,  // Tool ID pattern (supports wildcards)
    pub level: PermissionLevel,
    pub agent_id: Option<String>,  // None = global, Some = per-agent
}

pub enum PermissionLevel {
    Allow,  // Execute without asking
    Ask,    // Prompt user before execution
    Deny,   // Reject execution
}
```

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Tool Registration Consistency

*For any* MCP server, when tools are registered, the tool registry SHALL contain all registered tools with correct metadata and no duplicates.
**Validates: Requirements 1.1, 4.1**

### Property 2: Permission Enforcement

*For any* tool execution request, if the tool permission is "deny", the system SHALL reject the request without executing the tool, regardless of agent or context.
**Validates: Requirements 3.1, 3.3, 5.1**

### Property 3: Error Isolation

*For any* tool execution failure, the system SHALL handle the error gracefully without affecting other tools, servers, or the agent.
**Validates: Requirements 5.1, 5.2, 5.3**

### Property 4: Tool Discovery Completeness

*For any* configured MCP server, the tool discovery process SHALL return all available tools from that server with complete metadata.
**Validates: Requirements 1.1, 4.1, 4.2**

### Property 5: Custom Tool Registration

*For any* custom tool defined in configuration (JSON or Markdown), the system SHALL register it with the agent system and make it available for execution.
**Validates: Requirements 2.1, 2.4, 2.5**

### Property 6: Permission Wildcard Matching

*For any* tool ID and permission rule with wildcard pattern, the system SHALL correctly match the tool against the pattern and apply the appropriate permission level.
**Validates: Requirements 3.4**

### Property 7: Per-Agent Permission Override

*For any* tool execution with both global and per-agent permissions defined, the system SHALL use the per-agent permission level instead of the global level.
**Validates: Requirements 3.5**

---

## Error Handling and Recovery

### Tool Execution Errors (Requirement 5.1, 5.4, 5.5)

- Catch tool execution exceptions with specific error types
- Log error with full context (tool ID, parameters, stack trace)
- Return error to agent with user-friendly message
- Validate tool parameters before execution and report validation errors
- Validate tool output before returning to agent and report validation errors
- Timeout handling: interrupt execution and report timeout with duration
- Prevent tool execution failures from affecting other tools or the agent

### MCP Server Errors (Requirement 1.4, 5.2)

- Detect server disconnection and unavailability
- Attempt reconnection with exponential backoff (max retries configurable)
- Report persistent failures to user with clear error messages
- Fallback to cached tool metadata when available
- Health checking: periodic availability detection
- Graceful degradation: continue with available servers
- Support multiple MCP servers with isolation (failure in one doesn't affect others)

### Configuration Errors (Requirement 2.4, 2.5)

- Validate configuration on load against schema
- Report validation errors with clear messages and line numbers
- Prevent invalid configurations from loading
- Support configuration hot-reload with validation
- Support multiple configuration sources with clear precedence
- Validate MCP server configurations (YAML/JSON)
- Validate custom tool configurations (JSON/Markdown)
- Validate permission configurations (YAML/JSON)

### Permission Errors (Requirement 3.1, 3.2, 3.3)

- Check permissions before execution (enforce allow/ask/deny)
- Prompt user if permission is "ask" (interactive mode)
- Log permission denials with context
- Support permission override with justification
- Prevent unauthorized tool execution
- Support wildcard pattern matching for permission rules
- Support per-agent permission overrides

### Naming Conflict Resolution (Requirement 1.5)

- Detect naming conflicts across multiple MCP servers
- Report conflicts with clear error messages
- Support namespace prefixing (e.g., `server-name:tool-name`)
- Prevent ambiguous tool references

### Performance Targets

- Tool execution: < 5 seconds (configurable timeout)
- Tool discovery: < 1 second
- MCP server connection: < 2 seconds
- Permission check: < 100ms
- Configuration hot-reload: < 500ms

---

## Configuration Formats

Configuration management is handled by **ricecoder-storage** and **ricecoder-files** crates, which provide:

- YAML/JSON parsing and validation (via serde_yaml, serde_json)
- Markdown parsing with YAML frontmatter (via pulldown-cmark)
- Configuration loading from multiple sources
- Hot-reload support via file watching (via notify crate)
- Configuration precedence handling (project → user → defaults)

### MCP Server Configuration (YAML/JSON)

**File**: `.ricecoder/mcp-servers.yaml` or `.ricecoder/mcp-servers.json`

Loaded and managed by ricecoder-storage. Example:

```yaml
servers:
  - id: database-server
    name: Database Tools
    command: uvx
    args:
      - database-mcp-server@latest
    env:
      DB_URL: postgresql://localhost/mydb
    timeout_ms: 5000
    auto_reconnect: true
    max_retries: 3

  - id: api-server
    name: API Tools
    command: node
    args:
      - ./api-server.js
    timeout_ms: 5000
    auto_reconnect: true
    max_retries: 3
```

### Custom Tool Configuration (JSON/Markdown)

**JSON Format** - File: `.ricecoder/custom-tools.json`

Loaded and managed by ricecoder-storage. Example:

```json
{
  "tools": [
    {
      "id": "calculate-sum",
      "name": "Calculate Sum",
      "description": "Add two numbers together",
      "category": "math",
      "parameters": [
        {
          "name": "a",
          "type": "number",
          "description": "First number",
          "required": true
        },
        {
          "name": "b",
          "type": "number",
          "description": "Second number",
          "required": true
        }
      ],
      "return_type": "number",
      "handler": "math::sum"
    }
  ]
}
```

**Markdown Format** - File: `.ricecoder/custom-tools.md`

Parsed by ricecoder-storage with Markdown parser (pulldown-cmark). Example:

```markdown
# Custom Tools

## Calculate Sum

- **ID**: calculate-sum
- **Category**: math
- **Description**: Add two numbers together

### Parameters

- **a** (number, required): First number
- **b** (number, required): Second number

### Returns

number
```

### Permission Configuration (YAML/JSON)

**File**: `.ricecoder/permissions.yaml` or `.ricecoder/permissions.json`

Loaded and managed by ricecoder-storage. Example:

```yaml
permissions:
  # Global permissions
  - pattern: "database-*"
    level: allow
  
  - pattern: "api-*"
    level: ask
  
  - pattern: "dangerous-*"
    level: deny
  
  # Per-agent permissions
  - pattern: "code-analysis-*"
    level: allow
    agent_id: code-analyzer
  
  - pattern: "file-write-*"
    level: ask
    agent_id: code-generator
```

### Configuration Loading Precedence

Handled by ricecoder-storage:

1. Project-level: `.ricecoder/mcp-servers.yaml`, `.ricecoder/custom-tools.json`, `.ricecoder/permissions.yaml`
2. User-level: `~/.ricecoder/mcp-servers.yaml`, `~/.ricecoder/custom-tools.json`, `~/.ricecoder/permissions.yaml`
3. Built-in defaults: Minimal default configuration

Later configurations override earlier ones.

---

## Testing Strategy

### Unit Testing

- Test tool registration and discovery from MCP servers
- Test custom tool registration from JSON and Markdown configurations
- Test permission checking with all permission levels (allow/ask/deny)
- Test wildcard pattern matching for permissions
- Test per-agent permission overrides
- Test error handling for all error types (tool execution, server, configuration, parameter, output)
- Test configuration parsing (YAML/JSON for MCP servers and permissions, JSON/Markdown for custom tools)
- Test tool metadata validation
- Test parameter validation before execution
- Test output validation after execution
- Test MCP server connection and reconnection logic
- Test tool marshaling (input/output conversion)
- Test naming conflict detection across multiple servers

### Property-Based Testing

- **Property 1**: Tool registration consistency across multiple servers
- **Property 2**: Permission enforcement for all permission levels
- **Property 3**: Error isolation for various failure scenarios
- **Property 4**: Tool discovery completeness for different server types
- **Property 5**: Custom tool registration from configuration
- **Property 6**: Permission wildcard matching accuracy
- **Property 7**: Per-agent permission override precedence

### Integration Testing

- Test MCP server integration and full lifecycle (startup, discovery, execution, shutdown)
- Test tool execution end-to-end with real MCP servers
- Test permission system integration with agent system
- Test error recovery and reconnection logic with exponential backoff
- Test configuration hot-reload without restart
- Test per-agent permission overrides in multi-agent scenarios
- Test tool organization by category and server
- Test naming conflict resolution across multiple servers
- Test custom tool execution with parameter validation
- Test tool marshaling with various data types

### Performance Testing

- Verify tool execution completes in < 5 seconds
- Verify tool discovery completes in < 1 second
- Verify MCP server connection establishes in < 2 seconds
- Verify permission checks complete in < 100ms
- Verify configuration hot-reload completes in < 500ms

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-mcp/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Permissions System**: `.kiro/specs/ricecoder-permissions/design.md`
- **Main Design**: `.kiro/specs/ricecoder/design.md`
