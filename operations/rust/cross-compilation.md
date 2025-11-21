# Cross-Compilation

## Overview

Cross-compilation allows building Rust binaries for platforms different from your development machine. This guide covers setting up targets, configuring linkers, and handling platform-specific code.

## Supported Targets

### Common Targets

**Linux**:
- `x86_64-unknown-linux-gnu` - Linux x86_64 (glibc)
- `x86_64-unknown-linux-musl` - Linux x86_64 (musl)
- `aarch64-unknown-linux-gnu` - Linux ARM64 (glibc)
- `aarch64-unknown-linux-musl` - Linux ARM64 (musl)
- `armv7-unknown-linux-gnueabihf` - Linux ARMv7 (hard float)

**macOS**:
- `x86_64-apple-darwin` - macOS Intel
- `aarch64-apple-darwin` - macOS Apple Silicon

**Windows**:
- `x86_64-pc-windows-msvc` - Windows x86_64 (MSVC)
- `x86_64-pc-windows-gnu` - Windows x86_64 (GNU)
- `i686-pc-windows-msvc` - Windows x86 (MSVC)

**WebAssembly**:
- `wasm32-unknown-unknown` - WebAssembly (no OS)
- `wasm32-wasi` - WebAssembly with WASI

**Embedded**:
- `thumbv7em-none-eabihf` - ARM Cortex-M4
- `riscv64gc-unknown-linux-gnu` - RISC-V 64-bit

### List All Targets

```bash
# Show installed targets
rustup target list

# Show all available targets
rustup target list --all
```

## Installing Targets

### Add a Target

```bash
# Add Linux ARM64 target
rustup target add aarch64-unknown-linux-gnu

# Add macOS Apple Silicon target
rustup target add aarch64-apple-darwin

# Add Windows target
rustup target add x86_64-pc-windows-gnu
```

### Remove a Target

```bash
rustup target remove aarch64-unknown-linux-gnu
```

## Building for Different Targets

### Basic Cross-Compilation

```bash
# Build for Linux ARM64
cargo build --target aarch64-unknown-linux-gnu --release

# Build for macOS Apple Silicon
cargo build --target aarch64-apple-darwin --release

# Build for Windows
cargo build --target x86_64-pc-windows-gnu --release
```

### Output Location

Binaries are placed in `target/<target>/release/`:

```bash
# Linux ARM64 binary
target/aarch64-unknown-linux-gnu/release/myapp

# macOS Apple Silicon binary
target/aarch64-apple-darwin/release/myapp

# Windows binary
target/x86_64-pc-windows-gnu/release/myapp.exe
```

## Linker Configuration

### Linux Targets

For Linux targets, you may need to install cross-compilation tools:

```bash
# Ubuntu/Debian - ARM64
sudo apt-get install gcc-aarch64-linux-gnu

# Ubuntu/Debian - ARMv7
sudo apt-get install gcc-arm-linux-gnueabihf

# Fedora - ARM64
sudo dnf install gcc-c++-aarch64-linux-gnu

# Fedora - ARMv7
sudo dnf install gcc-c++-arm-linux-gnueabihf
```

Configure linker in `.cargo/config.toml`:

```toml
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"

[target.armv7-unknown-linux-gnueabihf]
linker = "arm-linux-gnueabihf-gcc"
```

### macOS Targets

macOS cross-compilation requires Xcode:

```bash
# Install Xcode command line tools
xcode-select --install
```

For cross-compiling between Intel and Apple Silicon:

```bash
# On Intel Mac, build for Apple Silicon
cargo build --target aarch64-apple-darwin --release

# On Apple Silicon Mac, build for Intel
cargo build --target x86_64-apple-darwin --release
```

### Windows Targets

On Linux/macOS, cross-compile to Windows:

```bash
# Ubuntu/Debian
sudo apt-get install mingw-w64

# macOS
brew install mingw-w64
```

Configure linker in `.cargo/config.toml`:

```toml
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
```

## Using the `cross` Tool

For complex cross-compilation scenarios, use the `cross` tool:

```bash
# Install cross
cargo install cross

# Build using cross
cross build --target aarch64-unknown-linux-gnu --release

# Run tests on target
cross test --target aarch64-unknown-linux-gnu
```

The `cross` tool uses Docker to provide consistent build environments.

### Cross Configuration

Create `Cross.toml` for custom settings:

```toml
[build]
# Use pre-built Docker image
pre-build = ["apt-get update && apt-get install -y pkg-config"]

[target.aarch64-unknown-linux-gnu]
image = "ghcr.io/cross-rs/cross:aarch64-unknown-linux-gnu"
```

## Platform-Specific Code

### Conditional Compilation

Use `#[cfg(...)]` attributes for platform-specific code:

```rust
#[cfg(target_os = "linux")]
fn get_system_info() -> String {
    "Linux".to_string()
}

#[cfg(target_os = "macos")]
fn get_system_info() -> String {
    "macOS".to_string()
}

#[cfg(target_os = "windows")]
fn get_system_info() -> String {
    "Windows".to_string()
}

#[cfg(target_arch = "x86_64")]
fn get_arch() -> &'static str {
    "x86_64"
}

#[cfg(target_arch = "aarch64")]
fn get_arch() -> &'static str {
    "aarch64"
}
```

### Conditional Dependencies

In `Cargo.toml`:

```toml
[dependencies]
winapi = { version = "0.3", optional = true }

[target.'cfg(windows)'.dependencies]
winapi = { version = "0.3", features = ["winnt"] }

[target.'cfg(unix)'.dependencies]
libc = "0.2"
```

### Runtime Detection

Detect platform at runtime:

```rust
fn main() {
    println!("OS: {}", std::env::consts::OS);
    println!("ARCH: {}", std::env::consts::ARCH);
    println!("FAMILY: {}", std::env::consts::FAMILY);
}
```

## Testing Cross-Compiled Binaries

### Local Testing

Test on the actual target platform:

```bash
# Build for target
cargo build --target aarch64-unknown-linux-gnu --release

# Copy to target machine
scp target/aarch64-unknown-linux-gnu/release/myapp user@target-machine:/tmp/

# Run on target machine
ssh user@target-machine /tmp/myapp
```

### Docker Testing

Use Docker to test on different platforms:

```bash
# Build Docker image for testing
docker build -t myapp-test .

# Run tests in container
docker run --rm myapp-test cargo test
```

### QEMU Emulation

Use QEMU to emulate target architecture:

```bash
# Install QEMU
sudo apt-get install qemu-user-static

# Run binary with QEMU
qemu-aarch64-static target/aarch64-unknown-linux-gnu/release/myapp
```

## Common Issues and Solutions

### Linker Not Found

**Problem**: `error: linker 'aarch64-linux-gnu-gcc' not found`

**Solution**: Install cross-compilation tools:
```bash
sudo apt-get install gcc-aarch64-linux-gnu
```

### Linking Errors

**Problem**: `error: undefined reference to 'some_function'`

**Solution**: Ensure all dependencies are available for the target:
```bash
# Check available libraries
dpkg -l | grep aarch64
```

### Incompatible Dependencies

**Problem**: Dependency doesn't support target platform

**Solution**: Use conditional dependencies:
```toml
[target.'cfg(not(target_os = "windows"))'.dependencies]
unix-specific-crate = "1.0"
```

### Binary Size Issues

**Problem**: Cross-compiled binary is much larger

**Solution**: Enable stripping and optimization:
```toml
[profile.release]
strip = true
opt-level = "z"
lto = true
```

## Multi-Platform Build Script

Create a build script for multiple platforms:

```bash
#!/bin/bash

TARGETS=(
    "x86_64-unknown-linux-gnu"
    "aarch64-unknown-linux-gnu"
    "x86_64-apple-darwin"
    "aarch64-apple-darwin"
    "x86_64-pc-windows-gnu"
)

for target in "${TARGETS[@]}"; do
    echo "Building for $target..."
    cargo build --target "$target" --release
    
    if [ $? -eq 0 ]; then
        echo "✓ $target built successfully"
    else
        echo "✗ $target build failed"
    fi
done
```

## CI/CD Integration

### GitHub Actions

```yaml
name: Cross-Compile

on: [push]

jobs:
  build:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        target:
          - x86_64-unknown-linux-gnu
          - aarch64-unknown-linux-gnu
          - x86_64-pc-windows-gnu
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          target: ${{ matrix.target }}
      - run: cargo build --target ${{ matrix.target }} --release
```

### GitLab CI

```yaml
cross-compile:
  image: rust:latest
  script:
    - rustup target add aarch64-unknown-linux-gnu
    - cargo build --target aarch64-unknown-linux-gnu --release
  artifacts:
    paths:
      - target/aarch64-unknown-linux-gnu/release/
```

## Best Practices

1. **Test on Target Platform**: Always test cross-compiled binaries on actual target
2. **Use `cross` for Complex Scenarios**: Simplifies setup and ensures consistency
3. **Minimize Platform-Specific Code**: Keep code portable when possible
4. **Document Target Requirements**: List required tools and dependencies
5. **Automate in CI/CD**: Build for all targets automatically
6. **Version Binaries**: Include target in binary name (e.g., `myapp-aarch64`)
7. **Provide Checksums**: Help users verify downloaded binaries

## Related Documentation

- **[Build Configuration](build-configuration.md)** - Optimization settings
- **[CI/CD Pipelines](ci-cd-pipelines.md)** - Automated builds
- **[Packaging and Distribution](packaging-distribution.md)** - Distributing binaries

## Resources

- [rustup: Cross-compilation](https://rust-lang.github.io/rustup/cross-compilation.html)
- [cross-rs/cross](https://github.com/cross-rs/cross)
- [Cargo Book: Build Scripts](https://doc.rust-lang.org/cargo/build-scripts/)
- [Rust Platform Support](https://doc.rust-lang.org/nightly/rustc/platform-support.html)

