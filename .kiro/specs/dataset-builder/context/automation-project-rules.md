# Automation Project Rules

## Project Location

The automation project is located at: `automation/`

This is a Rust project that builds the `wst` (Workspace Tools) CLI binary.

## Build Environment

### ALWAYS Use WSL for Building and Testing

**This is non-negotiable.** Native Windows builds fail with linker errors.

### Why WSL?

The Windows MSVC linker has PATH conflicts that cause build failures:

```
error: linking with `link.exe` failed: exit code: 1
= note: link: extra operand 'file.o'
```

WSL cross-compilation to Windows targets avoids these issues entirely.

## Build Commands

### Using the Build Script (Recommended)

```bash
# From WSL
cd /mnt/d/work/Kiro\ Workspace/automation

# Debug build
bash build-windows.sh

# Release build
bash build-windows.sh --release

# Clean build
bash build-windows.sh --clean --release
```

### Manual Build

```bash
# From WSL
cd /mnt/d/work/Kiro\ Workspace/automation

# Always specify the Windows target
cargo build --target x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

## Test Commands

### Running Tests

```bash
# From WSL
cd /mnt/d/work/Kiro\ Workspace/automation

# Run all tests
cargo test --target x86_64-pc-windows-gnu

# Run specific module tests
cargo test --target x86_64-pc-windows-gnu scanner
cargo test --target x86_64-pc-windows-gnu config
cargo test --target x86_64-pc-windows-gnu models

# Run tests with output
cargo test --target x86_64-pc-windows-gnu -- --nocapture
```

### Test Output Logging

Tests produce verbose output. Always log to files:

```bash
# Create logs directory
mkdir -p logs

# Run tests with logging
cargo test --target x86_64-pc-windows-gnu 2>&1 | tee logs/test-results.log

# Run specific module tests with logging
cargo test --target x86_64-pc-windows-gnu scanner 2>&1 | tee logs/scanner-tests.log
```

## Code Verification

### Syntax and Type Checking

Use `cargo check` for fast syntax verification without building:

```bash
# From WSL
cargo check --target x86_64-pc-windows-gnu
```

### Using getDiagnostics Tool

When implementing code, use the `getDiagnostics` tool to check for errors:

```rust
// Check specific files
getDiagnostics(["automation/src/commands/dataset_builder/scanner.rs"])
```

This is faster than running cargo and provides immediate feedback.

## Output Locations

### Build Artifacts

- Debug: `target/x86_64-pc-windows-gnu/debug/wst.exe`
- Release: `target/x86_64-pc-windows-gnu/release/wst.exe`

### Test Logs

- Store in: `automation/logs/`
- Add to `.gitignore`: `logs/` and `*.log`

## Common Mistakes to Avoid

### ❌ DON'T: Use native Windows cargo commands

```powershell
# This will fail with linker errors
cargo build
cargo test
```

### ❌ DON'T: Forget the target specification

```bash
# This will try to build for Linux, not Windows
cargo build
```

### ❌ DON'T: Run tests without logging

```bash
# Output is too verbose for terminal
cargo test --target x86_64-pc-windows-gnu
```

### ✅ DO: Use WSL with proper target

```bash
# From WSL
cd /mnt/d/work/Kiro\ Workspace/automation
bash build-windows.sh
cargo test --target x86_64-pc-windows-gnu 2>&1 | tee logs/test-results.log
```

## Prerequisites (One-Time Setup)

If WSL environment is not configured:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Add Windows target
rustup target add x86_64-pc-windows-gnu

# Install MinGW cross-compiler
sudo apt update
sudo apt install -y mingw-w64
```

## Documentation References

- **Complete build guide**: `automation/BUILD.md`
- **Build script**: `automation/build-windows.sh`
- **Project README**: `automation/README.md`
- **Cargo config**: `automation/Cargo.toml`

## Task Execution Guidelines

When implementing tasks for the automation project:

1. **Always read** `.kiro/specs/dataset-builder/context/build-and-test.md` first
2. **Use WSL** for all build and test operations
3. **Log test output** to files in `automation/logs/`
4. **Use getDiagnostics** for quick syntax checking
5. **Reference BUILD.md** for troubleshooting

## Summary

- ✅ Use WSL for building and testing
- ✅ Always specify `--target x86_64-pc-windows-gnu`
- ✅ Use `bash build-windows.sh` for builds
- ✅ Log test output to files
- ✅ Use getDiagnostics for quick checks
- ❌ Never use native Windows cargo commands
- ❌ Never forget the target specification
- ❌ Never run tests without logging
