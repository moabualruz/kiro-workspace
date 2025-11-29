# Getting Started with Workspace Automation Tools

Welcome to the Workspace Automation Tools project! This guide will help you set up your development environment and understand the project structure.

## Table of Contents

1. [Quick Start (5 minutes)](#quick-start-5-minutes)
2. [Prerequisites](#prerequisites)
3. [Project Structure Overview](#project-structure-overview)
4. [Step-by-Step Setup](#step-by-step-setup)
5. [Verification Steps](#verification-steps)
6. [Common Development Tasks](#common-development-tasks)
7. [Navigating the Codebase](#navigating-the-codebase)
8. [Troubleshooting](#troubleshooting)

## Quick Start (5 minutes)

Want to get up and running quickly? Follow these steps to build and test the project in about 5 minutes:

### 1. Clone and Enter the Directory

```bash
git clone https://github.com/workspace/automation.git
cd automation
```

**Expected Output**: You're now in the automation directory.

### 2. Build the Project

```bash
cargo build --release
```

**Expected Output**:
```
   Compiling automation v0.1.0
    Finished release [optimized] target(s) in XX.XXs
```

### 3. Run Tests

```bash
cargo test
```

**Expected Output**:
```
running X tests

test result: ok. X passed; 0 failed; 0 ignored
```

### 4. Verify the Binary Works

```bash
# Run the binary with help flag
./target/release/wst --help
```

**Expected Output**: Help text showing available commands.

### 5. Check Code Quality

```bash
cargo clippy
cargo fmt -- --check
```

**Expected Output**: No warnings or errors.

**Congratulations!** You've successfully built and verified the Workspace Automation Tools. The binary is ready at `./target/release/wst`.

### Next Steps

- **For Development**: Continue with [Step-by-Step Setup](#step-by-step-setup) for detailed environment setup
- **For Usage**: See [Usage Examples](docs/usage-examples.md) for common use cases
- **For Configuration**: See [Configuration](docs/configuration.md) for available options
- **For Installation**: See [Installation Guides](docs/installation/) for platform-specific instructions

---

## Prerequisites

Before you begin, ensure you have the following installed:

### Required

- **Rust 1.75.0 or later**: Install from [rustup.rs](https://rustup.rs/)
  - The project uses a pinned Rust version in `rust-toolchain.toml`
  - Rustup will automatically use the correct version when you enter the project directory

- **Git**: For version control and cloning the repository
  - Windows: [Git for Windows](https://git-scm.com/download/win)
  - macOS: `brew install git`
  - Linux: `sudo apt-get install git` (Ubuntu/Debian)

- **Cargo**: Comes with Rust installation
  - Verify: `cargo --version`

### Optional but Recommended

- **Visual Studio Code** with Rust Analyzer extension
- **GitHub CLI** for easier repository management
- **Just** command runner for common tasks

### Platform-Specific Requirements

**Windows**:
- Visual Studio Build Tools with Windows SDK
- Or Visual Studio Community with C++ workload
- See [BUILD.md](BUILD.md) for detailed setup

**Linux**:
- Build essentials: `sudo apt-get install build-essential`
- Development headers: `sudo apt-get install libssl-dev pkg-config`

**macOS**:
- Xcode Command Line Tools: `xcode-select --install`
- Homebrew (optional): `/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"`

## Project Structure Overview

The Workspace Automation Tools project is organized into six primary modules:

```
automation/
├── src/
│   ├── lib.rs              # Library root - exports public API
│   ├── main.rs             # Binary entry point
│   ├── cli/                # CLI framework and command routing
│   ├── commands/           # Command implementations
│   ├── core/               # Core domain models and abstractions
│   ├── infrastructure/     # Infrastructure layer services
│   ├── utils/              # Shared utilities and helpers
│   └── deprecated/         # Deprecated code with migration paths
├── tests/                  # Integration tests
├── Cargo.toml              # Project manifest
├── Cargo.lock              # Dependency lock file
├── rust-toolchain.toml     # Pinned Rust version
├── clippy.toml             # Clippy configuration
├── README.md               # Project overview
├── CONTRIBUTING.md         # Contribution guidelines
├── MODULES.md              # Module documentation
└── ARCHITECTURE.md         # Architecture documentation
```

### Module Responsibilities

| Module | Purpose |
|--------|---------|
| **cli/** | Command-line interface framework and routing |
| **commands/** | Implementation of all CLI commands |
| **core/** | Core domain models and abstractions |
| **infrastructure/** | Infrastructure layer services (generation, metadata, governance, etc.) |
| **utils/** | Shared utilities (file system, command execution, formatting) |
| **deprecated/** | Deprecated code with clear migration paths |

For detailed module documentation, see [MODULES.md](MODULES.md).

## Step-by-Step Setup

### Step 1: Clone the Repository

```bash
# Clone the repository
git clone https://github.com/workspace/automation.git
cd automation

# Verify you're in the correct directory
pwd  # Should show: .../automation
```

**Expected Output**: You should see the project files listed.

### Step 2: Verify Rust Installation

```bash
# Check Rust version
rustc --version
# Expected: rustc 1.75.0 (or later)

# Check Cargo version
cargo --version
# Expected: cargo 1.75.0 (or later)

# Verify Rust toolchain
rustup show
# Should show: 1.75.0 as the active toolchain
```

**Expected Output**: Rust 1.75.0 or later installed and active.

### Step 3: Install Required Components

```bash
# Install required Rust components
rustup component add rustfmt clippy rust-src

# Verify components are installed
rustup component list | grep installed
# Should show: rustfmt-x86_64-unknown-linux-gnu (installed)
# Should show: clippy-x86_64-unknown-linux-gnu (installed)
```

**Expected Output**: All components installed successfully.

### Step 4: Build the Project

```bash
# Navigate to the automation directory (if not already there)
cd automation

# Build the project (debug mode)
cargo build

# This will:
# - Download dependencies
# - Compile the project
# - Generate the binary at target/debug/wst (or wst.exe on Windows)
```

**Expected Output**:
```
   Compiling automation v0.1.0
    Finished dev [unoptimized + debuginfo] target(s) in XX.XXs
```

**Troubleshooting**: If the build fails, see the [Troubleshooting](#troubleshooting) section.

### Step 5: Run Tests

```bash
# Run all tests
cargo test

# This will:
# - Compile the project in test mode
# - Run all unit and integration tests
# - Display test results
```

**Expected Output**:
```
running X tests

test result: ok. X passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### Step 6: Check Code Quality

```bash
# Run clippy (Rust linter)
cargo clippy

# Format code check
cargo fmt -- --check

# This will verify:
# - No clippy warnings
# - Code is properly formatted
```

**Expected Output**:
```
Checking automation v0.1.0
    Finished check [unoptimized + debuginfo] target(s) in XX.XXs
```

### Step 7: Build Release Binary

```bash
# Build optimized release binary
cargo build --release

# The binary will be at: target/release/wst (or wst.exe on Windows)
```

**Expected Output**:
```
   Compiling automation v0.1.0
    Finished release [optimized] target(s) in XX.XXs
```

## Verification Steps

After completing the setup, verify everything is working correctly:

### Verification 1: Binary Execution

```bash
# Run the binary with help flag
./target/debug/wst --help

# Expected output: Help text showing available commands
```

**Success Criteria**: Help text displays without errors.

### Verification 2: Command Availability

```bash
# Check available commands
./target/debug/wst --help | grep -E "^  [a-z]"

# Expected commands:
# - scaffold
# - generate
# - test
# - lint
# - validate-schemas
# - dataset-builder
# - mcp
```

**Success Criteria**: All expected commands are listed.

### Verification 3: Test Execution

```bash
# Run a specific test
cargo test test_scaffold_command

# Expected: Test passes
```

**Success Criteria**: Test passes without errors.

### Verification 4: Documentation Build

```bash
# Generate documentation
cargo doc --no-deps

# Open documentation in browser
# - Linux/macOS: open target/doc/automation/index.html
# - Windows: start target\doc\automation\index.html
```

**Success Criteria**: Documentation builds without warnings and displays correctly.

### Verification 5: Code Quality Checks

```bash
# Run all quality checks
cargo build
cargo clippy
cargo fmt -- --check
cargo test

# All should complete without errors
```

**Success Criteria**: All checks pass with zero warnings.

## Common Development Tasks

### Building the Project

```bash
# Debug build (faster compilation, slower execution)
cargo build

# Release build (slower compilation, faster execution)
cargo build --release

# Check without building
cargo check
```

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Run integration tests only
cargo test --test integration_test

# Run with coverage (requires cargo-tarpaulin)
cargo tarpaulin --out Html
```

### Code Formatting

```bash
# Format code
cargo fmt

# Check formatting without modifying
cargo fmt -- --check
```

### Linting

```bash
# Run clippy
cargo clippy

# Run clippy with auto-fix
cargo clippy --fix

# Run specific lint
cargo clippy -- -W clippy::pedantic
```

### Documentation

```bash
# Generate documentation
cargo doc --no-deps

# Generate documentation and open in browser
cargo doc --no-deps --open

# Check documentation tests
cargo test --doc
```

### Debugging

```bash
# Run with debug output
RUST_LOG=debug cargo run

# Run with backtrace on panic
RUST_BACKTRACE=1 cargo run

# Use debugger (requires rust-gdb or lldb)
rust-gdb ./target/debug/wst
```

## Navigating the Codebase

### Understanding Module Organization

The project follows a layered architecture:

```
┌─────────────────────────────────────────────────────────────┐
│                    lib.rs / main.rs                         │
└─────────────────────────────────────────────────────────────┘
         │                    │                    │
         ▼                    ▼                    ▼
    ┌────────┐          ┌──────────┐         ┌──────────┐
    │  CLI   │          │ Commands │         │  Core    │
    └────────┘          └──────────┘         └──────────┘
         │                    │                    │
         └────────┬───────────┘                    │
                  ▼                                │
         ┌──────────────────┐                     │
         │ Infrastructure   │◄────────────────────┘
         └──────────────────┘
                  │
                  ▼
         ┌──────────────────┐
         │     Utils        │
         └──────────────────┘
```

### Finding Code

**To find a specific command**:
1. Look in `src/commands/` for the command implementation
2. Check `src/cli/router.rs` for command routing
3. Review `src/cli/parser.rs` for argument parsing

**To find a domain model**:
1. Look in `src/core/` for the model definition
2. Check `src/core/mod.rs` for public exports
3. Review documentation in `MODULES.md`

**To find a service**:
1. Look in `src/infrastructure/` for the service
2. Check the relevant submodule (e.g., `generation/`, `metadata/`)
3. Review service interfaces and implementations

**To find a utility**:
1. Look in `src/utils/` for the utility function
2. Check `src/utils/mod.rs` for public exports
3. Review utility documentation

### Reading Code

**Start with**:
1. `src/main.rs` - Entry point
2. `src/lib.rs` - Public API
3. `src/cli/mod.rs` - CLI framework
4. `src/commands/mod.rs` - Command implementations

**Then explore**:
1. Specific modules based on your interest
2. Tests for usage examples
3. Documentation comments for detailed explanations

### Understanding Dependencies

**View dependency graph**:
```bash
# Show dependency tree
cargo tree

# Show dependency tree for specific package
cargo tree -p automation
```

**Check for circular dependencies**:
```bash
# Cargo will error if circular dependencies exist
cargo check
```

## Troubleshooting

### Build Failures

**Problem**: `error: linker 'cc' not found`

**Solution**:
- Linux: `sudo apt-get install build-essential`
- macOS: `xcode-select --install`
- Windows: Install Visual Studio Build Tools

**Problem**: `error: failed to fetch https://github.com/...`

**Solution**:
- Check internet connection
- Verify GitHub is accessible
- Try: `cargo update`

**Problem**: `error: could not compile 'automation'`

**Solution**:
- Update Rust: `rustup update`
- Clean build: `cargo clean && cargo build`
- Check Rust version: `rustc --version` (should be 1.75.0)

### Test Failures

**Problem**: `test result: FAILED`

**Solution**:
- Run specific test with output: `cargo test test_name -- --nocapture`
- Check test logs for error details
- Verify all dependencies are installed
- Try: `cargo clean && cargo test`

**Problem**: `error: test timed out`

**Solution**:
- Increase timeout: `cargo test -- --test-threads=1`
- Check for infinite loops in test code
- Verify system resources are available

### Runtime Issues

**Problem**: `error: command not found: wst`

**Solution**:
- Use full path: `./target/debug/wst`
- Or install globally: `cargo install --path .`
- Verify binary exists: `ls -la target/debug/wst`

**Problem**: `error: permission denied`

**Solution**:
- Make binary executable: `chmod +x target/debug/wst`
- Check file permissions: `ls -la target/debug/wst`

### Performance Issues

**Problem**: Build is very slow

**Solution**:
- Use release mode for faster execution: `cargo build --release`
- Check available disk space
- Verify system resources: `top` or `Task Manager`
- Try: `cargo clean && cargo build`

**Problem**: Tests are slow

**Solution**:
- Run specific test: `cargo test test_name`
- Use single thread: `cargo test -- --test-threads=1`
- Profile with: `cargo test -- --nocapture`

### Platform-Specific Issues

**Windows**:
- Use PowerShell or Git Bash (not cmd.exe)
- Ensure Visual Studio Build Tools are installed
- See [BUILD.md](BUILD.md) for detailed setup

**macOS**:
- Ensure Xcode Command Line Tools are installed
- Check for M1/M2 compatibility issues
- Verify architecture: `uname -m`

**Linux**:
- Ensure build-essential is installed
- Check for glibc compatibility
- Verify architecture: `uname -m`

## Basic Concepts and Terminology

Understanding these core concepts will help you navigate the codebase and contribute effectively:

### Core Concepts

**Workspace Automation Tools (WST)**
- A cross-platform CLI tool written in Rust for automating common workspace tasks
- Provides commands for scaffolding, code generation, testing, linting, and validation
- Designed for high performance and reliability across Windows, macOS, and Linux

**Layered Architecture**
- The project follows a clean architecture with distinct layers:
  - **CLI Layer**: Command-line interface and argument parsing
  - **Commands Layer**: Implementation of specific commands
  - **Core Layer**: Domain models and business logic
  - **Infrastructure Layer**: Services for generation, metadata, governance, etc.
  - **Utils Layer**: Shared utilities and helpers
- This separation ensures maintainability, testability, and extensibility

**Command Pattern**
- Each CLI command is implemented as a separate module in `src/commands/`
- Commands are registered in the CLI router and can be invoked from the command line
- Example: `wst scaffold --help` invokes the scaffold command

**Code Generation**
- The tool can generate code from templates and specifications
- Supports multiple languages and frameworks
- Uses metadata-driven approach for consistency

**Standards and Governance**
- The tool enforces coding standards and best practices
- Validates code against configurable standards
- Provides compliance reporting and exception management

### Key Terminology

| Term | Definition |
|------|-----------|
| **CLI** | Command-Line Interface - how users interact with the tool |
| **Command** | A specific action the tool can perform (e.g., scaffold, generate, test) |
| **Module** | A logical grouping of related code in the Rust project |
| **Trait** | A Rust language feature for defining shared behavior across types |
| **Service** | A component that provides specific functionality (e.g., generation service) |
| **Repository** | A pattern for abstracting data access and storage |
| **Middleware** | Code that processes requests/responses in the CLI pipeline |
| **Metadata** | Information about code structure, patterns, and standards |
| **Governance** | Rules and policies enforced by the tool |
| **Property-Based Testing** | Testing approach that validates properties across many inputs |

### How the Tool Works

1. **User Input**: User runs a command like `wst scaffold --template rust-cli`
2. **CLI Parsing**: The CLI parser extracts the command and arguments
3. **Command Routing**: The router finds the appropriate command handler
4. **Execution**: The command executes its logic using services and utilities
5. **Output**: Results are formatted and displayed to the user

### Common Workflows

**Scaffolding a New Project**
```bash
wst scaffold --template rust-cli --name my-project
```
Creates a new project with the specified template.

**Generating Code**
```bash
wst generate --from spec.yaml --output src/
```
Generates code based on a specification file.

**Running Quality Checks**
```bash
wst quality-checks --path src/
```
Validates code against standards and best practices.

**Validating Structure**
```bash
wst validate-structure --project-root .
```
Ensures project structure complies with standards.

---

## Next Steps

After completing setup:

### Installation and Usage

- **[Installation Guides](docs/installation/)** - Platform-specific installation instructions
  - [Linux Installation](docs/installation/linux-installation.md)
  - [macOS Installation](docs/installation/macos-installation.md)
  - [Windows Installation](docs/installation/windows-installation.md)

- **[Usage Examples](docs/usage-examples.md)** - Common use cases and examples

- **[Configuration Guide](docs/configuration.md)** - Available configuration options

### Development and Architecture

1. **Read the Documentation**:
   - [MODULES.md](MODULES.md) - Understand module organization
   - [ARCHITECTURE.md](ARCHITECTURE.md) - Learn system design
   - [CONTRIBUTING.md](CONTRIBUTING.md) - Understand contribution process

2. **Explore the Code**:
   - Start with `src/main.rs` and `src/lib.rs`
   - Review a simple command implementation
   - Study the module structure

3. **Make Your First Contribution**:
   - Find a good first issue
   - Follow the contribution guidelines
   - Submit a pull request

4. **Join the Community**:
   - Check GitHub Discussions
   - Ask questions in issues
   - Share your ideas and feedback

## Getting Help

If you encounter issues:

1. **Check the Troubleshooting section** above
2. **Review [CONTRIBUTING.md](CONTRIBUTING.md)** for development guidelines
3. **Check [MODULES.md](MODULES.md)** for module documentation
4. **Search GitHub Issues** for similar problems
5. **Ask in GitHub Discussions** for help

## Quick Reference

### Essential Commands

```bash
# Setup
cargo build
cargo test

# Development
cargo check              # Quick syntax check
cargo fmt               # Format code
cargo clippy            # Lint code
cargo doc --open        # View documentation

# Testing
cargo test              # Run all tests
cargo test test_name    # Run specific test
cargo test -- --nocapture  # Show test output

# Building
cargo build             # Debug build
cargo build --release   # Release build
cargo install --path .  # Install globally
```

### Useful Shortcuts

```bash
# Create alias for common commands
alias cb="cargo build"
alias ct="cargo test"
alias cc="cargo check"
alias cf="cargo fmt"
alias cl="cargo clippy"

# Or use just (if installed)
just build
just test
just check
```

---

**Document Version**: 1.0.0  
**Last Updated**: November 22, 2025  
**Status**: Active

For more information, see [README.md](README.md) and [MODULES.md](MODULES.md).
