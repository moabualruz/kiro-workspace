# CLI Command Reference for workspace-tools

Complete reference for all `wst` (workspace-tools) commands and options.

## Table of Contents

1. [Global Options](#global-options)
2. [Commands](#commands)
   - [scaffold](#scaffold)
   - [generate](#generate)
   - [test](#test)
   - [lint](#lint)
   - [validate-schemas](#validate-schemas)
   - [dataset-builder](#dataset-builder)
   - [profile](#profile)
   - [mcp](#mcp)
3. [Exit Codes](#exit-codes)
4. [Environment Variables](#environment-variables)
5. [Examples](#examples)

## Global Options

These options are available for all commands:

```bash
wst [GLOBAL_OPTIONS] <COMMAND> [COMMAND_OPTIONS]
```

### Options

| Option | Short | Description |
|--------|-------|-------------|
| `--help` | `-h` | Show help information |
| `--version` | `-V` | Show version information |
| `--verbose` | `-v` | Enable verbose output |
| `--quiet` | `-q` | Suppress non-error output |
| `--config` | `-c` | Path to configuration file |
| `--json` | | Output results in JSON format |

### Examples

```bash
# Show help
wst --help
wst -h

# Show version
wst --version
wst -V

# Run command with verbose output
wst --verbose test

# Run command with quiet output
wst --quiet lint

# Run command with JSON output
wst --json test
```

## Commands

### scaffold

Scaffold a new project from a boilerplate template.

#### Syntax

```bash
wst scaffold [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--name` | `-n` | STRING | Project name (kebab-case recommended) |
| `--technology` | `-t` | STRING | Technology/boilerplate to use |
| `--location` | `-l` | PATH | Target location relative to workspace root |
| `--skip-deps` | | BOOL | Skip dependency installation |
| `--skip-tests` | | BOOL | Skip initial test run |
| `--force` | `-f` | BOOL | Overwrite existing project |
| `--verbose` | `-v` | BOOL | Show detailed output |

#### Available Technologies

- `typescript-nestjs` - NestJS REST API
- `typescript-nestjs-enterprise` - NestJS Enterprise
- `sveltekit-typescript` - SvelteKit Full-Stack
- `python-fastapi` - FastAPI REST API
- `python-fastapi-enterprise` - FastAPI Enterprise
- `python-django` - Django Web Framework
- `rust-axum` - Axum Web Framework
- `rust-actix` - Actix Web Framework
- `go-echo` - Echo Web Framework
- `go-fiber` - Fiber Web Framework
- `java-spring-boot` - Spring Boot
- `kotlin-spring-boot` - Kotlin Spring Boot

#### Examples

```bash
# Interactive mode (recommended)
wst scaffold

# With parameters
wst scaffold --name my-api --technology typescript-nestjs --location projects/my-api

# Skip dependency installation
wst scaffold --name my-api --skip-deps

# Skip tests
wst scaffold --name my-api --skip-tests

# Force overwrite
wst scaffold --name my-api --force

# Verbose output
wst scaffold --name my-api --verbose
```

#### Output

Creates:
- Project directory structure
- `.kiro/specs/<project-name>/` directory
- `README.md` (if not present)
- Git repository (if not present)
- Installs dependencies (unless `--skip-deps`)
- Runs initial tests (unless `--skip-tests`)

---

### generate

Generate code from templates with placeholder replacement.

#### Syntax

```bash
wst generate [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--template` | `-t` | STRING | Template category/name |
| `--language` | `-l` | STRING | Target language |
| `--name` | `-n` | STRING | Name for generated code |
| `--output` | `-o` | PATH | Output file path |
| `--print` | `-p` | BOOL | Print to console instead of file |
| `--force` | `-f` | BOOL | Overwrite existing file |
| `--verbose` | `-v` | BOOL | Show detailed output |

#### Supported Templates

- `domain/entity` - Domain entity
- `domain/aggregate` - Aggregate root
- `domain/value-object` - Value object
- `application/service` - Application service
- `application/command` - Command handler
- `application/query` - Query handler
- `infrastructure/repository` - Repository implementation
- `infrastructure/adapter` - External adapter
- `interfaces/rest-controller` - REST controller
- `interfaces/cli-command` - CLI command

#### Supported Languages

- `TypeScript` / `ts`
- `Python` / `py`
- `Rust` / `rs`
- `Kotlin` / `kt`
- `Java` / `java`
- `Go` / `go`
- `PHP` / `php`
- `Dart` / `dart`

#### Name Placeholders

Generated code supports these placeholder variations:

| Placeholder | Example | Use Case |
|-------------|---------|----------|
| `{{Name}}` | `User` | PascalCase (classes, types) |
| `{{name}}` | `user` | lowercase (variables) |
| `{{NAME}}` | `USER` | UPPERCASE (constants) |
| `{{name-kebab}}` | `user-service` | kebab-case (URLs, files) |
| `{{name_snake}}` | `user_service` | snake_case (database, Python) |
| `{{NamePascal}}` | `UserService` | PascalCase (classes) |
| `{{nameCamel}}` | `userService` | camelCase (JavaScript, Java) |

#### Examples

```bash
# Interactive mode (recommended)
wst generate

# With parameters
wst generate --template domain/entity --language TypeScript --name User --output projects/my-api/src/domain/entities/user.entity.ts

# Print to console
wst generate --template domain/entity --language TypeScript --name User --print

# Force overwrite
wst generate --template domain/entity --language TypeScript --name User --output src/user.ts --force

# Verbose output
wst generate --template domain/entity --language TypeScript --name User --verbose
```

#### Output

- Generated code file with placeholder substitution
- Or console output if `--print` is specified
- Respects language-specific conventions

---

### test

Run tests across all projects and aggregate results.

#### Syntax

```bash
wst test [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--filter` | `-f` | PATTERN | Filter projects by name |
| `--verbose` | `-v` | BOOL | Show full test output |
| `--stop-on-failure` | | BOOL | Stop on first failure |
| `--coverage` | | BOOL | Generate coverage reports |
| `--json` | | BOOL | Output JSON report |
| `--output` | `-o` | PATH | Output report path |

#### Supported Technologies

- Node.js: `npm test`
- Rust: `cargo test`
- Go: `go test ./...`
- Python: `pytest` or `unittest`
- Gradle (Kotlin/Java): `./gradlew test`
- Maven: `mvn test`
- PHP: `phpunit`
- Flutter: `flutter test`

#### Examples

```bash
# Run all tests
wst test

# Filter by project name
wst test --filter api

# Verbose output
wst test --verbose

# Stop on first failure
wst test --stop-on-failure

# Generate coverage reports
wst test --coverage

# JSON output
wst test --json

# Custom output path
wst test --output reports/test-results.json

# Combined options
wst test --filter api --verbose --coverage --json --output reports/test-results.json
```

#### Output

- Console output with pass/fail counts
- JSON report (if `--json` specified)
- Coverage reports (if `--coverage` specified)
- Exit code 0 for success, 1 for failures

---

### lint

Run linters across all projects and aggregate results.

#### Syntax

```bash
wst lint [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--filter` | `-f` | PATTERN | Filter projects by name |
| `--fix` | | BOOL | Enable auto-fix mode |
| `--verbose` | `-v` | BOOL | Show full linter output |
| `--stop-on-failure` | | BOOL | Stop on first failure |
| `--json` | | BOOL | Output JSON report |
| `--output` | `-o` | PATH | Output report path |

#### Supported Linters

- Node.js: ESLint
- Rust: Clippy
- Go: golangci-lint or go vet
- Python: pylint, flake8, mypy
- Kotlin: ktlint
- Java: checkstyle
- PHP: php-cs-fixer or phpcs
- Flutter/Dart: dart analyze

#### Examples

```bash
# Run all linters
wst lint

# Auto-fix issues
wst lint --fix

# Filter by project name
wst lint --filter api

# Verbose output
wst lint --verbose

# Stop on first failure
wst lint --stop-on-failure

# JSON output
wst lint --json

# Custom output path
wst lint --output reports/lint-results.json

# Combined options
wst lint --filter api --fix --verbose --json --output reports/lint-results.json
```

#### Output

- Console output with issue counts
- JSON report (if `--json` specified)
- Auto-fixed files (if `--fix` specified)
- Exit code 0 for success, 1 for failures

---

### validate-schemas

Validate shared schemas and check for breaking changes.

#### Syntax

```bash
wst validate-schemas [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--path` | `-p` | PATH | Path to schemas (default: `shared/`) |
| `--check-breaking` | | BOOL | Check for breaking changes |
| `--generate-sdk` | | BOOL | Generate SDK guidance |
| `--verbose` | `-v` | BOOL | Show detailed output |
| `--json` | | BOOL | Output JSON report |
| `--output` | `-o` | PATH | Output report path |

#### Supported Schema Formats

- JSON Schema: `*.schema.json`
- OpenAPI: `*.openapi.yaml`, `*.openapi.yml`, `openapi.yaml`, `openapi.yml`
- GraphQL: `*.graphql`, `*.gql`
- Protocol Buffers: `*.proto`

#### Examples

```bash
# Validate all schemas in shared/
wst validate-schemas

# Validate specific path
wst validate-schemas --path shared/product-1/schemas

# Check for breaking changes
wst validate-schemas --check-breaking

# Generate SDK guidance
wst validate-schemas --generate-sdk

# Verbose output
wst validate-schemas --verbose

# JSON output
wst validate-schemas --json

# Custom output path
wst validate-schemas --output reports/schema-validation.json

# Combined options
wst validate-schemas --path shared/ --check-breaking --generate-sdk --verbose --json --output reports/schema-validation.json
```

#### Output

- Console output with validation results
- JSON report (if `--json` specified)
- Breaking change report (if `--check-breaking` specified)
- SDK generation guidance (if `--generate-sdk` specified)
- Exit code 0 for success, 1 for failures

---

### dataset-builder

Generate training datasets from workspace files for AI model fine-tuning.

#### Syntax

```bash
wst dataset-builder [TARGET_DIR] [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--output-dir` | `-o` | PATH | Output directory for generated files |
| `--config` | `-c` | PATH | Path to YAML or TOML configuration file |
| `--split-mode` | `-s` | BOOL | Enable split-mode output (three datasets) |
| `--verbose` | `-v` | BOOL | Show detailed progress information |

#### Output Files

**Combined mode (default):**
- `training-data.jsonl` - All training examples
- `unknown_report.json` - Report of unclassified content

**Split mode (`--split-mode`):**
- `shared.jsonl` - Shared knowledge
- `planner.jsonl` - Planning tasks
- `coder.jsonl` - Coding tasks
- `unknown_report.json` - Report of unclassified content

#### Examples

```bash
# Scan current workspace with default configuration
wst dataset-builder

# Scan specific directory
wst dataset-builder /path/to/workspace

# Use custom output directory
wst dataset-builder --output-dir ./output

# Use custom configuration file
wst dataset-builder --config dataset-config.yaml

# Enable split-mode (three separate datasets)
wst dataset-builder --split-mode

# Verbose output with progress details
wst dataset-builder --verbose

# Combined example
wst dataset-builder /path/to/workspace --output-dir ./datasets --config custom.yaml --split-mode --verbose
```

#### Configuration File (YAML)

```yaml
allowlist:
  - "custom-dir/"
blocklist:
  - "ignore-this/"
ignore_extensions:
  - ".tmp"
split_mode: true
```

#### Configuration File (TOML)

```toml
allowlist = ["custom-dir/"]
blocklist = ["ignore-this/"]
ignore_extensions = [".tmp"]
split_mode = true
```

---

### profile

Profile execution paths to identify performance bottlenecks.

#### Syntax

```bash
wst profile [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--workflow` | `-w` | STRING | Workflow to profile |
| `--output` | `-o` | PATH | Output directory for reports |
| `--duration` | `-d` | DURATION | Profiling duration (default: 10s) |
| `--sample-rate` | `-s` | NUMBER | Sample rate in samples/second (default: 99) |
| `--memory` | | BOOL | Enable memory profiling |
| `--baseline` | | BOOL | Record baseline metrics |
| `--version` | | STRING | Version tag for baseline |
| `--compare-baseline` | | STRING | Compare against baseline |
| `--list-baselines` | | BOOL | List all recorded baselines |
| `--show-baseline` | | STRING | Show baseline details |

#### Supported Workflows

- `generation` - Code generation workflow
- `validation` - Schema validation workflow
- `transformation` - Data transformation workflow
- `analysis` - Analysis workflow
- `all` - All workflows

#### Examples

```bash
# Profile a workflow
wst profile --workflow generation

# Profile with custom output name
wst profile --workflow generation --output profiling/reports/generation-v1

# Profile with specific duration
wst profile --workflow generation --duration 30s

# Profile with higher sample rate
wst profile --workflow generation --sample-rate 199

# Record baseline for comparison
wst profile --baseline --workflow generation --version v1.0.0

# Compare against baseline
wst profile --workflow generation --compare-baseline v1.0.0

# List all baselines
wst profile --list-baselines

# Show baseline details
wst profile --show-baseline v1.0.0
```

#### Output Files

- `<workflow>-profile.md` - Markdown summary report
- `<workflow>-profile.html` - Interactive HTML report
- `<workflow>-profile-flamegraph.svg` - Flamegraph visualization
- `<workflow>-profile-detailed.md` - Detailed metrics

---

### mcp

Run as an MCP (Model Context Protocol) server for AI assistant integration.

#### Syntax

```bash
wst mcp [OPTIONS]
```

#### Options

| Option | Short | Type | Description |
|--------|-------|------|-------------|
| `--port` | `-p` | NUMBER | Port to listen on (default: 3000) |
| `--host` | `-h` | STRING | Host to bind to (default: localhost) |
| `--verbose` | `-v` | BOOL | Show detailed output |

#### Examples

```bash
# Start MCP server on default port
wst mcp

# Start on custom port
wst mcp --port 8000

# Bind to all interfaces
wst mcp --host 0.0.0.0

# Verbose output
wst mcp --verbose

# Combined options
wst mcp --port 8000 --host 0.0.0.0 --verbose
```

#### Output

- Server listening on specified host and port
- MCP protocol messages
- Request/response logs (if `--verbose`)

---

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Command-line syntax error |
| 3 | Configuration error |
| 4 | File not found |
| 5 | Permission denied |
| 6 | Timeout |
| 127 | Command not found |

---

## Environment Variables

| Variable | Description |
|----------|-------------|
| `WST_CONFIG` | Path to configuration file |
| `WST_VERBOSE` | Enable verbose output (1/true) |
| `WST_JSON` | Output JSON format (1/true) |
| `WST_OUTPUT_DIR` | Default output directory |
| `WST_WORKSPACE_ROOT` | Workspace root directory |
| `RUST_LOG` | Logging level (debug, info, warn, error) |

### Examples

```bash
# Set configuration file
export WST_CONFIG=~/.wst/config.yaml

# Enable verbose output
export WST_VERBOSE=1

# Set output directory
export WST_OUTPUT_DIR=./reports

# Set logging level
export RUST_LOG=debug

# Run command with environment variables
WST_VERBOSE=1 WST_JSON=1 wst test
```

---

## Examples

### Complete Workflow

```bash
# 1. Create a new project
wst scaffold --name my-api --technology typescript-nestjs

# 2. Generate initial entities
wst generate --template domain/entity --language TypeScript --name User

# 3. Run tests
wst test --filter my-api

# 4. Lint the code
wst lint --filter my-api --fix

# 5. Validate schemas
wst validate-schemas

# 6. Generate training dataset
wst dataset-builder --split-mode

# 7. Profile for performance
wst profile --workflow generation --baseline --version v1.0.0
```

### CI/CD Integration

```bash
# Run all checks
wst test && wst lint && wst validate-schemas

# Generate reports
wst test --json --output reports/test-results.json
wst lint --json --output reports/lint-results.json
wst validate-schemas --json --output reports/schema-validation.json

# Profile and compare
wst profile --workflow generation --compare-baseline v1.0.0
```

### Development Workflow

```bash
# Watch mode (requires external tool like watchexec)
watchexec -e rs,toml 'wst test && wst lint'

# Auto-fix and test
wst lint --fix && wst test

# Generate and test
wst generate --template domain/entity --language TypeScript --name User && wst test
```

---

## See Also

- [README.md](../README.md) - Project overview
- [Installation Guide](./installation-guide.md) - Installation instructions
- [Getting Started Guide](../GETTING_STARTED.md) - Step-by-step setup
- [Configuration Guide](./configuration-guide.md) - Configuration options
