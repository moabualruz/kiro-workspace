# AutoHelper Code Examples

This directory contains practical, runnable code examples demonstrating how to use AutoHelper through different interfaces (CLI, MCP, Rust SDK).

## Directory Structure

```
examples/
├── README.md                    # This file
├── cli/                         # CLI command examples
│   ├── project-creation.sh
│   ├── entity-management.sh
│   ├── code-generation.sh
│   └── workflow-management.sh
├── mcp/                         # MCP tool examples
│   ├── project-creation.json
│   ├── entity-management.json
│   ├── code-generation.json
│   └── workflow-management.json
├── rust/                        # Rust SDK examples
│   ├── project-creation.rs
│   ├── entity-management.rs
│   ├── code-generation.rs
│   └── error-handling.rs
├── typescript/                  # TypeScript SDK examples
│   ├── project-creation.ts
│   ├── entity-management.ts
│   ├── code-generation.ts
│   └── error-handling.ts
└── python/                      # Python SDK examples
    ├── project_creation.py
    ├── entity_management.py
    ├── code_generation.py
    └── error_handling.py
```

## Quick Start Examples

### CLI: Create a Project

```bash
wst scaffold --name my-api --technology rust-axum
```

### MCP: Create a Project

```json
{
  "tool": "create_project",
  "input": {
    "name": "my-api",
    "technology": "rust-axum"
  }
}
```

### Rust: Create a Project

```rust
use workspace_tools::core::workspace::Workspace;

let workspace = Workspace::new("my-workspace")?;
let project = workspace.create_project("my-api")?;
```

## Example Categories

### 1. Project Management

- Creating projects
- Listing projects
- Getting project details
- Archiving projects

### 2. Entity Management

- Adding entities
- Listing entities
- Getting entity details
- Removing entities

### 3. Code Generation

- Generating code
- Validating code
- Approving changes
- Viewing differences

### 4. Workflow Management

- Creating specifications
- Reviewing specifications
- Approving specifications
- Checking workflow status

### 5. Error Handling

- Handling validation errors
- Handling not found errors
- Handling conflict errors
- Implementing retry logic

## Running Examples

### CLI Examples

```bash
# Navigate to examples directory
cd automation/docs/examples/cli

# Run project creation example
bash project-creation.sh

# Run entity management example
bash entity-management.sh
```

### MCP Examples

MCP examples are JSON request/response pairs. To use them:

1. Start the MCP server: `wst mcp --port 3000`
2. Send the JSON request to the server
3. Compare your response with the expected response

### Rust Examples

```bash
# Compile and run Rust examples
cd automation/docs/examples/rust

# Run project creation example
rustc project-creation.rs && ./project-creation

# Or use cargo
cargo run --example project-creation
```

### TypeScript Examples

```bash
# Install dependencies
npm install

# Run TypeScript examples
npx ts-node typescript/project-creation.ts
```

### Python Examples

```bash
# Install dependencies
pip install -r requirements.txt

# Run Python examples
python python/project_creation.py
```

## Example Conventions

All examples follow these conventions:

1. **Comments**: Explain what each step does
2. **Error Handling**: Show how to handle errors
3. **Real-World Scenarios**: Use realistic use cases
4. **Copy-Paste Ready**: Examples should be immediately runnable
5. **Progressive Complexity**: Start simple, progress to complex

## Contributing Examples

When adding new examples:

1. Follow the directory structure
2. Include comments explaining each step
3. Show error handling
4. Provide both success and failure cases
5. Test the example before submitting
6. Update this README with the new example

## See Also

- [CLI Commands Reference](../cli-commands.md)
- [MCP Tools Reference](../mcp-tools.md)
- [Error Codes Reference](../error-codes.md)
- [API Reference](../api-reference.md)

</content>
</invoke>
