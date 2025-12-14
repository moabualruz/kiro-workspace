# AutoHelper CLI Commands Reference

This document provides a comprehensive reference for all AutoHelper CLI commands, including usage, options, examples, and exit codes.

## Table of Contents

1. [Global Options](#global-options)
2. [Project Commands](#project-commands)
3. [Entity Commands](#entity-commands)
4. [Generation Commands](#generation-commands)
5. [Specification Commands](#specification-commands)
6. [Workspace Commands](#workspace-commands)
7. [Development Commands](#development-commands)
8. [Build Commands](#build-commands)
9. [Exit Codes](#exit-codes)

---

## Global Options

All AutoHelper commands support the following global options:

| Option | Short | Description |
|--------|-------|-------------|
| `--help` | `-h` | Display help message for the command |
| `--version` | `-V` | Display AutoHelper version |

### Examples

```bash
# Show help for a specific command
wst project --help
wst entity add --help

# Display version
wst --version
```

---

## Project Commands

Project commands manage workspace projects.

### Scaffold

Create a new project from a boilerplate template.

**Usage:**

```bash
wst scaffold [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--name` | `-n` | STRING | Project name (kebab-case recommended) |
| `--technology` | `-t` | STRING | Technology/boilerplate to use (e.g., `rust-axum`, `typescript-nestjs`) |
| `--location` | `-l` | PATH | Target location relative to workspace root (default: `projects/`) |
| `--skip-deps` | | BOOL | Skip dependency installation |
| `--skip-tests` | | BOOL | Skip initial tests |

**Examples:**

```bash
# Create a new Rust/Axum project
wst scaffold --name my-api --technology rust-axum

# Create a TypeScript/NestJS project with custom location
wst scaffold --name web-app --technology typescript-nestjs --location projects/product-1/

# Create project without installing dependencies
wst scaffold --name my-project --technology python-fastapi --skip-deps

# Create project and skip initial tests
wst scaffold --name my-project --technology go-gin --skip-tests
```

**Exit Codes:**

- `0`: Project created successfully
- `1`: General error (invalid name, technology not found, etc.)
- `2`: Invalid arguments or missing required options

---

### Generate

Generate code from templates (legacy command, use `generate-code` for new projects).

**Usage:**

```bash
wst generate [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--template` | `-t` | STRING | Template type (e.g., `domain/entity`, `api/endpoint`) |
| `--language` | `-l` | STRING | Target language (rust, typescript, python, go, kotlin) |
| `--name` | `-n` | STRING | Name for the generated code |
| `--output` | `-o` | PATH | Output file path |
| `--print` | | BOOL | Print to console instead of file |

**Examples:**

```bash
# Generate a Rust entity
wst generate --template domain/entity --language rust --name User

# Generate TypeScript API endpoint and print to console
wst generate --template api/endpoint --language typescript --name GetUser --print

# Generate Python service to specific file
wst generate --template service --language python --name UserService --output src/services/user_service.py
```

**Exit Codes:**

- `0`: Code generated successfully
- `1`: General error (template not found, invalid language, etc.)
- `2`: Invalid arguments

---

## Entity Commands

Entity commands manage project entities (domain models).

### Entity Add

Add a new entity to a project.

**Usage:**

```bash
wst entity add <PROJECT> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--name` | `-n` | STRING | Entity name (PascalCase) |

**Examples:**

```bash
# Add entity with interactive prompts
wst entity add my-api

# Add entity with name specified
wst entity add my-api --name User

# Add entity with short option
wst entity add my-api -n Order
```

**Interactive Prompts:**

When run without `--name`, the command prompts for:

1. Entity name (PascalCase)
2. Fields (name, type, required, unique, etc.)
3. Relationships (one-to-many, many-to-many, etc.)
4. Validation rules

**Exit Codes:**

- `0`: Entity added successfully
- `1`: General error (project not found, invalid entity name, etc.)
- `2`: Invalid arguments

---

### Entity List

List all entities in a project.

**Usage:**

```bash
wst entity list <PROJECT> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--detailed` | `-d` | BOOL | Show detailed information (fields, relationships, etc.) |

**Examples:**

```bash
# List entities in a project
wst entity list my-api

# List entities with detailed information
wst entity list my-api --detailed

# List entities with short option
wst entity list my-api -d
```

**Output Format:**

Basic output:

```
Entities in my-api:
  - User
  - Order
  - Product
```

Detailed output:

```
Entities in my-api:

User
  Fields:
    - id: UUID (required, unique)
    - name: String (required)
    - email: String (required, unique)
    - created_at: Timestamp (auto)
  Relationships:
    - has_many: Order

Order
  Fields:
    - id: UUID (required, unique)
    - user_id: UUID (required, foreign_key)
    - total: Decimal (required)
    - created_at: Timestamp (auto)
  Relationships:
    - belongs_to: User
    - has_many: OrderItem
```

**Exit Codes:**

- `0`: Entities listed successfully
- `1`: General error (project not found, etc.)
- `2`: Invalid arguments

---

### Entity Show

Show details of a specific entity.

**Usage:**

```bash
wst entity show <PROJECT> <ENTITY>
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |
| `ENTITY` | STRING | Entity name |

**Examples:**

```bash
# Show User entity details
wst entity show my-api User

# Show Order entity details
wst entity show my-api Order
```

**Output Format:**

```
Entity: User

Fields:
  - id: UUID (required, unique)
    Description: Unique identifier
  - name: String (required)
    Description: User's full name
  - email: String (required, unique)
    Description: User's email address
  - created_at: Timestamp (auto)
    Description: Creation timestamp
  - updated_at: Timestamp (auto)
    Description: Last update timestamp

Relationships:
  - has_many: Order
    Description: User has many orders

Validation Rules:
  - email must be valid email format
  - name must be between 1 and 255 characters

Generated Artifacts:
  - REST CRUD endpoints: /api/users
  - GraphQL queries: user, users
  - GraphQL mutations: createUser, updateUser, deleteUser
  - Database migration: create_users_table
```

**Exit Codes:**

- `0`: Entity details displayed successfully
- `1`: General error (project or entity not found, etc.)
- `2`: Invalid arguments

---

### Entity Remove

Remove an entity from a project.

**Usage:**

```bash
wst entity remove <PROJECT> <ENTITY> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |
| `ENTITY` | STRING | Entity name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--force` | `-f` | BOOL | Skip confirmation prompt |

**Examples:**

```bash
# Remove entity with confirmation
wst entity remove my-api User

# Remove entity without confirmation
wst entity remove my-api User --force

# Remove entity with short option
wst entity remove my-api User -f
```

**Confirmation Prompt:**

```
Are you sure you want to remove entity 'User' from project 'my-api'?
This will:
  - Remove the entity definition
  - Remove generated CRUD endpoints
  - Remove GraphQL operations
  - Remove database migration
  - Remove related tests

Type 'yes' to confirm: 
```

**Exit Codes:**

- `0`: Entity removed successfully
- `1`: General error (project or entity not found, etc.)
- `2`: Invalid arguments
- `3`: User cancelled operation

---

## Generation Commands

Generation commands manage code generation workflows.

### Generate Code

Generate code for a project based on its metadata.

**Usage:**

```bash
wst generate-code <PROJECT> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--skip-validation` | | BOOL | Skip validation phase |
| `--skip-approval` | | BOOL | Skip approval checkpoint |

**Examples:**

```bash
# Generate code with all phases
wst generate-code my-api

# Generate code without validation
wst generate-code my-api --skip-validation

# Generate code without approval checkpoint
wst generate-code my-api --skip-approval

# Generate code skipping both validation and approval
wst generate-code my-api --skip-validation --skip-approval
```

**Workflow:**

1. **Validation Phase**: Validates project metadata and rules
2. **Generation Phase**: Generates code from templates
3. **Approval Checkpoint**: Requires user approval before applying changes
4. **Application Phase**: Applies generated code to project

**Output:**

```
Generating code for my-api...

✓ Validation passed
✓ Code generated (15 files)
✓ Metadata updated

⚠ Approval required for:
  - New entity: Order
  - New API endpoints: 5
  - Database migration: create_orders_table

Review changes:
  wst diff my-api

Approve? (yes/no/review): 
```

**Exit Codes:**

- `0`: Code generated and applied successfully
- `1`: General error (project not found, validation failed, etc.)
- `2`: Invalid arguments
- `3`: User rejected approval

---

### Validate

Validate generated code for a project.

**Usage:**

```bash
wst validate <PROJECT>
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Examples:**

```bash
# Validate project code
wst validate my-api
```

**Output:**

```
Validating my-api...

✓ Syntax validation passed
✓ Schema validation passed
✓ Rule compliance passed
✓ Security validation passed

All validations passed!
```

Or with errors:

```
Validating my-api...

✗ Syntax validation failed
  - src/services/user.service.ts:15: Missing semicolon
  - src/controllers/user.controller.ts:42: Unused variable 'temp'

✗ Rule compliance failed
  - Entity 'User' missing required field 'created_at'
  - API endpoint missing error handling

Validation failed with 4 errors.
```

**Exit Codes:**

- `0`: Validation passed
- `1`: Validation failed
- `2`: Invalid arguments

---

### Diff

Show differences between current and generated code.

**Usage:**

```bash
wst diff <PROJECT>
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Examples:**

```bash
# Show differences for a project
wst diff my-api
```

**Output:**

```
Differences for my-api:

NEW FILES (3):
  + src/entities/order.entity.ts
  + src/services/order.service.ts
  + src/controllers/order.controller.ts

MODIFIED FILES (2):
  ~ src/app.module.ts
  ~ src/main.ts

DELETED FILES (0):

MIGRATIONS (1):
  + migrations/2024_01_15_create_orders_table.sql

Review changes:
  wst approve my-api
```

**Exit Codes:**

- `0`: Differences displayed successfully
- `1`: General error (project not found, etc.)
- `2`: Invalid arguments

---

### Approve

Approve pending generation changes.

**Usage:**

```bash
wst approve <PROJECT>
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Examples:**

```bash
# Approve pending changes
wst approve my-api
```

**Output:**

```
Approving changes for my-api...

✓ Changes approved
✓ Code applied (3 new files, 2 modified)
✓ Metadata updated
✓ Audit trail created

Generation complete!
```

**Exit Codes:**

- `0`: Changes approved and applied successfully
- `1`: General error (project not found, no pending changes, etc.)
- `2`: Invalid arguments

---

## Specification Commands

Specification commands manage project specifications and development workflows.

### Spec Create

Create specifications for a project.

**Usage:**

```bash
wst spec create <PROJECT> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--force` | | BOOL | Skip confirmation |

**Examples:**

```bash
# Create specifications with confirmation
wst spec create my-api

# Create specifications without confirmation
wst spec create my-api --force
```

**Output:**

```
Creating specifications for my-api...

✓ Requirements generated
✓ Design document generated
✓ Task list generated

Specifications created at: .kiro/specs/my-api/

Next steps:
  1. Review requirements: wst spec review my-api
  2. Refine design if needed
  3. Approve specifications: wst spec approve my-api
```

**Exit Codes:**

- `0`: Specifications created successfully
- `1`: General error (project not found, specs already exist, etc.)
- `2`: Invalid arguments
- `3`: User cancelled operation

---

### Spec Review

Review specifications for a project.

**Usage:**

```bash
wst spec review <PROJECT> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--detailed` | `-d` | BOOL | Show detailed information |

**Examples:**

```bash
# Review specifications
wst spec review my-api

# Review with detailed information
wst spec review my-api --detailed
```

**Output:**

```
Specifications for my-api:

Requirements:
  - 5 requirements defined
  - All requirements EARS-compliant
  - All requirements INCOSE-compliant

Design:
  - Architecture: Microservices
  - Technology Stack: Rust/Axum/PostgreSQL
  - 8 design sections completed

Tasks:
  - 12 implementation tasks
  - 3 optional tasks (tests)
  - Estimated effort: 40 hours

Status: Ready for approval
```

**Exit Codes:**

- `0`: Specifications reviewed successfully
- `1`: General error (project not found, specs not found, etc.)
- `2`: Invalid arguments

---

### Spec Approve

Approve specifications for a project.

**Usage:**

```bash
wst spec approve <PROJECT> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--force` | | BOOL | Skip confirmation |

**Examples:**

```bash
# Approve specifications with confirmation
wst spec approve my-api

# Approve specifications without confirmation
wst spec approve my-api --force
```

**Output:**

```
Approving specifications for my-api...

✓ Requirements approved
✓ Design approved
✓ Tasks approved

Specifications approved!

Next steps:
  1. Start implementing tasks: wst spec review my-api
  2. Track progress: wst workflow status my-api
```

**Exit Codes:**

- `0`: Specifications approved successfully
- `1`: General error (project not found, specs not found, etc.)
- `2`: Invalid arguments
- `3`: User cancelled operation

---

### Workflow Status

Show workflow status for a project.

**Usage:**

```bash
wst workflow status [PROJECT] [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name (optional, shows all if not specified) |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--detailed` | `-d` | BOOL | Show detailed information |

**Examples:**

```bash
# Show workflow status for a project
wst workflow status my-api

# Show workflow status for all projects
wst workflow status

# Show detailed workflow status
wst workflow status my-api --detailed
```

**Output:**

```
Workflow Status:

my-api:
  Phase: Generation
  Status: Pending Approval
  Last Updated: 2024-01-15 14:30:00
  Pending Changes: 3 files

web-app:
  Phase: Validation
  Status: In Progress
  Last Updated: 2024-01-15 14:25:00
  Progress: 75%

backend-service:
  Phase: Complete
  Status: Ready for Implementation
  Last Updated: 2024-01-15 14:20:00
```

**Exit Codes:**

- `0`: Workflow status displayed successfully
- `1`: General error (project not found, etc.)
- `2`: Invalid arguments

---

### Workflow Reset

Reset workflow to initial state.

**Usage:**

```bash
wst workflow reset <PROJECT> [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `PROJECT` | STRING | Project name |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--force` | | BOOL | Skip confirmation |

**Examples:**

```bash
# Reset workflow with confirmation
wst workflow reset my-api

# Reset workflow without confirmation
wst workflow reset my-api --force
```

**Confirmation Prompt:**

```
Are you sure you want to reset workflow for 'my-api'?
This will:
  - Clear pending changes
  - Reset to initial state
  - Preserve specifications and metadata

Type 'yes' to confirm: 
```

**Exit Codes:**

- `0`: Workflow reset successfully
- `1`: General error (project not found, etc.)
- `2`: Invalid arguments
- `3`: User cancelled operation

---

## Workspace Commands

Workspace commands manage the entire workspace.

### Test

Run tests across all projects.

**Usage:**

```bash
wst test [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--filter` | `-f` | STRING | Filter projects by name pattern |
| `--verbose` | `-v` | BOOL | Show verbose output |
| `--stop-on-failure` | | BOOL | Stop on first failure |

**Examples:**

```bash
# Run tests for all projects
wst test

# Run tests for projects matching pattern
wst test --filter "api"

# Run tests with verbose output
wst test --verbose

# Stop on first failure
wst test --stop-on-failure
```

**Output:**

```
Running tests across workspace...

my-api:
  ✓ 45 tests passed (2.3s)

web-app:
  ✓ 32 tests passed (1.8s)

backend-service:
  ✓ 28 tests passed (1.5s)

Total: 105 tests passed (5.6s)
```

**Exit Codes:**

- `0`: All tests passed
- `1`: Some tests failed
- `2`: Invalid arguments

---

### Lint

Run linters across all projects.

**Usage:**

```bash
wst lint [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--filter` | `-f` | STRING | Filter projects by name pattern |
| `--fix` | | BOOL | Auto-fix issues where possible |
| `--verbose` | `-v` | BOOL | Show verbose output |
| `--stop-on-failure` | | BOOL | Stop on first failure |

**Examples:**

```bash
# Run linters for all projects
wst lint

# Run linters and auto-fix issues
wst lint --fix

# Run linters for specific projects
wst lint --filter "api"

# Run linters with verbose output
wst lint --verbose
```

**Output:**

```
Running linters across workspace...

my-api:
  ✓ No issues found

web-app:
  ⚠ 3 warnings
    - src/components/Button.tsx:15: Unused variable 'temp'
    - src/utils/helpers.ts:42: Missing JSDoc comment

backend-service:
  ✓ No issues found

Total: 3 warnings, 0 errors
```

**Exit Codes:**

- `0`: No issues found
- `1`: Issues found
- `2`: Invalid arguments

---

### Validate Schemas

Validate shared schemas.

**Usage:**

```bash
wst validate-schemas [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--path` | `-p` | PATH | Path to schemas (default: `shared/`) |
| `--check-breaking` | | BOOL | Check for breaking changes |
| `--generate-sdk` | | BOOL | Generate SDK from schemas |
| `--verbose` | `-v` | BOOL | Show verbose output |

**Examples:**

```bash
# Validate default schemas
wst validate-schemas

# Validate custom schema path
wst validate-schemas --path shared/schemas/

# Check for breaking changes
wst validate-schemas --check-breaking

# Generate SDK from schemas
wst validate-schemas --generate-sdk
```

**Output:**

```
Validating schemas...

✓ 12 schemas validated
✓ No breaking changes detected
✓ SDK generated: shared/sdk/

Validation complete!
```

**Exit Codes:**

- `0`: Validation passed
- `1`: Validation failed
- `2`: Invalid arguments

---

## Development Commands

Development commands for workspace management.

### MCP Server

Start the MCP (Model Context Protocol) server.

**Usage:**

```bash
wst mcp [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--port` | `-p` | NUMBER | Port to listen on (default: 3000) |
| `--host` | | STRING | Host to bind to (default: 127.0.0.1) |

**Examples:**

```bash
# Start MCP server on default port
wst mcp

# Start MCP server on custom port
wst mcp --port 8000

# Start MCP server on all interfaces
wst mcp --host 0.0.0.0 --port 3000
```

**Output:**

```
Starting MCP server...

✓ Server listening on http://127.0.0.1:3000
✓ Tools registered: 15
✓ Ready for connections

Press Ctrl+C to stop
```

**Exit Codes:**

- `0`: Server stopped gracefully
- `1`: Server error (port already in use, etc.)
- `2`: Invalid arguments

---

### Dataset Builder

Generate training datasets from workspace files.

**Usage:**

```bash
wst dataset-builder [TARGET_DIR] [OPTIONS]
```

**Arguments:**

| Argument | Type | Description |
|----------|------|-------------|
| `TARGET_DIR` | PATH | Target directory to scan (default: current workspace) |

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--output-dir` | `-o` | PATH | Output directory for generated files |
| `--config` | `-c` | PATH | Path to YAML or TOML configuration file |
| `--split-mode` | | BOOL | Enable split-mode output (three separate datasets) |
| `--verbose` | `-v` | BOOL | Show detailed progress information |

**Examples:**

```bash
# Generate dataset from current workspace
wst dataset-builder

# Generate dataset from specific directory
wst dataset-builder /path/to/project

# Generate dataset with custom output location
wst dataset-builder --output-dir ./datasets

# Generate dataset with split-mode
wst dataset-builder --split-mode

# Generate dataset with custom configuration
wst dataset-builder --config dataset-config.yaml

# Generate dataset with verbose output
wst dataset-builder --verbose
```

**Configuration File (YAML):**

```yaml
allowlist:
  - boilerplates/
  - best-practices/
  - examples/
  - templates/

blocklist:
  - .kiro/hooks/
  - projects/
  - node_modules/
  - target/

ignore_extensions:
  - .log
  - .lock
  - .tmp

split_mode: false
```

**Output:**

Combined mode (default):

```
Generating dataset...

✓ Scanned 1,250 files
✓ Classified 1,180 files
✓ Generated training-data.jsonl (2.3 MB)
✓ Generated unknown_report.json (45 KB)

Dataset generation complete!
```

Split mode:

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

**Exit Codes:**

- `0`: Dataset generated successfully
- `1`: General error (directory not found, write error, etc.)
- `2`: Invalid arguments

---

## Build Commands

Build commands for cross-platform compilation and verification.

### Cross-Platform Build

Execute builds for all configured target platforms (Linux, macOS, Windows).

**Usage:**

```bash
automation dev build cross-platform [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--config` | `-c` | PATH | Path to build configuration file (default: build-config.toml) |
| `--output` | `-o` | PATH | Output directory for compiled binaries (default: target/release) |

**Examples:**

```bash
# Build for all configured targets
automation dev build cross-platform

# Build with custom configuration file
automation dev build cross-platform --config custom-build.toml

# Build with custom output directory
automation dev build cross-platform --output ./binaries

# Build with both custom configuration and output
automation dev build cross-platform --config build-config.toml --output ./dist
```

**Output:**

```
Starting cross-platform build...
Loaded 4 build targets
  - linux-x86_64: x86_64-unknown-linux-gnu
  - macos-x86_64: x86_64-apple-darwin
  - macos-arm64: aarch64-apple-darwin
  - windows-x86_64: x86_64-pc-windows-msvc
Build targets validated successfully
Toolchain status:
  - linux-x86_64: ✓ Available
  - macos-x86_64: ✓ Available
  - macos-arm64: ✓ Available
  - windows-x86_64: ✓ Available
Build results:
  - linux-x86_64: ✓ Success (5234 ms)
  - macos-x86_64: ✓ Success (4891 ms)
  - macos-arm64: ✓ Success (5123 ms)
  - windows-x86_64: ✓ Success (5456 ms)
Artifacts organized successfully
✓ Cross-platform build completed successfully
```

**Exit Codes:**

- `0`: Build completed successfully
- `1`: Build failed (compilation error, missing toolchain, etc.)
- `2`: Invalid arguments or configuration

**Related Documentation:**

- [Cross-Platform Builds Guide](./cross-platform-builds-guide.md)
- [Build Configuration](./cross-platform-configuration.md)
- [Troubleshooting](./cross-platform-troubleshooting.md)

---

### Verify Builds

Verify that all produced binaries are correct and functional.

**Usage:**

```bash
automation dev build verify [OPTIONS]
```

**Options:**

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--output` | `-o` | PATH | Output directory containing binaries to verify (default: target/release) |

**Examples:**

```bash
# Verify binaries in default output directory
automation dev build verify

# Verify binaries in custom output directory
automation dev build verify --output ./binaries

# Verify binaries in custom location
automation dev build verify --output ./dist
```

**Verification Checks:**

- Binary file integrity (size > 0, readable)
- Binary functionality (--version, --help commands)
- Platform-specific binary naming

**Output:**

```
Starting binary verification...
Verifying: target/release/automation-linux-x86_64
  ✓ Verification passed
Verifying: target/release/automation-macos-x86_64
  ✓ Verification passed
Verifying: target/release/automation-macos-arm64
  ✓ Verification passed
Verifying: target/release/automation-windows-x86_64.exe
  ✓ Verification passed

=== Verification Report ===
Timestamp: 2025-01-15T10:30:45Z
Total targets: 4
Successful: 4
Failed: 0

✓ All binaries verified successfully
```

**Exit Codes:**

- `0`: All binaries verified successfully
- `1`: Verification failed (binary missing, test failed, etc.)
- `2`: Invalid arguments

**Related Documentation:**

- [Cross-Platform Builds Guide](./cross-platform-builds-guide.md)
- [Binary Verification](./cross-platform-builds-guide.md#verify-builds)

---

### Toolchain Status

Check the status of required toolchains for cross-platform compilation.

**Usage:**

```bash
automation dev build toolchain-status
```

**Examples:**

```bash
# Check toolchain status
automation dev build toolchain-status
```

**Output:**

```
Checking toolchain status...

=== Toolchain Status ===
linux-x86_64 (x86_64-unknown-linux-gnu): ✓ Available
macos-x86_64 (x86_64-apple-darwin): ✓ Available
macos-arm64 (aarch64-apple-darwin): ✓ Available
windows-x86_64 (x86_64-pc-windows-msvc): ✓ Available

✓ All required toolchains are available
```

**When Toolchains Are Missing:**

```
Checking toolchain status...

=== Toolchain Status ===
linux-x86_64 (x86_64-unknown-linux-gnu): ✓ Available
macos-x86_64 (x86_64-apple-darwin): ✗ Missing
macos-arm64 (aarch64-apple-darwin): ✓ Available
windows-x86_64 (x86_64-pc-windows-msvc): ✗ Missing

To install missing toolchains, run:
  rustup target add x86_64-apple-darwin
  rustup target add x86_64-pc-windows-msvc
```

**Exit Codes:**

- `0`: All required toolchains are available
- `1`: Some required toolchains are missing
- `2`: Invalid arguments

**Related Documentation:**

- [Cross-Platform Builds Guide](./cross-platform-builds-guide.md)
- [Toolchain Setup](./cross-platform-builds-guide.md#toolchain-setup)
- [Troubleshooting](./cross-platform-troubleshooting.md)

---

## Exit Codes

All AutoHelper commands use standardized exit codes:

| Code | Meaning | Description |
|------|---------|-------------|
| `0` | Success | Command completed successfully |
| `1` | General Error | Command failed due to an error (project not found, validation failed, etc.) |
| `2` | Invalid Arguments | Command was called with invalid or missing arguments |
| `3` | User Cancelled | User cancelled an operation (e.g., rejected confirmation prompt) |
| `4` | Not Found | Requested resource not found (project, entity, specification, etc.) |
| `5` | Already Exists | Resource already exists (project, entity, etc.) |
| `6` | Permission Denied | User lacks permission to perform operation |
| `7` | Conflict | Operation conflicts with existing state (e.g., entity name already used) |
| `8` | Timeout | Operation timed out |
| `9` | Internal Error | Internal error (should not occur in normal operation) |

---

## Common Patterns

### Interactive Workflows

Many commands support interactive mode when options are not provided:

```bash
# Interactive project creation
wst scaffold
# Prompts for: name, technology, location, skip options

# Interactive entity addition
wst entity add my-api
# Prompts for: entity name, fields, relationships, validation rules
```

### Filtering and Searching

Commands that operate on multiple projects support filtering:

```bash
# Run tests for projects matching pattern
wst test --filter "api"

# Run linters for projects matching pattern
wst lint --filter "web"
```

### Verbose Output

Most commands support verbose output for debugging:

```bash
# Show detailed progress
wst generate-code my-api --verbose

# Show detailed test output
wst test --verbose
```

### Confirmation Prompts

Destructive operations require confirmation:

```bash
# Remove entity (requires confirmation)
wst entity remove my-api User

# Skip confirmation with --force
wst entity remove my-api User --force
```

---

## Tips and Best Practices

1. **Use kebab-case for project names**: `my-api`, `web-app`, `backend-service`
2. **Use PascalCase for entity names**: `User`, `Order`, `Product`
3. **Review changes before approval**: Use `wst diff` to review changes before `wst approve`
4. **Use `--verbose` for debugging**: Add `--verbose` flag to see detailed output
5. **Filter operations**: Use `--filter` to run operations on specific projects
6. **Check help**: Use `--help` flag to see detailed help for any command

---

## Troubleshooting

### Command Not Found

If you see "command not found", ensure AutoHelper is installed and in your PATH:

```bash
# Check if wst is installed
which wst

# If not found, install AutoHelper
cargo install --path automation/
```

### Permission Denied

If you see "permission denied", ensure you have write permissions to the workspace:

```bash
# Check permissions
ls -la projects/

# Fix permissions if needed
chmod 755 projects/
```

### Project Not Found

If you see "project not found", verify the project name:

```bash
# List all projects
ls projects/

# Use correct project name
wst entity list my-api
```

---

## See Also

- [MCP Tools Reference](mcp-tools.md)
- [Error Codes Reference](error-codes.md)
- [Code Examples](examples/)
- [API Reference](api-reference.md)
