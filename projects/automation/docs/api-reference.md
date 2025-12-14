# AutoHelper API Reference

This document provides a quick reference for all AutoHelper APIs, including CLI commands and MCP tools.

## Table of Contents

1. [Quick Reference](#quick-reference)
2. [CLI Commands](#cli-commands)
3. [MCP Tools](#mcp-tools)
4. [Common Patterns](#common-patterns)
5. [Examples](#examples)

---

## Quick Reference

### Most Common Commands

```bash
# Create a new project
wst scaffold --name my-api --technology rust-axum

# Add an entity to a project
wst entity add my-api --name User

# Generate code
wst generate-code my-api

# Approve changes
wst approve my-api

# Run tests
wst test

# Run linters
wst lint
```

### Most Common MCP Tools

```json
// Create a project
{
  "tool": "create_project",
  "input": {
    "name": "my-api",
    "technology": "rust-axum"
  }
}

// Add an entity
{
  "tool": "add_entity",
  "input": {
    "project": "my-api",
    "name": "User"
  }
}

// Generate code
{
  "tool": "generate_code",
  "input": {
    "project": "my-api"
  }
}
```

---

## CLI Commands

### Project Management

| Command | Purpose | Example |
|---------|---------|---------|
| `wst scaffold` | Create new project | `wst scaffold --name my-api --technology rust-axum` |
| `wst project list` | List all projects | `wst project list` |
| `wst project info` | Get project details | `wst project info my-api` |

### Entity Management

| Command | Purpose | Example |
|---------|---------|---------|
| `wst entity add` | Add entity | `wst entity add my-api --name User` |
| `wst entity list` | List entities | `wst entity list my-api` |
| `wst entity show` | Show entity details | `wst entity show my-api User` |
| `wst entity remove` | Remove entity | `wst entity remove my-api User` |

### Code Generation

| Command | Purpose | Example |
|---------|---------|---------|
| `wst generate-code` | Generate code | `wst generate-code my-api` |
| `wst validate` | Validate code | `wst validate my-api` |
| `wst diff` | Show differences | `wst diff my-api` |
| `wst approve` | Approve changes | `wst approve my-api` |

### Specifications

| Command | Purpose | Example |
|---------|---------|---------|
| `wst spec create` | Create specs | `wst spec create my-api` |
| `wst spec review` | Review specs | `wst spec review my-api` |
| `wst spec approve` | Approve specs | `wst spec approve my-api` |
| `wst workflow status` | Show workflow status | `wst workflow status my-api` |
| `wst workflow reset` | Reset workflow | `wst workflow reset my-api` |

### Workspace Operations

| Command | Purpose | Example |
|---------|---------|---------|
| `wst test` | Run tests | `wst test --filter api` |
| `wst lint` | Run linters | `wst lint --fix` |
| `wst validate-schemas` | Validate schemas | `wst validate-schemas` |
| `wst dataset-builder` | Generate datasets | `wst dataset-builder --split-mode` |

### Development

| Command | Purpose | Example |
|---------|---------|---------|
| `wst mcp` | Start MCP server | `wst mcp --port 3000` |
| `wst generate` | Generate from template | `wst generate --template domain/entity --language rust` |

---

## MCP Tools

### Project Tools

| Tool | Purpose | Input |
|------|---------|-------|
| `create_project` | Create project | `{name, technology, location?, skip_deps?, skip_tests?}` |
| `list_projects` | List projects | `{filter?, detailed?}` |
| `get_project` | Get project details | `{project}` |

### Entity Tools

| Tool | Purpose | Input |
|------|---------|-------|
| `add_entity` | Add entity | `{project, name, fields?, relationships?}` |
| `list_entities` | List entities | `{project, detailed?}` |
| `get_entity` | Get entity details | `{project, entity}` |
| `remove_entity` | Remove entity | `{project, entity, force?}` |

### Generation Tools

| Tool | Purpose | Input |
|------|---------|-------|
| `generate_code` | Generate code | `{project, skip_validation?, skip_approval?}` |
| `validate_code` | Validate code | `{project}` |
| `approve_changes` | Approve changes | `{project}` |

### Specification Tools

| Tool | Purpose | Input |
|------|---------|-------|
| `create_spec` | Create specs | `{project, force?}` |
| `get_spec` | Get specs | `{project, section?}` |

### Workspace Tools

| Tool | Purpose | Input |
|------|---------|-------|
| `run_tests` | Run tests | `{filter?, verbose?, stop_on_failure?}` |
| `run_linters` | Run linters | `{filter?, fix?, verbose?}` |

---

## Common Patterns

### Creating a Project and Adding Entities

**CLI:**

```bash
# Create project
wst scaffold --name my-api --technology rust-axum

# Add entities
wst entity add my-api --name User
wst entity add my-api --name Order
wst entity add my-api --name Product

# Generate code
wst generate-code my-api

# Approve changes
wst approve my-api
```

**MCP:**

```json
// Create project
{
  "tool": "create_project",
  "input": {
    "name": "my-api",
    "technology": "rust-axum"
  }
}

// Add entities
{
  "tool": "add_entity",
  "input": {
    "project": "my-api",
    "name": "User"
  }
}

// Generate code
{
  "tool": "generate_code",
  "input": {
    "project": "my-api"
  }
}

// Approve changes
{
  "tool": "approve_changes",
  "input": {
    "project": "my-api"
  }
}
```

### Validating and Fixing Code

**CLI:**

```bash
# Validate code
wst validate my-api

# Show differences
wst diff my-api

# Run linters and fix
wst lint --fix

# Run tests
wst test --filter my-api
```

**MCP:**

```json
// Validate code
{
  "tool": "validate_code",
  "input": {
    "project": "my-api"
  }
}

// Run linters
{
  "tool": "run_linters",
  "input": {
    "filter": "my-api",
    "fix": true
  }
}

// Run tests
{
  "tool": "run_tests",
  "input": {
    "filter": "my-api"
  }
}
```

### Managing Specifications

**CLI:**

```bash
# Create specifications
wst spec create my-api

# Review specifications
wst spec review my-api --detailed

# Approve specifications
wst spec approve my-api

# Check workflow status
wst workflow status my-api
```

**MCP:**

```json
// Create specifications
{
  "tool": "create_spec",
  "input": {
    "project": "my-api"
  }
}

// Get specifications
{
  "tool": "get_spec",
  "input": {
    "project": "my-api",
    "section": "requirements"
  }
}
```

---

## Examples

### Example 1: Create a REST API Project

**Goal**: Create a Rust/Axum REST API with User and Order entities

**CLI Steps:**

```bash
# 1. Create project
wst scaffold --name user-api --technology rust-axum

# 2. Add entities
wst entity add user-api --name User
wst entity add user-api --name Order

# 3. Generate code
wst generate-code user-api

# 4. Review changes
wst diff user-api

# 5. Approve changes
wst approve user-api

# 6. Run tests
wst test --filter user-api

# 7. Run linters
wst lint --filter user-api
```

**Expected Output:**

```
✓ Project created: user-api
✓ Entity added: User
✓ Entity added: Order
✓ Code generated (8 files)
✓ Changes approved
✓ Tests passed (45 tests)
✓ Linting passed (0 issues)
```

---

### Example 2: Add Entity with Fields and Relationships

**Goal**: Add a Product entity with fields and relationships

**CLI Steps:**

```bash
# Interactive entity creation
wst entity add my-api --name Product

# When prompted:
# - Fields: id (uuid), name (string), price (decimal), created_at (timestamp)
# - Relationships: has_many Order
```

**MCP Request:**

```json
{
  "tool": "add_entity",
  "input": {
    "project": "my-api",
    "name": "Product",
    "fields": [
      {
        "name": "id",
        "type": "uuid",
        "required": true,
        "unique": true
      },
      {
        "name": "name",
        "type": "string",
        "required": true
      },
      {
        "name": "price",
        "type": "decimal",
        "required": true
      },
      {
        "name": "created_at",
        "type": "timestamp"
      }
    ],
    "relationships": [
      {
        "type": "has_many",
        "target_entity": "Order"
      }
    ]
  }
}
```

---

### Example 3: Validate and Fix Code

**Goal**: Validate generated code and fix any issues

**CLI Steps:**

```bash
# 1. Validate code
wst validate my-api

# 2. If validation fails, show differences
wst diff my-api

# 3. Run linters and auto-fix
wst lint --fix

# 4. Run tests
wst test --filter my-api

# 5. If tests pass, approve changes
wst approve my-api
```

**Expected Output:**

```
✓ Validation passed
✓ Linting passed (2 warnings fixed)
✓ Tests passed (32 tests)
✓ Changes approved
```

---

### Example 4: Manage Multiple Projects

**Goal**: Run tests and linters across all projects

**CLI Steps:**

```bash
# 1. List all projects
wst project list

# 2. Run tests for all projects
wst test

# 3. Run linters for all projects
wst lint

# 4. Run tests for specific projects
wst test --filter "api"

# 5. Run linters and auto-fix
wst lint --fix
```

**Expected Output:**

```
Projects:
  - my-api
  - web-app
  - backend-service

Running tests...
✓ my-api: 45 tests passed
✓ web-app: 32 tests passed
✓ backend-service: 28 tests passed
Total: 105 tests passed

Running linters...
✓ my-api: 0 issues
✓ web-app: 2 warnings (fixed)
✓ backend-service: 0 issues
```

---

### Example 5: Generate Training Dataset

**Goal**: Generate a training dataset from workspace files

**CLI Steps:**

```bash
# 1. Generate dataset with split-mode
wst dataset-builder --split-mode --verbose

# 2. Check generated files
ls -la *.jsonl

# 3. Use dataset for training
# - shared.jsonl: Universal knowledge
# - planner.jsonl: Requirements and design
# - coder.jsonl: Implementation examples
```

**Expected Output:**

```
Generating dataset (split-mode)...
✓ Scanned 1,250 files
✓ Classified 1,180 files
✓ Generated shared.jsonl (800 KB)
✓ Generated planner.jsonl (600 KB)
✓ Generated coder.jsonl (900 KB)
✓ Generated unknown_report.json (45 KB)

Dataset generation complete!
```

---

## Supported Technologies

### Backend Frameworks

| Technology | Language | Framework | Database |
|------------|----------|-----------|----------|
| `rust-axum` | Rust | Axum | PostgreSQL |
| `rust-actix` | Rust | Actix-web | PostgreSQL |
| `typescript-nestjs` | TypeScript | NestJS | PostgreSQL |
| `typescript-express` | TypeScript | Express | PostgreSQL |
| `python-fastapi` | Python | FastAPI | PostgreSQL |
| `python-django` | Python | Django | PostgreSQL |
| `go-gin` | Go | Gin | PostgreSQL |
| `go-fiber` | Go | Fiber | PostgreSQL |
| `kotlin-spring-boot` | Kotlin | Spring Boot | PostgreSQL |
| `java-spring-boot` | Java | Spring Boot | PostgreSQL |

### Supported Field Types

| Type | Description | Example |
|------|-------------|---------|
| `string` | Text field | "John Doe" |
| `integer` | Integer number | 42 |
| `decimal` | Decimal number | 19.99 |
| `boolean` | True/false | true |
| `timestamp` | Date and time | "2024-01-15T10:30:00Z" |
| `uuid` | Unique identifier | "550e8400-e29b-41d4-a716-446655440000" |
| `json` | JSON object | {"key": "value"} |

### Supported Relationship Types

| Type | Description | Example |
|------|-------------|---------|
| `has_many` | One-to-many | User has_many Order |
| `belongs_to` | Many-to-one | Order belongs_to User |
| `many_to_many` | Many-to-many | User many_to_many Role |

---

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | General error |
| `2` | Invalid arguments |
| `3` | User cancelled |
| `4` | Not found |
| `5` | Already exists |
| `6` | Permission denied |
| `7` | Conflict |
| `8` | Timeout |
| `9` | Internal error |

---

## See Also

- [CLI Commands Reference](cli-commands.md)
- [MCP Tools Reference](mcp-tools.md)
- [Error Codes Reference](error-codes.md)
- [Code Examples](examples/)
