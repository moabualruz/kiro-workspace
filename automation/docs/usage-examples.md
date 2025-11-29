# Usage Examples

This guide provides practical examples of the most common use cases for the Workspace Automation Tools (WST). Each example is complete and ready to copy-paste into your terminal.

## Table of Contents

1. [Example 1: Display Help and Version Information](#example-1-display-help-and-version-information)
2. [Example 2: Build the Project](#example-2-build-the-project)
3. [Example 3: Run Tests](#example-3-run-tests)
4. [Example 4: Check Code Quality](#example-4-check-code-quality)
5. [Example 5: Generate Documentation](#example-5-generate-documentation)

---

## Example 1: Display Help and Version Information

### Description

This example demonstrates how to get help information about the tool and check its version. This is useful when you want to see available commands or verify that the tool is installed correctly.

### Command

```bash
wst --help
```

### Expected Output

```
Workspace Automation Tools

USAGE:
    wst [OPTIONS] <COMMAND>

OPTIONS:
    -h, --help       Print help information
    -V, --version    Print version information

COMMANDS:
    scaffold         Scaffold a new project from a template
    generate         Generate code from specifications
    test             Run tests and validate code
    lint             Check code quality and style
    validate-structure    Validate project structure
    quality-checks   Run comprehensive quality checks
    mcp              Run as MCP server
    help             Print this message or the help of the given subcommand(s)
```

### Explanation

- `wst --help` displays all available commands and global options
- `wst <command> --help` displays help for a specific command
- The tool provides comprehensive help for all commands and options
- Use this when you're unsure about available commands or their usage

### Related Commands

```bash
# Check version
wst --version

# Get help for a specific command
wst scaffold --help
wst generate --help
wst test --help
```

---

## Example 2: Build the Project

### Description

This example shows how to build the Workspace Automation Tools from source. Building is necessary when you want to compile the tool locally or after making changes to the code.

### Command

```bash
# Build in debug mode (faster compilation, slower execution)
cargo build

# Build in release mode (slower compilation, faster execution)
cargo build --release
```

### Expected Output

```
   Compiling automation v0.1.0 (/path/to/automation)
    Finished dev [unoptimized + debuginfo] target(s) in 5.23s
```

Or for release:

```
   Compiling automation v0.1.0 (/path/to/automation)
    Finished release [optimized] target(s) in 45.12s
```

### Explanation

- `cargo build` compiles the project in debug mode
- Debug builds are faster to compile but slower to execute
- `cargo build --release` compiles with optimizations for production use
- Release builds take longer to compile but run much faster
- The binary is created at:
  - Debug: `target/debug/wst` (or `wst.exe` on Windows)
  - Release: `target/release/wst` (or `wst.exe` on Windows)

### Verification

After building, verify the binary works:

```bash
# For debug build
./target/debug/wst --version

# For release build
./target/release/wst --version
```

---

## Example 3: Run Tests

### Description

This example demonstrates how to run the test suite. Tests are essential for ensuring code quality and catching bugs before they reach production.

### Command

```bash
# Run all tests
cargo test

# Run tests with output displayed
cargo test -- --nocapture

# Run a specific test
cargo test test_name

# Run tests in a specific module
cargo test --lib module_name

# Run integration tests only
cargo test --test '*'
```

### Expected Output

```
running 42 tests

test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.34s
```

### Explanation

- `cargo test` compiles and runs all tests in the project
- Tests include unit tests, integration tests, and property-based tests
- `--nocapture` shows println! output from tests
- Tests validate correctness properties and ensure the tool works as expected
- All tests should pass before committing code

### Common Test Patterns

```bash
# Run tests matching a pattern
cargo test cli_

# Run tests with specific features
cargo test --features "feature1,feature2"

# Run tests with backtrace on failure
RUST_BACKTRACE=1 cargo test

# Run tests with debug logging
RUST_LOG=debug cargo test
```

---

## Example 4: Check Code Quality

### Description

This example shows how to check code quality using linting and formatting tools. Code quality checks ensure the codebase follows consistent standards and best practices.

### Command

```bash
# Run clippy (Rust linter)
cargo clippy

# Check code formatting
cargo fmt -- --check

# Run both checks
cargo clippy && cargo fmt -- --check

# Auto-fix formatting issues
cargo fmt
```

### Expected Output

For clippy:
```
Checking automation v0.1.0
    Finished check [unoptimized + debuginfo] target(s) in 3.45s
```

For formatting check:
```
# No output means all files are properly formatted
```

### Explanation

- `cargo clippy` runs the Rust linter to catch common mistakes and style issues
- `cargo fmt -- --check` verifies code is properly formatted
- `cargo fmt` automatically formats code to match project standards
- All code must pass these checks before being committed
- These tools help maintain consistent code quality across the project

### Pre-commit Workflow

```bash
# Before committing, run all quality checks
cargo fmt
cargo clippy
cargo test
```

---

## Example 5: Generate Documentation

### Description

This example demonstrates how to generate and view the project documentation. Documentation is automatically generated from code comments and helps developers understand the codebase.

### Command

```bash
# Generate documentation
cargo doc --no-deps

# Generate documentation and open in browser
cargo doc --no-deps --open

# Generate documentation for all dependencies
cargo doc

# Check documentation tests
cargo test --doc
```

### Expected Output

```
   Documenting automation v0.1.0
    Finished dev [unoptimized + debuginfo] target(s) in 8.23s
```

Then the documentation opens in your default browser.

### Explanation

- `cargo doc` generates HTML documentation from code comments
- `--no-deps` generates only documentation for this project (faster)
- `--open` automatically opens the documentation in your browser
- Documentation is generated from doc comments (lines starting with `///`)
- The generated documentation is placed in `target/doc/`

### Viewing Documentation

The documentation includes:
- Module structure and organization
- Public API documentation
- Examples and usage patterns
- Links between related items

Access the documentation at: `target/doc/automation/index.html`

---

## Next Steps

After exploring these examples:

1. **Read the Getting Started Guide**: See [Getting Started](../GETTING_STARTED.md) for detailed setup instructions
2. **Explore Installation Guides**: See [Installation Guides](installation/) for platform-specific instructions
3. **Review Configuration Options**: See [Configuration](configuration.md) for available settings
4. **Check the Architecture**: See [Architecture Documentation](../ARCHITECTURE.md) for system design details

## Common Workflows

### Development Workflow

```bash
# 1. Make changes to code
# 2. Format code
cargo fmt

# 3. Run linter
cargo clippy

# 4. Run tests
cargo test

# 5. Build release binary
cargo build --release

# 6. Commit changes
git commit -m "Description of changes"
```

### Debugging Workflow

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Run with backtrace on panic
RUST_BACKTRACE=1 cargo run

# Run specific test with output
cargo test test_name -- --nocapture
```

### Performance Optimization Workflow

```bash
# Build release binary
cargo build --release

# Run benchmarks (if available)
cargo bench

# Profile with perf (Linux)
perf record ./target/release/wst <command>
perf report
```

## Troubleshooting

### Command Not Found

If you get "command not found: wst", use the full path:

```bash
./target/debug/wst --help
# or
./target/release/wst --help
```

Or install globally:

```bash
cargo install --path .
wst --help
```

### Build Failures

If the build fails:

```bash
# Clean and rebuild
cargo clean
cargo build

# Update dependencies
cargo update
cargo build

# Check Rust version
rustc --version
# Should be 1.75.0 or later
```

### Test Failures

If tests fail:

```bash
# Run with output
cargo test -- --nocapture

# Run specific test
cargo test failing_test_name -- --nocapture

# Check for environment issues
cargo clean
cargo test
```

---

**Last Updated**: November 29, 2025  
**Status**: Active

For more information, see [Getting Started](../GETTING_STARTED.md) and [README](../README.md).
