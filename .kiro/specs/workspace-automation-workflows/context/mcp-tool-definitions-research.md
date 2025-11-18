# MCP Tool Definitions Research

## Design Sections Reviewed

- **Design Section 3 (AI and Automation Interaction Model)**: Communication protocol between AI and Automation components, tool execution patterns
- **Design Section 5 (Human Experience Model)**: MCP user experience for structured requests/responses, tool discovery
- **Design Section 10 (Security Model)**: Sandbox boundaries and security enforcement for MCP operations, parameter validation

## Requirements Reviewed

- **Requirement 21 (Automation Tool Multiple Execution Interfaces)**: MCP must provide programmatic interface for automation execution with identical results across interfaces
- **Requirement 45 (AI and Automation Output Format)**: MCP must produce outputs following standard schema with standardized error format
- **Requirement 64 (CLI Command Specification)**: MCP must provide well-defined commands with standardized error codes and exit codes
- **Requirement 70 (Research-First Implementation)**: All implementation must be grounded in design and requirements

## Current Implementation Status

### Existing MCP Server (automation/src/mcp/server.rs)

✅ **Completed**:

- HTTP server with Axum framework
- JSON-RPC 2.0 compliance layer
- Tool listing endpoint (`/tools/list`)
- Tool execution endpoint (`/tools/call`)
- 8 tools: scaffold, generate, test, lint, validate_schemas, discover_projects, list_boilerplates, list_templates
- Standardized error codes (-32700, -32600, -32601, -32602, -32603)
- CORS support
- Lifecycle management (initialize method)

✅ **Tool Definitions Partially Implemented**:

- Basic tool metadata (name, description, input_schema)
- Input schema for all 8 tools
- Parameter extraction and validation

⚠️ **Needs Enhancement**:

- Response schema definitions for all tools
- Comprehensive parameter validation against schemas
- Response validation before returning to client
- Error handling with detailed error context
- Tool metadata enrichment (version, compatibility, category)

### Existing Tools Module (automation/src/mcp/tools.rs)

✅ **Completed**:

- Tool execution dispatcher
- Parameter extraction from JSON
- Basic parameter validation (required fields)
- Tool-specific implementations

⚠️ **Needs Enhancement**:

- Structured parameter validation using JSON Schema
- Response schema validation
- Detailed error messages with validation context
- Tool metadata registry

## Best Practices for MCP Tool Definitions

### 1. Tool Definition Schema

Each tool must define:

```json
{
  "name": "unique-identifier",
  "description": "Human-readable description",
  "input_schema": {
    "type": "object",
    "properties": { /* parameter definitions */ },
    "required": [ /* required parameters */ ]
  },
  "output_schema": {
    "type": "object",
    "properties": { /* response field definitions */ }
  }
}
```

### 2. Parameter Validation Strategy

- Validate all parameters against input_schema
- Return `-32602` (Invalid params) for validation failures
- Provide clear error messages with field names and expected types
- Support optional parameters with defaults

### 3. Response Schema Validation

- Define output_schema for each tool
- Validate response before returning to client
- Ensure all required fields are present
- Ensure field types match schema

### 4. Error Handling Pattern

```
Input Validation → Tool Execution → Response Validation → Return Result
```

- Validate input parameters first
- Execute tool with validated parameters
- Validate response against output_schema
- Return standardized error format on any failure

### 5. Tool Metadata Enrichment

Each tool should include:

- `name`: Unique identifier (kebab-case)
- `description`: Clear, concise description
- `category`: Tool category (e.g., "project", "generation", "validation")
- `version`: Tool version (semantic versioning)
- `input_schema`: JSON Schema for parameters
- `output_schema`: JSON Schema for response
- `examples`: Usage examples

### 6. Standardized Response Format

All tool responses should follow:

```json
{
  "success": true|false,
  "data": { /* tool-specific data */ },
  "message": "Human-readable message",
  "timestamp": "ISO8601 timestamp",
  "execution_time_ms": 123
}
```

### 7. Error Response Format

```json
{
  "success": false,
  "error": {
    "code": "error-code",
    "message": "Human-readable message",
    "details": { /* additional context */ }
  },
  "timestamp": "ISO8601 timestamp"
}
```

## Tool Definitions for AutoHelper

### 1. discover_projects

**Purpose**: Discover all projects in the workspace

**Input Schema**:

```json
{
  "type": "object",
  "properties": {
    "filter": {
      "type": "string",
      "description": "Filter projects by name pattern"
    }
  }
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "projects": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "name": { "type": "string" },
          "path": { "type": "string" },
          "type": { "type": "string" }
        }
      }
    },
    "count": { "type": "integer" }
  }
}
```

### 2. list_boilerplates

**Purpose**: List all available boilerplates

**Input Schema**:

```json
{
  "type": "object",
  "properties": {}
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "boilerplates": {
      "type": "array",
      "items": { "type": "string" }
    },
    "count": { "type": "integer" }
  }
}
```

### 3. list_templates

**Purpose**: List all available templates

**Input Schema**:

```json
{
  "type": "object",
  "properties": {
    "category": {
      "type": "string",
      "description": "Filter by category"
    }
  }
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "templates": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "category": { "type": "string" },
          "name": { "type": "string" },
          "full_name": { "type": "string" },
          "languages": { "type": "array", "items": { "type": "string" } }
        }
      }
    },
    "count": { "type": "integer" }
  }
}
```

### 4. scaffold

**Purpose**: Scaffold a new project from a boilerplate

**Input Schema**:

```json
{
  "type": "object",
  "properties": {
    "name": {
      "type": "string",
      "description": "Project name (kebab-case recommended)"
    },
    "technology": {
      "type": "string",
      "description": "Technology/boilerplate to use"
    },
    "location": {
      "type": "string",
      "description": "Target location relative to workspace root"
    },
    "skip_deps": {
      "type": "boolean",
      "description": "Skip dependency installation",
      "default": false
    },
    "skip_tests": {
      "type": "boolean",
      "description": "Skip initial tests",
      "default": false
    }
  },
  "required": ["name", "technology"]
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "success": { "type": "boolean" },
    "message": { "type": "string" },
    "project_path": { "type": "string" }
  }
}
```

### 5. generate

**Purpose**: Generate code from a template

**Input Schema**:

```json
{
  "type": "object",
  "properties": {
    "template": {
      "type": "string",
      "description": "Template type (e.g., 'domain/entity')"
    },
    "language": {
      "type": "string",
      "description": "Target language"
    },
    "name": {
      "type": "string",
      "description": "Name for the generated code"
    },
    "output": {
      "type": "string",
      "description": "Output file path"
    }
  },
  "required": ["template", "language", "name"]
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "success": { "type": "boolean" },
    "message": { "type": "string" },
    "generated_files": { "type": "array", "items": { "type": "string" } }
  }
}
```

### 6. test

**Purpose**: Run tests across all projects

**Input Schema**:

```json
{
  "type": "object",
  "properties": {
    "filter": {
      "type": "string",
      "description": "Filter projects by name"
    },
    "verbose": {
      "type": "boolean",
      "description": "Show verbose output",
      "default": false
    },
    "stop_on_failure": {
      "type": "boolean",
      "description": "Stop on first failure",
      "default": false
    }
  }
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "success": { "type": "boolean" },
    "message": { "type": "string" },
    "tests_run": { "type": "integer" },
    "tests_passed": { "type": "integer" },
    "tests_failed": { "type": "integer" }
  }
}
```

### 7. lint

**Purpose**: Run linters across all projects

**Input Schema**:

```json
{
  "type": "object",
  "properties": {
    "filter": {
      "type": "string",
      "description": "Filter projects by name"
    },
    "fix": {
      "type": "boolean",
      "description": "Enable auto-fix mode",
      "default": false
    },
    "verbose": {
      "type": "boolean",
      "description": "Show verbose output",
      "default": false
    },
    "stop_on_failure": {
      "type": "boolean",
      "description": "Stop on first failure",
      "default": false
    }
  }
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "success": { "type": "boolean" },
    "message": { "type": "string" },
    "issues_found": { "type": "integer" },
    "issues_fixed": { "type": "integer" }
  }
}
```

### 8. validate_schemas

**Purpose**: Validate shared schemas

**Input Schema**:

```json
{
  "type": "object",
  "properties": {
    "path": {
      "type": "string",
      "description": "Path to schemas (default: shared/)"
    },
    "check_breaking": {
      "type": "boolean",
      "description": "Check for breaking changes",
      "default": false
    },
    "generate_sdk": {
      "type": "boolean",
      "description": "Generate SDK from schemas",
      "default": false
    },
    "verbose": {
      "type": "boolean",
      "description": "Show verbose output",
      "default": false
    }
  }
}
```

**Output Schema**:

```json
{
  "type": "object",
  "properties": {
    "success": { "type": "boolean" },
    "message": { "type": "string" },
    "schemas_validated": { "type": "integer" },
    "breaking_changes": { "type": "array", "items": { "type": "string" } }
  }
}
```

## Implementation Strategy

### Phase 1: Tool Definition Registry

1. Create a new module `automation/src/mcp/tool_definitions.rs`
2. Define a `ToolDefinition` struct with all metadata
3. Create a registry of all tool definitions
4. Implement schema validation using `jsonschema` crate

### Phase 2: Parameter Validation

1. Implement parameter validation against input_schema
2. Return detailed error messages for validation failures
3. Support optional parameters with defaults
4. Validate parameter types and constraints

### Phase 3: Response Validation

1. Implement response validation against output_schema
2. Ensure all required fields are present
3. Validate field types match schema
4. Return validation errors with context

### Phase 4: Error Handling Enhancement

1. Standardize error response format
2. Include validation context in error messages
3. Provide suggestions for fixing errors
4. Log errors for debugging

## Sources

- Model Context Protocol Official Documentation: <https://modelcontextprotocol.io/docs/learn/architecture>
- JSON Schema Specification: <https://json-schema.org/>
- Rust jsonschema crate: <https://docs.rs/jsonschema/>
- MCP Best Practices: Professional guidelines for MCP servers

## Key Insights

1. **Schema-Driven Validation**: Use JSON Schema for both input and output validation
2. **Standardized Errors**: Consistent error codes and messages improve reliability
3. **Tool Metadata**: Rich metadata enables better tool discovery and documentation
4. **Response Validation**: Validating responses ensures consistency and catches bugs early
5. **Error Context**: Detailed error messages help users understand what went wrong

## Implementation Considerations

- Current HTTP implementation provides good foundation
- Need to add schema validation layer
- Parameter validation is partially implemented
- Response validation is missing
- Tool metadata needs enrichment
- Error handling needs standardization

## Next Steps

1. Create tool definitions registry with schemas
2. Implement parameter validation
3. Implement response validation
4. Enhance error handling
5. Add tool metadata enrichment
6. Update server to use new definitions
