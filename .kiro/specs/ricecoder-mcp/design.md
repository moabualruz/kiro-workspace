# MCP Integration - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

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

MCP Integration provides a standardized protocol for extending RiceCoder with custom tools and services. This design implements the Model Context Protocol to enable seamless integration of external capabilities.

**Inspired by**: OpenCode's MCP support (https://opencode.ai/docs/tools/)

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
  - Tool registration and discovery
  - Tool routing and invocation
  - Permission checking
  - Error handling
- **Dependencies**: ricecoder-permissions, ricecoder-agents

### MCP Client
- **Purpose**: Client for communicating with MCP servers
- **Responsibilities**:
  - Server connection management
  - Protocol message handling
  - Tool discovery from servers
  - Tool execution marshaling
- **Dependencies**: None (core)

### Tool Registry
- **Purpose**: Maintain registry of all available tools
- **Responsibilities**:
  - Store tool metadata
  - Manage tool permissions
  - Provide tool discovery
  - Handle tool routing
- **Dependencies**: ricecoder-storage

### MCP Configuration
- **Purpose**: Load and manage MCP server configurations
- **Responsibilities**:
  - Parse MCP server definitions
  - Validate configurations
  - Manage server lifecycle
  - Handle configuration updates
- **Dependencies**: ricecoder-storage, ricecoder-specs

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
}

pub struct Parameter {
    pub name: String,
    pub type_: String,
    pub description: String,
    pub required: bool,
    pub default: Option<String>,
}
```

### MCP Server Configuration
```rust
pub struct MCPServerConfig {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub timeout: Duration,
    pub auto_reconnect: bool,
}
```

### Tool Execution Request
```rust
pub struct ToolExecutionRequest {
    pub tool_id: String,
    pub parameters: HashMap<String, Value>,
    pub timeout: Option<Duration>,
}

pub struct ToolExecutionResult {
    pub success: bool,
    pub output: Value,
    pub error: Option<String>,
    pub duration: Duration,
}
```

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Tool Registration Consistency
*For any* MCP server, when tools are registered, the tool registry SHALL contain all registered tools with correct metadata.
**Validates: Requirements 1.1, 4.1**

### Property 2: Permission Enforcement
*For any* tool execution request, if the tool permission is "deny", the system SHALL reject the request without executing the tool.
**Validates: Requirements 3.3, 5.1**

### Property 3: Error Isolation
*For any* tool execution failure, the system SHALL handle the error gracefully without affecting other tools or the agent.
**Validates: Requirements 5.1, 5.2**

### Property 4: Tool Discovery Completeness
*For any* configured MCP server, the tool discovery process SHALL return all available tools from that server.
**Validates: Requirements 1.1, 4.1**

---

## Error Handling

### Tool Execution Errors
- Catch tool execution exceptions
- Log error with context
- Return error to agent
- Attempt recovery if applicable

### MCP Server Errors
- Detect server disconnection
- Attempt reconnection with backoff
- Report persistent failures
- Fallback to cached tool metadata

### Configuration Errors
- Validate configuration on load
- Report validation errors clearly
- Prevent invalid configurations from loading
- Support configuration hot-reload

### Permission Errors
- Check permissions before execution
- Prompt user if permission is "ask"
- Log permission denials
- Support permission override with justification

---

## Testing Strategy

### Unit Testing
- Test tool registration and discovery
- Test permission checking
- Test error handling
- Test configuration parsing
- Test tool metadata validation

### Property-Based Testing
- **Property 1**: Tool registration consistency across multiple servers
- **Property 2**: Permission enforcement for all permission levels
- **Property 3**: Error isolation for various failure scenarios
- **Property 4**: Tool discovery completeness for different server types

### Integration Testing
- Test MCP server integration
- Test tool execution end-to-end
- Test permission system integration
- Test error recovery

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-mcp/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Permissions System**: `.kiro/specs/ricecoder-permissions/design.md`
- **Main Design**: `.kiro/specs/ricecoder/design.md`

