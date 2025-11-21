# MCP (Model Context Protocol) Support

The Workspace Tools CLI includes built-in MCP server capability, allowing AI assistants to programmatically access all automation functions.

## What is MCP?

Model Context Protocol (MCP) is a standard for exposing tools and capabilities to AI assistants. By running the workspace tools as an MCP server, AI assistants like Claude, GPT, or Kiro can directly invoke automation commands.

## Starting the MCP Server

```bash
# Start with default settings (localhost:3000)
wst mcp

# Custom port
wst mcp --port 8080

# Custom host and port
wst mcp --host 0.0.0.0 --port 3000
```

The server will start and display available tools:

```
=================================================
MCP Server
=================================================

Starting MCP server on 127.0.0.1:3000
Available tools:
  - scaffold: Scaffold a new project from boilerplate
  - generate: Generate code from template
  - test: Run tests across projects
  - lint: Run linters across projects
  - validate_schemas: Validate shared schemas
  - discover_projects: Discover all projects in workspace
  - list_boilerplates: List available boilerplates
  - list_templates: List available templates

✓ MCP server listening on http://127.0.0.1:3000
Press Ctrl+C to stop
```

## MCP Configuration

### Kiro IDE

Add to `.kiro/settings/mcp.json`:

```json
{
  "mcpServers": {
    "workspace-tools": {
      "command": "wst",
      "args": ["mcp", "--port", "3000"],
      "env": {},
      "disabled": false,
      "autoApprove": [
        "discover_projects",
        "list_boilerplates",
        "list_templates"
      ]
    }
  }
}
```

### Other AI Assistants

For AI assistants that support MCP, configure them to connect to:

- **URL**: `http://localhost:3000`
- **Protocol**: HTTP/JSON

## Available Tools

### Core Commands

#### scaffold

Scaffold a new project from a boilerplate.

**Parameters:**

- `name` (string, required): Project name
- `technology` (string, required): Technology/boilerplate to use
- `location` (string, optional): Target location
- `skip_deps` (boolean, optional): Skip dependency installation
- `skip_tests` (boolean, optional): Skip initial tests

**Example:**

```json
{
  "method": "scaffold",
  "params": {
    "name": "my-api",
    "technology": "typescript-nestjs",
    "location": "projects/my-api"
  }
}
```

#### generate

Generate code from a template.

**Parameters:**

- `template` (string, required): Template type (e.g., "domain/entity")
- `language` (string, required): Target language
- `name` (string, required): Name for generated code
- `output` (string, optional): Output file path

**Example:**

```json
{
  "method": "generate",
  "params": {
    "template": "domain/entity",
    "language": "TypeScript",
    "name": "User",
    "output": "projects/my-api/src/domain/entities/user.entity.ts"
  }
}
```

#### test

Run tests across all projects.

**Parameters:**

- `filter` (string, optional): Filter projects by name
- `verbose` (boolean, optional): Show verbose output
- `stop_on_failure` (boolean, optional): Stop on first failure

**Example:**

```json
{
  "method": "test",
  "params": {
    "filter": "my-api",
    "verbose": false
  }
}
```

#### lint

Run linters across all projects.

**Parameters:**

- `filter` (string, optional): Filter projects by name
- `fix` (boolean, optional): Enable auto-fix mode
- `verbose` (boolean, optional): Show verbose output
- `stop_on_failure` (boolean, optional): Stop on first failure

**Example:**

```json
{
  "method": "lint",
  "params": {
    "filter": "my-api",
    "fix": true
  }
}
```

#### validate_schemas

Validate shared schemas.

**Parameters:**

- `path` (string, optional): Path to schemas
- `check_breaking` (boolean, optional): Check for breaking changes
- `generate_sdk` (boolean, optional): Generate SDK from schemas
- `verbose` (boolean, optional): Show verbose output

**Example:**

```json
{
  "method": "validate_schemas",
  "params": {
    "path": "shared/product-1/schemas"
  }
}
```

### Utility Tools

#### discover_projects

Discover all projects in the workspace.

**Parameters:**

- `filter` (string, optional): Filter projects by name

**Example:**

```json
{
  "method": "discover_projects",
  "params": {
    "filter": "api"
  }
}
```

**Response:**

```json
{
  "projects": [
    {
      "name": "my-api",
      "path": "projects/my-api",
      "type": "Node.js"
    }
  ],
  "count": 1
}
```

#### list_boilerplates

List all available boilerplates.

**Parameters:** None

**Example:**

```json
{
  "method": "list_boilerplates",
  "params": {}
}
```

**Response:**

```json
{
  "boilerplates": [
    "typescript-nestjs",
    "rust-axum",
    "go-gin",
    "python-fastapi"
  ],
  "count": 4
}
```

#### list_templates

List all available templates.

**Parameters:**

- `category` (string, optional): Filter by category

**Example:**

```json
{
  "method": "list_templates",
  "params": {
    "category": "domain"
  }
}
```

**Response:**

```json
{
  "templates": [
    {
      "category": "domain",
      "name": "entity",
      "full_name": "domain/entity",
      "languages": ["TypeScript", "Kotlin", "Rust", "Go"]
    }
  ],
  "count": 1
}
```

## API Endpoints

### GET /

Get server information and capabilities.

**Response:**

```json
{
  "name": "workspace-tools",
  "version": "0.1.0",
  "description": "Cross-platform automation tools for multi-project workspaces",
  "protocol": "mcp",
  "capabilities": {
    "tools": true
  }
}
```

### GET /tools/list

List all available tools with their schemas.

**Response:**

```json
{
  "tools": [
    {
      "name": "scaffold",
      "description": "Scaffold a new project from a boilerplate",
      "input_schema": {
        "type": "object",
        "properties": {
          "name": {
            "type": "string",
            "description": "Project name"
          },
          ...
        }
      }
    },
    ...
  ]
}
```

### POST /tools/call

Execute a tool with JSON parameters.

**Request:**

```json
{
  "method": "discover_projects",
  "params": {
    "filter": "api"
  }
}
```

**Response (Success):**

```json
{
  "result": {
    "projects": [...],
    "count": 1
  },
  "error": null
}
```

**Response (Error):**

```json
{
  "result": null,
  "error": "Error message here"
}
```

## Use Cases

### AI-Assisted Development

1. **Project Discovery**: AI can discover all projects and their types
2. **Scaffolding**: AI can create new projects based on requirements
3. **Code Generation**: AI can generate boilerplate code from templates
4. **Testing**: AI can run tests and analyze results
5. **Linting**: AI can fix code style issues automatically
6. **Schema Validation**: AI can validate API schemas

### Example Workflow

```
User: "Create a new TypeScript API project called user-service"

AI: [Calls list_boilerplates to see available options]
AI: [Calls scaffold with typescript-nestjs boilerplate]
AI: "Created user-service project with NestJS boilerplate"

User: "Generate a User entity"

AI: [Calls list_templates to find entity template]
AI: [Calls generate with domain/entity template]
AI: "Generated User entity at projects/user-service/src/domain/entities/user.entity.ts"

User: "Run the tests"

AI: [Calls test with filter="user-service"]
AI: "All tests passed! ✓"
```

## Security Considerations

- **Local Only**: By default, the server binds to `127.0.0.1` (localhost only)
- **No Authentication**: The MCP server does not include authentication
- **Trusted Environment**: Only run in trusted environments
- **File System Access**: Tools have full access to the workspace
- **Command Execution**: Tools can execute system commands

**Recommendations:**

- Only expose to localhost unless in a secure network
- Use firewall rules to restrict access
- Run in containerized environments for isolation
- Monitor tool usage and logs

## Troubleshooting

### Port Already in Use

```bash
# Use a different port
wst mcp --port 3001
```

### Connection Refused

- Ensure the server is running
- Check firewall settings
- Verify the correct host and port

### Tool Execution Fails

- Check that required parameters are provided
- Ensure the workspace structure is correct
- Review error messages in the response

## Future Enhancements

Planned features for MCP support:

- [ ] Authentication and authorization
- [ ] Rate limiting
- [ ] Tool execution history
- [ ] Streaming responses for long-running operations
- [ ] WebSocket support for real-time updates
- [ ] Tool chaining and workflows
- [ ] Custom tool plugins

## Examples

See [`EXAMPLES.md`](EXAMPLES.md) for more usage examples and scenarios.

## Questions?

- **Main Documentation**: [`README.md`](README.md)
- **Quick Start**: [`QUICKSTART.md`](QUICKSTART.md)
- **Implementation Details**: [`RUST_IMPLEMENTATION.md`](RUST_IMPLEMENTATION.md)
