# Automation Tools

This directory contains cross-platform automation tools for common workspace tasks.

## Overview

The workspace tools are written in Rust and compiled to native binaries for maximum performance and cross-platform compatibility. They work on Windows, Linux, and macOS (both x64 and ARM).

## Installation

### Option 1: Build from Source (Recommended)

```bash
# Navigate to automation directory
cd automation

# Build for your platform
cargo build --release

# The binary will be at: target/release/wst (or wst.exe on Windows)

# Optional: Install globally
cargo install --path .
```

### Option 2: Use Pre-built Binaries

Download pre-built binaries from the releases page (if available) for your platform:
- Windows x64: `wst-windows-x64.exe`
- Linux x64: `wst-linux-x64`
- Linux ARM64: `wst-linux-arm64`
- macOS x64: `wst-macos-x64`
- macOS ARM64 (M1/M2): `wst-macos-arm64`

### Cross-Platform Build

To build for multiple platforms:

```bash
# Install cross-compilation targets
rustup target add x86_64-unknown-linux-gnu
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin
rustup target add x86_64-pc-windows-gnu
rustup target add aarch64-unknown-linux-gnu

# Build for specific target
cargo build --release --target x86_64-unknown-linux-gnu
```

## Legacy PowerShell Scripts

⚠️ **Deprecated**: The original PowerShell scripts have been moved to `legacy-powershell/` and are maintained for reference only.

All functionality is now provided by the cross-platform Rust CLI tool. The PowerShell scripts will not receive updates or bug fixes.

See [`legacy-powershell/README.md`](legacy-powershell/README.md) for more information.

## Usage

The tool is invoked using the `wst` command (Workspace Tools).

```bash
wst <command> [options]
```

### Global Options

- `--help, -h`: Show help information
- `--version, -V`: Show version information

### MCP Server Mode

The tool can run as an MCP (Model Context Protocol) server for AI assistant integration:

```bash
wst mcp --port 3000
```

See [`MCP.md`](MCP.md) for detailed MCP documentation and integration examples.

## Available Commands

### 1. scaffold

Scaffold a new project from a boilerplate.

**Usage:**

```bash
# Interactive mode (recommended)
wst scaffold

# With parameters
wst scaffold --name my-api --technology typescript-nestjs --location projects/my-api

# Skip dependency installation
wst scaffold --name my-api --skip-deps

# Skip initial tests
wst scaffold --skip-tests
```

**Options:**
- `-n, --name <NAME>`: Project name (kebab-case recommended)
- `-t, --technology <TECH>`: Technology/boilerplate to use
- `-l, --location <PATH>`: Target location relative to workspace root
- `--skip-deps`: Skip dependency installation
- `--skip-tests`: Skip initial test run

**Features:**
- Interactive technology selection from available boilerplates
- Project name and location prompts
- Automatic placeholder replacement ({{PROJECT_NAME}}, etc.)
- Creates `.kiro/specs/<project-name>/` directory structure
- Initializes git repository
- Installs dependencies based on detected technology
- Optional initial test run
- Generates README if not present

### 2. generate

Generate code from templates with placeholder replacement.

**Usage:**

```bash
# Interactive mode (recommended)
wst generate

# With parameters
wst generate --template domain/entity --language TypeScript --name User --output projects/my-api/src/domain/entities/user.entity.ts

# Print to console instead of file
wst generate --template domain/entity --language TypeScript --name User --print
```

**Options:**
- `-t, --template <TYPE>`: Template category/name (e.g., "domain/entity")
- `-l, --language <LANG>`: Target language (Kotlin, TypeScript, Python, etc.)
- `-n, --name <NAME>`: Name for the generated code (e.g., "User")
- `-o, --output <PATH>`: Output file path relative to workspace root
- `--print`: Print to console instead of file

**Features:**
- Interactive template type and language selection
- Name variation generation (PascalCase, camelCase, kebab-case, snake_case)
- Language-specific code generation
- Output to file or console

**Supported Name Placeholders:**
- `{{Name}}`: Original name (e.g., "User")
- `{{name}}`: Lowercase (e.g., "user")
- `{{NAME}}`: Uppercase (e.g., "USER")
- `{{name-kebab}}`: Kebab case (e.g., "user-entity")
- `{{name_snake}}`: Snake case (e.g., "user_entity")
- `{{NamePascal}}`: Pascal case (e.g., "User")
- `{{nameCamel}}`: Camel case (e.g., "user")

### 3. test

Run tests across all projects and aggregate results.

**Usage:**

```bash
# Run all tests
wst test

# Filter by project name
wst test --filter api

# Verbose output
wst test --verbose

# Stop on first failure
wst test --stop-on-failure
```

**Options:**
- `-f, --filter <PATTERN>`: Filter projects by name
- `-v, --verbose`: Show full test output
- `--stop-on-failure`: Stop on first test failure

**Features:**
- Automatic project discovery under `projects/`
- Technology detection (Node.js, Rust, Go, Python, Java, PHP, Flutter)
- Test framework detection per technology
- Aggregated results with pass/fail counts
- Detailed JSON report generation
- Appropriate exit codes (0 for success, 1 for failures)

**Supported Technologies:**
- Node.js: `npm test`
- Rust: `cargo test`
- Go: `go test ./...`
- Python: `pytest` or `unittest`
- Gradle (Kotlin/Java): `./gradlew test`
- Maven: `mvn test`
- PHP: `phpunit`
- Flutter: `flutter test`

### 4. lint

Run linters across all projects and aggregate results.

**Usage:**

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
```

**Options:**
- `-f, --filter <PATTERN>`: Filter projects by name
- `--fix`: Enable auto-fix mode
- `-v, --verbose`: Show full linter output
- `--stop-on-failure`: Stop on first linting failure

**Features:**
- Automatic project discovery
- Linter detection per technology
- Auto-fix support where available
- Aggregated results
- Detailed JSON report generation

**Supported Linters:**
- Node.js: ESLint
- Rust: Clippy
- Go: golangci-lint or go vet
- Python: pylint, flake8, mypy
- Kotlin: ktlint
- Java: checkstyle
- PHP: php-cs-fixer or phpcs
- Flutter/Dart: dart analyze

### 5. validate-schemas

Validate shared schemas and check for breaking changes.

**Usage:**

```bash
# Validate all schemas in shared/
wst validate-schemas

# Validate specific path
wst validate-schemas --path shared/product-1/schemas

# Check for breaking changes
wst validate-schemas --check-breaking

# Generate SDK
wst validate-schemas --generate-sdk

# Verbose output
wst validate-schemas --verbose
```

**Options:**
- `-p, --path <PATH>`: Path to schemas (default: `shared/`)
- `--check-breaking`: Check for breaking changes (not yet implemented)
- `--generate-sdk`: Generate SDK from schemas (guidance only)
- `-v, --verbose`: Show detailed validation output

**Features:**
- Automatic schema discovery
- Multi-format support (JSON Schema, OpenAPI, GraphQL, Protocol Buffers)
- Syntax validation
- Breaking change detection (planned)
- SDK generation guidance
- Detailed JSON report generation

**Supported Schema Formats:**
- JSON Schema: `*.schema.json`
- OpenAPI: `*.openapi.yaml`, `*.openapi.yml`, `openapi.yaml`, `openapi.yml`
- GraphQL: `*.graphql`, `*.gql`
- Protocol Buffers: `*.proto`

**Validation Tools (optional but recommended):**
- JSON Schema: ajv-cli
- OpenAPI: `npm install -g @apidevtools/swagger-cli`
- GraphQL: `npm install -g graphql-schema-linter`
- Protocol Buffers: protoc (https://grpc.io/docs/protoc-installation/)

## Common Workflows

### Creating a New Project

```bash
# 1. Scaffold the project
wst scaffold

# 2. Generate initial entities
wst generate --template domain/entity --language TypeScript --name User

# 3. Run tests
wst test --filter my-project

# 4. Lint the code
wst lint --filter my-project --fix
```

### Validating All Projects

```bash
# Run all checks
wst test
wst lint
wst validate-schemas
```

### CI/CD Integration

The tool can be integrated into CI/CD pipelines:

```yaml
# Example GitHub Actions workflow
- name: Install Rust
  uses: actions-rs/toolchain@v1
  with:
    toolchain: stable

- name: Build workspace tools
  run: |
    cd automation
    cargo build --release

- name: Run Tests
  run: ./automation/target/release/wst test

- name: Run Linters
  run: ./automation/target/release/wst lint

- name: Validate Schemas
  run: ./automation/target/release/wst validate-schemas
```

Or use pre-built binaries:

```yaml
- name: Download wst
  run: |
    curl -L https://github.com/your-org/workspace-tools/releases/latest/download/wst-linux-x64 -o wst
    chmod +x wst

- name: Run Tests
  run: ./wst test
```

## Output Files

All scripts generate timestamped JSON reports:

- `test-results-YYYYMMDD-HHMMSS.json`: Test results
- `lint-results-YYYYMMDD-HHMMSS.json`: Linting results
- `schema-validation-YYYYMMDD-HHMMSS.json`: Schema validation results

These reports can be parsed for further analysis or integration with other tools.

## Requirements

- Rust 1.70+ (for building from source)
- Git (for project scaffolding)
- Technology-specific tools (npm, cargo, go, python, etc.) for respective projects
- Optional validation tools for enhanced schema validation

## Platform Support

The tool is tested and supported on:

- **Windows**: x64, ARM64
- **Linux**: x64 (glibc), ARM64 (glibc)
- **macOS**: x64 (Intel), ARM64 (Apple Silicon M1/M2)

## Troubleshooting

### Build Issues

If you encounter build errors:

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

### Missing Tools

The tool will gracefully handle missing tools and provide installation instructions where applicable.

### Permission Issues

Ensure you have write permissions to the workspace directory and subdirectories.

On Unix-like systems, you may need to make the binary executable:

```bash
chmod +x target/release/wst
```

## Contributing

When adding new scripts:

1. Follow the existing naming convention
2. Include color-coded output (Success, Error, Info, Warning)
3. Support both interactive and parameter-based modes
4. Generate JSON reports for automation
5. Provide clear error messages and installation guidance
6. Update this README with usage instructions

## Future Enhancements

- Breaking change detection for schemas
- Automatic SDK generation from schemas
- Dependency update automation
- Code coverage aggregation
- Performance benchmarking
- Security vulnerability scanning
