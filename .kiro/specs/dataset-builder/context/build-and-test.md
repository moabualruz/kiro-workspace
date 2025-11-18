# Dataset Builder - Build and Test Instructions

## Critical: Always Use WSL for Building and Testing

Due to Windows linker issues with the native Rust toolchain, **always use WSL (Windows Subsystem for Linux)** for building and testing the automation tools.

## Build Process

### Using the Build Script (Recommended)

```bash
# From WSL, navigate to the automation directory
cd /mnt/d/work/Kiro\ Workspace/automation

# Debug build (faster, for development)
bash build-windows.sh

# Release build (optimized, for production)
bash build-windows.sh --release

# Clean build
bash build-windows.sh --clean --release
```

### Manual Build Commands

```bash
# From WSL
cd /mnt/d/work/Kiro\ Workspace/automation

# Debug build
cargo build --target x86_64-pc-windows-gnu

# Release build
cargo build --release --target x86_64-pc-windows-gnu
```

### Output Locations

- **Debug build**: `target/x86_64-pc-windows-gnu/debug/wst.exe`
- **Release build**: `target/x86_64-pc-windows-gnu/release/wst.exe`

## Testing Process

### Running Tests in WSL

```bash
# From WSL
cd /mnt/d/work/Kiro\ Workspace/automation

# Run all tests
cargo test --target x86_64-pc-windows-gnu

# Run specific module tests
cargo test --target x86_64-pc-windows-gnu scanner

# Run tests with output
cargo test --target x86_64-pc-windows-gnu -- --nocapture

# Run tests and save output to log
cargo test --target x86_64-pc-windows-gnu 2>&1 | tee logs/test-results.log
```

### Test Output Logging

Always log test output to files for easier analysis:

```bash
# Create logs directory if it doesn't exist
mkdir -p logs

# Run tests with logging
cargo test --target x86_64-pc-windows-gnu 2>&1 | tee logs/test-results-$(date +%Y%m%d-%H%M%S).log
```

## Why WSL?

### Advantages

- ✅ Avoids Windows linker issues with MSVC toolchain
- ✅ Faster compilation than native Windows
- ✅ Produces native Windows `.exe` files
- ✅ More reliable build environment
- ✅ Access to Linux tooling during development

### Common Windows Build Issues

Native Windows builds often fail with:

```
error: linking with `link.exe` failed: exit code: 1
= note: link: extra operand 'file.o'
```

This is due to PATH conflicts or MSVC toolchain issues. WSL cross-compilation avoids these problems entirely.

## Prerequisites (One-Time Setup)

If WSL build environment is not set up:

```bash
# Launch WSL
wsl

# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Add Windows target
rustup target add x86_64-pc-windows-gnu

# Install MinGW-w64 cross-compiler
sudo apt update
sudo apt install -y mingw-w64
```

## Quick Reference

| Task | Command |
|------|---------|
| Debug build | `bash build-windows.sh` |
| Release build | `bash build-windows.sh --release` |
| Clean build | `bash build-windows.sh --clean` |
| Run all tests | `cargo test --target x86_64-pc-windows-gnu` |
| Run module tests | `cargo test --target x86_64-pc-windows-gnu <module_name>` |
| Check syntax | `cargo check --target x86_64-pc-windows-gnu` |

## Important Notes

1. **Never use native Windows cargo commands** - they will fail with linker errors
2. **Always specify the target** - `--target x86_64-pc-windows-gnu`
3. **Use WSL paths** - `/mnt/d/work/Kiro\ Workspace/automation`
4. **Log test output** - tests produce verbose output, always log to files
5. **Read BUILD.md** - comprehensive build documentation in `automation/BUILD.md`

## Troubleshooting

### "cargo: command not found"

```bash
source $HOME/.cargo/env
```

### "error: linker `x86_64-w64-mingw32-gcc` not found"

```bash
sudo apt install mingw-w64
```

### Slow builds

Copy project to WSL native filesystem:

```bash
cp -r /mnt/d/work/Kiro\ Workspace ~/kiro-workspace
cd ~/kiro-workspace/automation
```

## References

- Full build documentation: `automation/BUILD.md`
- Build script: `automation/build-windows.sh`
- Cargo configuration: `automation/Cargo.toml`
