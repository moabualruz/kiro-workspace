# MCP Server Implementation Research

## Design Sections Reviewed

- **Design Section 3 (AI and Automation Interaction Model)**: Communication protocol between AI and Automation components
- **Design Section 5 (Human Experience Model)**: MCP user experience for structured requests/responses
- **Design Section 10 (Security Model)**: Sandbox boundaries and security enforcement for MCP operations

## Requirements Reviewed

- **Requirement 21 (Automation Tool Multiple Execution Interfaces)**: MCP must provide programmatic interface for automation execution
- **Requirement 45 (AI and Automation Output Format)**: MCP must produce standardized output formats following schema
- **Requirement 64 (CLI Command Specification)**: MCP must provide well-defined commands with standardized error/exit codes
- **Requirement 70 (Research-First Implementation)**: All implementation must be grounded in design and requirements

## MCP Architecture Overview

### Core Concepts

**MCP (Model Context Protocol)** is an open-source standard for connecting AI applications to external systems. It provides a standardized way for LLMs to connect with data sources, tools, and workflows.

### Participants

- **MCP Host**: The AI application (e.g., Claude Desktop, Kiro IDE) that coordinates connections
- **MCP Client**: Component that maintains connection to MCP server and obtains context
- **MCP Server**: Program that provides context to MCP clients (our implementation)

### Two-Layer Architecture

**Data Layer** (JSON-RPC 2.0 based):

- Lifecycle management: Connection initialization, capability negotiation, termination
- Server features: Tools, resources, prompts
- Client features: Sampling, elicitation, logging
- Notifications: Real-time updates

**Transport Layer**:

- Stdio transport: Standard input/output for local processes
- Streamable HTTP transport: HTTP POST with optional Server-Sent Events for remote servers

### Core Primitives (What Servers Expose)

1. **Tools**: Executable functions AI can invoke (e.g., file operations, API calls)
   - Discovery: `tools/list`
   - Execution: `tools/call`

2. **Resources**: Data sources providing context (e.g., file contents, database records)
   - Discovery: `resources/list`
   - Retrieval: `resources/read`

3. **Prompts**: Reusable templates for LLM interactions
   - Discovery: `prompts/list`
   - Retrieval: `prompts/get`

### Client Primitives (What Servers Can Request)

1. **Sampling**: Request LLM completions from client's AI application
2. **Elicitation**: Request additional information from users
3. **Logging**: Send log messages to clients

## Best Practices for MCP Server Implementation

### 1. Request Handling Pattern

```
Client Request → Validate Input → Execute Operation → Format Response → Send Response
```

- Validate all input parameters against schema
- Handle errors gracefully with standardized error format
- Return structured JSON responses

### 2. Response Formatting

All responses must follow standardized schema:

```json
{
  "result": { /* operation result */ },
  "error": null  // or error object if failed
}
```

### 3. Error Handling

- Use standardized error codes (e.g., -32600 for invalid request)
- Include descriptive error messages
- Log errors for debugging
- Never expose internal implementation details

### 4. Tool Definition Schema

Each tool must define:

- `name`: Unique identifier
- `description`: Human-readable description
- `input_schema`: JSON Schema for parameters
- `output_schema`: JSON Schema for results (optional)

### 5. Lifecycle Management

MCP servers must handle:

1. **Initialization**: Exchange capabilities with client
2. **Tool Discovery**: Respond to `tools/list` requests
3. **Tool Execution**: Handle `tools/call` requests
4. **Notifications**: Send updates when tools change
5. **Termination**: Clean shutdown

### 6. Transport Considerations

**Stdio Transport** (Current Implementation):

- Optimal for local processes
- No network overhead
- Direct process communication
- Best for CLI tools

**HTTP Transport** (Future):

- Enables remote servers
- Requires authentication (bearer tokens, API keys)
- Supports Server-Sent Events for streaming
- Better for cloud deployments

## Current Implementation Status

The existing MCP server implementation in `automation/src/mcp/` provides:

✅ **Completed**:

- HTTP server with Axum framework
- Tool listing endpoint (`/tools/list`)
- Tool execution endpoint (`/tools/call`)
- 8 tools: scaffold, generate, test, lint, validate_schemas, discover_projects, list_boilerplates, list_templates
- Basic error handling
- CORS support

⚠️ **Needs Enhancement**:

- Stdio transport support (for local MCP integration)
- Standardized error codes and messages
- Input validation against schemas
- Response schema validation
- Lifecycle management (initialization handshake)
- Notifications for tool changes
- Comprehensive error recovery

## Recommended Enhancements for Task 48

### 1. Standardized Error Handling

Implement JSON-RPC 2.0 error codes:

- `-32700`: Parse error
- `-32600`: Invalid request
- `-32601`: Method not found
- `-32602`: Invalid params
- `-32603`: Internal error
- `-32000` to `-32099`: Server error (reserved)

### 2. Request Validation

- Validate all parameters against tool input schemas
- Return `-32602` (Invalid params) for validation failures
- Provide clear error messages

### 3. Response Formatting

Standardize all responses to JSON-RPC 2.0 format:

```json
{
  "jsonrpc": "2.0",
  "result": { /* result */ },
  "id": "request-id"
}
```

Or for errors:

```json
{
  "jsonrpc": "2.0",
  "error": {
    "code": -32602,
    "message": "Invalid params",
    "data": { /* additional context */ }
  },
  "id": "request-id"
}
```

### 4. Lifecycle Management

Implement initialization handshake:

- Client sends `initialize` request with capabilities
- Server responds with its capabilities
- Both sides negotiate supported features

### 5. Tool Discovery Enhancement

Make tool discovery dynamic:

- Scan available commands at runtime
- Include version information
- Include compatibility information
- Support filtering by category

### 6. Stdio Transport Support

Add support for stdio-based communication:

- Read JSON-RPC messages from stdin
- Write responses to stdout
- Handle message framing
- Support for long-running operations

## Implementation Approach

### Phase 1: Enhance HTTP Server (Task 48)

1. Implement JSON-RPC 2.0 compliance
2. Add standardized error handling
3. Implement request validation
4. Add response schema validation
5. Implement lifecycle management

### Phase 2: Add Stdio Transport (Future)

1. Implement stdio message reader
2. Implement message framing
3. Add process lifecycle management
4. Support for streaming responses

### Phase 3: Tool Definitions (Task 49)

1. Define schemas for all tools
2. Implement parameter validation
3. Implement response validation
4. Add tool metadata

## Sources

- Model Context Protocol Official Documentation: <https://modelcontextprotocol.io/docs/learn/architecture>
- MCP Specification: JSON-RPC 2.0 based protocol
- Production MCP Patterns: Enterprise-ready implementation strategies
- MCP Best Practices: Professional guidelines for MCP servers

## Key Insights

1. **JSON-RPC 2.0 is Core**: All MCP communication uses JSON-RPC 2.0 format
2. **Standardization Matters**: Consistent error codes and response formats are essential
3. **Validation is Critical**: Input validation prevents errors and improves security
4. **Transport Abstraction**: Same protocol works over stdio or HTTP
5. **Dynamic Discovery**: Tools can be discovered at runtime, enabling flexibility
6. **Error Recovery**: Comprehensive error handling improves reliability

## Implementation Considerations

- Current HTTP implementation is good foundation
- Need to add JSON-RPC 2.0 compliance layer
- Error handling needs standardization
- Request validation is missing
- Lifecycle management not implemented
- Stdio transport would enable local MCP integration with Kiro IDE

## Next Steps

1. Implement JSON-RPC 2.0 wrapper for HTTP server
2. Add standardized error handling
3. Implement request validation
4. Add response schema validation
5. Implement lifecycle management
6. Consider stdio transport for future phases
