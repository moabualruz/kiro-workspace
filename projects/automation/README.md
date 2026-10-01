# Automation Tools

This directory contains cross-platform automation tools for common workspace tasks.

## Overview

The workspace tools are written in Rust and compiled to native binaries for maximum performance and cross-platform compatibility. They work on Windows, Linux, and macOS (both x64 and ARM).

## Installation

### Prerequisites

- **Rust 1.70+**: Install from [rustup.rs](https://rustup.rs/)
- **Windows**: Visual Studio Build Tools with Windows SDK (see [BUILD.md](BUILD.md))
- **Linux**: Build essentials (`build-essential` on Ubuntu/Debian)
- **macOS**: Xcode Command Line Tools

### Build from Source

```bash
# Navigate to automation directory
cd automation

# Build (debug)
cargo build

# Build (release)
cargo build --release

# The binary will be at:
# - Debug: target/debug/wst (or wst.exe on Windows)
# - Release: target/release/wst (or wst.exe on Windows)
```

### Install Globally

```bash
cd automation
cargo install --path .
```

This installs `wst` to `~/.cargo/bin/` (ensure it's in your PATH).

### Pre-built Binaries

Download pre-built binaries from the releases page (if available):

- Windows x64: `wst-windows-x64.exe`
- Linux x64: `wst-linux-x64`
- Linux ARM64: `wst-linux-arm64`
- macOS x64: `wst-macos-x64`
- macOS ARM64 (M1/M2): `wst-macos-arm64`

### Environment Setup

**Windows**: Run builds from Visual Studio Developer PowerShell, or run:

```powershell
& "C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64
```

**Linux/macOS**: No special setup required after installing Rust.

See [BUILD.md](BUILD.md) for detailed environment setup and troubleshooting.

## Legacy PowerShell Scripts

⚠️ **Deprecated**: The original PowerShell scripts have been moved to `legacy-powershell/` and are maintained for reference only.

All functionality is now provided by the cross-platform Rust CLI tool. The PowerShell scripts will not receive updates or bug fixes.

See [`legacy-powershell/README.md`](legacy-powershell/README.md) for more information.

## Quick Links

- **[Documentation Index](DOCUMENTATION_INDEX.md)** - Complete index of all documentation and guides
- **[Getting Started Guide](GETTING_STARTED.md)** - Step-by-step setup instructions for new developers
- **[Module Documentation](MODULES.md)** - Detailed documentation of all modules and their responsibilities
- **[Architecture Documentation](ARCHITECTURE.md)** - System architecture and design decisions
- **[Contributing Guidelines](CONTRIBUTING.md)** - How to contribute to the project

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
- Creates `.ai/specs/<project-name>/` directory structure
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
- Rust: `cargo test` (this crate's own suite talks to loopback provider fakes only and refuses to run unless `WORKSPACE_TOOLS_TEST_SANDBOX=offline-provider-loopback-v1` is exported, as CI does)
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
- Protocol Buffers: protoc (<https://grpc.io/docs/protoc-installation/>)

### 6. dataset-builder

Generate training datasets from workspace files for AI model fine-tuning.

**Usage:**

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

**Options:**

- `[TARGET_DIR]`: Optional target directory to scan (defaults to current workspace)
- `-o, --output-dir <PATH>`: Output directory for generated files (defaults to target directory)
- `-c, --config <PATH>`: Path to YAML or TOML configuration file
- `-s, --split-mode`: Enable split-mode output (three separate dataset files)
- `-v, --verbose`: Show detailed progress information

**Features:**

- Recursive directory scanning with allowlist/blocklist filtering
- Automatic file classification based on directory structure
- Instruction-response pair generation for each file
- JSONL format output suitable for AI model training
- Unknown content reporting for unclassified files
- Configurable via YAML or TOML files
- Split-mode support for specialized model training (shared, planner, coder)
- UTF-8 encoding with proper handling of non-ASCII characters
- Graceful error handling for unreadable files
- Security constraints (no file execution, no symlink following)

**Output Files:**

Combined mode (default):

- `training-data.jsonl`: All training examples in JSONL format
- `unknown_report.json`: Report of unclassified directories and files

Split mode (`--split-mode`):

- `shared.jsonl`: Shared knowledge (best practices, boilerplates, templates)
- `planner.jsonl`: Planning tasks (requirements, design, analysis)
- `coder.jsonl`: Coding tasks (examples, implementations)
- `unknown_report.json`: Report of unclassified directories and files

**Default Directory Classification:**

Allowlisted directories (scanned and included):

- `boilerplates/` → Boilerplate files
- `language_ecosystem_boilerplate_templates/` → Framework templates
- `best-practices/` → Best practice documents
- `automated_workspace_population/` → Workspace setup rules
- `.ai/specs/` → Design analysis examples
- `rust-auto-correction/` → Auto-correction logic
- `examples/` → Code examples
- `templates/` → File templates
- `docs/analysis/` → Design analysis documents

Blocklisted directories (completely ignored):

- `.ai/hooks/` → Agent hooks (not for training)
- `projects/` → Project code (not for training)

Ignored file extensions:

- `.log`, `.lock`, `.exe`, `.dll`, `.o`, `.so`
- `.png`, `.jpg`, `.jpeg`, `.gif`, `.zip`

**Configuration File Example (YAML):**

```yaml
# Custom allowlist (overrides defaults)
allowlist:
  - "custom-dir/"
  - "another-dir/"

# Custom blocklist (overrides defaults)
blocklist:
  - "ignore-this/"

# Custom ignored extensions (overrides defaults)
ignore_extensions:
  - ".tmp"
  - ".bak"

# Enable split-mode output
split_mode: true

# Custom classification rules
classification_rules:
  - pattern: "/custom-dir/"
    file_type: "boilerplate"

# Custom instruction templates
instruction_templates:
  boilerplate: "Custom instruction for {path}"
```

**Configuration File Example (TOML):**

```toml
# Custom allowlist
allowlist = ["custom-dir/", "another-dir/"]

# Custom blocklist
blocklist = ["ignore-this/"]

# Custom ignored extensions
ignore_extensions = [".tmp", ".bak"]

# Enable split-mode output
split_mode = true

# Custom classification rules
[[classification_rules]]
pattern = "/custom-dir/"
file_type = "boilerplate"

# Custom instruction templates
[instruction_templates]
boilerplate = "Custom instruction for {path}"
```

**Dataset Entry Format:**

Each line in the JSONL file is a JSON object with the following structure:

```json
{
  "id": "a1b2c3d4e5f6...",
  "timestamp": "2024-11-16T12:34:56.789Z",
  "path": "boilerplates/rust-axum/src/main.rs",
  "type": "boilerplate",
  "instruction": "Generate files following the boilerplate conventions shown in: boilerplates/rust-axum/src/main.rs",
  "response": "// Full file content here...",
  "metadata": {
    "language": "rs",
    "folder": "src",
    "full_path": "boilerplates/rust-axum/src/main.rs",
    "category": "boilerplate"
  },
  "dataset_category": "shared"
}
```

**Note:** The `dataset_category` field is only present when split-mode is enabled.

**Split-Mode Categories:**

When `--split-mode` is enabled, files are categorized into three datasets:

- **Shared** (`shared.jsonl`): Universal knowledge applicable to both planning and coding
  - Best practices, boilerplates, framework templates, file templates, workspace rules

- **Planner** (`planner.jsonl`): Requirements analysis, design, and architecture
  - Design analysis examples, design documents, requirements specifications

- **Coder** (`coder.jsonl`): Implementation patterns and code transformations
  - Code examples, auto-correction logic, implementation guides

Unknown files are excluded from all datasets.

**Use Cases:**

1. **Fine-tuning AI models** on workspace-specific patterns and conventions
2. **Creating training datasets** for code generation models
3. **Building knowledge bases** from documentation and examples
4. **Training specialized models** for different AI agent roles (planner vs. coder)
5. **Documenting workspace structure** and file organization

**Security Features:**

- No file execution or code evaluation
- No dynamic module loading
- No network access
- Symbolic links are not followed
- All paths validated to be within workspace root
- Large file warnings (> 10 MB)
- All content treated as plain text

### 7. profile

Profile execution paths to identify performance bottlenecks and track performance improvements.

**Usage:**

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
```

**Options:**

- `-w, --workflow <WORKFLOW>`: Workflow to profile (generation, validation, transformation, analysis, all)
- `-o, --output <PATH>`: Output directory for profiling reports
- `-d, --duration <DURATION>`: Profiling duration (default: 10s)
- `-s, --sample-rate <RATE>`: Sample rate in samples/second (default: 99)
- `--memory`: Enable memory profiling
- `--baseline`: Record baseline metrics
- `--version <VERSION>`: Version tag for baseline
- `--compare-baseline [VERSION]`: Compare against baseline
- `--list-baselines`: List all recorded baselines
- `--show-baseline <VERSION>`: Show baseline details

**Features:**

- Automatic flamegraph visualization generation
- Bottleneck identification (functions consuming >5% of total time)
- Top-10 functions ranking by CPU time
- Baseline recording and comparison for regression detection
- Detailed profiling reports with optimization recommendations
- Memory profiling support
- Multiple workflow profiling

**Output Files:**

- `<workflow>-profile.md`: Markdown summary report
- `<workflow>-profile.html`: Interactive HTML report
- `<workflow>-profile-flamegraph.svg`: Flamegraph visualization
- `<workflow>-profile-detailed.md`: Detailed metrics and recommendations

**Quick Start:**

```bash
# 1. Profile a workflow
cargo run --release -- profile --workflow generation

# 2. View the report
open profiling/reports/generation-profile.html

# 3. View the flamegraph
open profiling/reports/generation-profile-flamegraph.svg

# 4. Record baseline
cargo run --release -- profile --baseline --workflow generation --version v1.0.0

# 5. Make optimizations and compare
cargo run --release -- profile --workflow generation --compare-baseline v1.0.0
```

**Documentation:**

- [Profiling Setup Guide](docs/profiling-setup-guide.md) - Installation and configuration
- [Profiling Usage Guide](docs/profiling-usage-guide.md) - How to profile workflows and interpret reports
- [Profiling Troubleshooting](docs/profiling-troubleshooting.md) - Common issues and solutions
- [Profiling Best Practices](docs/profiling-best-practices.md) - Optimization strategies and recommendations

**Requirements:**

- Linux, macOS, or WSL2 (Windows native support limited)
- `perf` tool installed
- `flamegraph` tool installed
- See [Profiling Setup Guide](docs/profiling-setup-guide.md) for installation instructions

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

### Profiling Workflows for Performance Optimization

```bash
# 1. Profile a workflow to identify bottlenecks
wst profile --workflow generation --duration 30s

# 2. Review the generated report
cat profiling/reports/generation-profile.md

# 3. Record baseline for future comparisons
wst profile --baseline --workflow generation --version v1.0.0

# 4. Implement optimizations based on recommendations

# 5. Compare performance after optimization
wst profile --workflow generation --compare-baseline v1.0.0

# 6. Track performance over time
wst profile --baseline --workflow generation --version v1.1.0
```

**Profiling Workflow:**

1. **Profile** - Collect execution metrics
2. **Analyze** - Identify bottlenecks (>5% of total time)
3. **Visualize** - Generate flamegraph and reports
4. **Optimize** - Implement recommended improvements
5. **Verify** - Compare against baseline to measure impact
6. **Track** - Record baseline for regression detection

See [Profiling Usage Guide](docs/profiling-usage-guide.md) for detailed examples.

### Generating Training Datasets

```bash
# Generate dataset from current workspace
wst dataset-builder --verbose

# Generate dataset with custom configuration
wst dataset-builder --config dataset-config.yaml --output-dir ./datasets

# Generate split-mode datasets for specialized models
wst dataset-builder --split-mode --verbose

# Generate dataset from external directory
wst dataset-builder /path/to/workspace --output-dir ./output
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
    curl -L https://github.com/moabualruz/workspace-tools/releases/latest/download/wst-linux-x64 -o wst
    chmod +x wst

- name: Run Tests
  run: ./wst test
```

## Output Files

All scripts generate timestamped JSON reports:

- `test-results-YYYYMMDD-HHMMSS.json`: Test results
- `lint-results-YYYYMMDD-HHMMSS.json`: Linting results
- `schema-validation-YYYYMMDD-HHMMSS.json`: Schema validation results

The dataset-builder command generates:

- `training-data.jsonl` (combined mode): All training examples
- `shared.jsonl` (split mode): Shared knowledge dataset
- `planner.jsonl` (split mode): Planning tasks dataset
- `coder.jsonl` (split mode): Coding tasks dataset
- `unknown_report.json`: Report of unclassified content

These reports can be parsed for further analysis or integration with other tools.

## Snapshot Testing

The workspace includes a comprehensive snapshot-based regression testing system for the `wst` CLI tool. This system enables developers to capture, compare, and approve test outputs with minimal manual assertions.

### Quick Start

```bash
# Write a snapshot test
#[test]
fn test_scaffold_command() {
    let output = run_command("scaffold", &["--name", "test-api"]);
    assert_snapshot!("scaffold_output", output);
}

# Run tests
cargo test

# Review snapshot changes
cargo insta review

# Approve snapshots
cargo insta accept
```

### Features

- **Automatic Capture**: Capture CLI output, generated files, and directory structures
- **Normalization**: Automatically normalize timestamps, UUIDs, and paths
- **Approval Workflow**: Interactive review and approval of snapshot changes
- **CI/CD Integration**: GitHub Actions and GitLab CI examples included
- **Performance**: < 10% overhead vs. current tests
- **Security**: Built-in normalization for sensitive data

### Documentation

- [Snapshot Testing Guide](docs/snapshot-testing-guide.md)
- [API Reference](docs/snapshot-testing-api-reference.md)
- [Normalization Guide](docs/snapshot-testing-normalization-guide.md)
- [Approval Workflow](docs/snapshot-approval-workflow.md)
- [CI/CD Integration](docs/ci-cd-integration-guide.md)
- [Release Notes](RELEASE_NOTES_SNAPSHOT_TESTING.md)
- [Upgrade Guide](UPGRADE_GUIDE_SNAPSHOT_TESTING.md)

### Examples

See [tests/examples/](tests/examples/) for complete examples:

- `snapshot_basic_example.rs` - Basic snapshot testing
- `snapshot_file_example.rs` - File snapshot testing
- `snapshot_directory_example.rs` - Directory snapshot testing
- `snapshot_normalization_example.rs` - Custom normalization
- `snapshot_approval_example.rs` - Approval workflow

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
