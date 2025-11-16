# Build Instructions

This document describes how to set up your development environment and build the workspace tools.

## Prerequisites

- Rust 1.70 or later
- Git

## Environment Setup

### Windows

1. **Install Rust**
   ```powershell
   # Download and run rustup-init.exe from https://rustup.rs/
   # Or use winget:
   winget install Rustlang.Rustup
   ```

2. **Install Visual Studio Build Tools**
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools
   ```

3. **Install Windows SDK** (if not already included)
   - Open Visual Studio Installer
   - Modify your installation
   - Under "Individual components", ensure these are checked:
     - MSVC v143 - VS 2022 C++ x64/x86 build tools
     - Windows 11 SDK (10.0.22621.0) or Windows 10 SDK

4. **Configure Environment**
   
   For each PowerShell session where you want to build:
   ```powershell
   # Import Visual Studio Developer environment
   & "C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64
   ```
   
   Or use the "Developer PowerShell for VS 2022" from Start Menu.

### Linux

1. **Install Rust**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Install Build Dependencies**
   
   Ubuntu/Debian:
   ```bash
   sudo apt update
   sudo apt install build-essential pkg-config libssl-dev
   ```
   
   Fedora/RHEL:
   ```bash
   sudo dnf install gcc pkg-config openssl-devel
   ```
   
   Arch:
   ```bash
   sudo pacman -S base-devel openssl
   ```

### macOS

1. **Install Rust**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Install Xcode Command Line Tools**
   ```bash
   xcode-select --install
   ```

## Building

All platforms use the same cargo commands:

### Debug Build

```bash
cd automation
cargo build
```

Binary location: `target/debug/wst` (or `wst.exe` on Windows)

### Release Build

```bash
cd automation
cargo build --release
```

Binary location: `target/release/wst` (or `wst.exe` on Windows)

### Clean Build

```bash
cd automation
cargo clean
cargo build --release
```

## Testing

### Run All Tests

```bash
cd automation
cargo test
```

### Run Specific Test Module

```bash
cd automation
cargo test scanner
```

### Run Tests with Output

```bash
cd automation
cargo test -- --nocapture
```

### Run Integration Tests Only

```bash
cd automation
cargo test --test integration_tests
```

## Code Quality

### Check Code (Fast Syntax Check)

```bash
cd automation
cargo check
```

### Run Linter

```bash
cd automation
cargo clippy
```

### Auto-fix Linting Issues

```bash
cd automation
cargo clippy --fix --allow-dirty
```

### Format Code

```bash
cd automation
cargo fmt
```

## Installation

### Install Locally

```bash
cd automation
cargo install --path .
```

This installs the `wst` binary to `~/.cargo/bin/` (or `%USERPROFILE%\.cargo\bin\` on Windows).

Make sure this directory is in your PATH.

### Verify Installation

```bash
wst --version
```

## Troubleshooting

### Windows: "cannot open input file 'kernel32.lib'"

**Solution**: You need to run builds from a Visual Studio Developer environment.

Use one of these methods:
- Open "Developer PowerShell for VS 2022" from Start Menu
- Run: `& "C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64`

### Windows: "linking with `link.exe` failed"

**Solution**: Ensure Windows SDK is installed via Visual Studio Installer.

### Linux: "error: linker `cc` not found"

**Solution**: Install build tools:
```bash
sudo apt install build-essential  # Ubuntu/Debian
sudo dnf install gcc              # Fedora/RHEL
```

### macOS: "xcrun: error: invalid active developer path"

**Solution**: Install Xcode Command Line Tools:
```bash
xcode-select --install
```

### "cargo: command not found"

**Solution**: Ensure Rust is installed and in your PATH:
```bash
source $HOME/.cargo/env  # Linux/macOS
# Or restart your terminal
```

## Cross-Compilation

### Build for Different Targets

```bash
# List available targets
rustup target list

# Add a target
rustup target add x86_64-unknown-linux-gnu

# Build for specific target
cargo build --release --target x86_64-unknown-linux-gnu
```

### Common Targets

- Windows x64: `x86_64-pc-windows-msvc`
- Linux x64: `x86_64-unknown-linux-gnu`
- Linux ARM64: `aarch64-unknown-linux-gnu`
- macOS x64: `x86_64-apple-darwin`
- macOS ARM64 (M1/M2): `aarch64-apple-darwin`

## Performance Tips

### Faster Builds

1. **Use release mode for final builds only**
   - Debug builds are much faster to compile
   - Use debug builds during development

2. **Incremental compilation** (enabled by default)
   - Subsequent builds are faster
   - Run `cargo clean` only when necessary

3. **Parallel compilation** (automatic)
   - Cargo uses all CPU cores by default

### Faster Linking (Linux/macOS)

Install `lld` or `mold` linker:

```bash
# Ubuntu/Debian
sudo apt install lld

# Add to .cargo/config.toml:
[target.x86_64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=lld"]
```

## Documentation

### Generate Documentation

```bash
cd automation
cargo doc --no-deps --open
```

This generates and opens the API documentation in your browser.

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Build and Test

on: [push, pull_request]

jobs:
  build:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    
    steps:
      - uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true
      
      - name: Build
        run: |
          cd automation
          cargo build --release
      
      - name: Test
        run: |
          cd automation
          cargo test
      
      - name: Upload Binary
        uses: actions/upload-artifact@v3
        with:
          name: wst-${{ matrix.os }}
          path: automation/target/release/wst*
```

## Additional Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/master/)
