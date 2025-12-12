# RiceCoder Installation Scripts Summary

**Date**: December 9, 2025

**Status**: Complete ✅

**Purpose**: Comprehensive OS-specific installation scripts for compiling and installing RiceCoder from source.

---

## Overview

Three platform-specific installation scripts have been created to automate the build and installation process for RiceCoder across Linux, macOS, and Windows.

### Scripts Created

| Script | Platform | Shell | Location |
|--------|----------|-------|----------|
| `install.sh` | Linux, macOS | Bash | `scripts/install.sh` |
| `install.ps1` | Windows | PowerShell | `scripts/install.ps1` |
| `install.bat` | Windows | CMD | `scripts/install.bat` |

### Documentation Created

| Document | Purpose | Location |
|----------|---------|----------|
| `INSTALLATION.md` | Comprehensive installation guide | `INSTALLATION.md` |
| `INSTALL_QUICK_REFERENCE.md` | Quick reference for all platforms | `INSTALL_QUICK_REFERENCE.md` |
| `INSTALLATION_SCRIPTS_SUMMARY.md` | This document | `INSTALLATION_SCRIPTS_SUMMARY.md` |

---

## Script Features

### Common Features (All Platforms)

✅ **Prerequisite Checking**
- Verifies Rust, Cargo, and Git installation
- Checks for required build tools
- Provides clear error messages with installation links

✅ **Rust Toolchain Management**
- Automatically updates Rust to latest stable
- Ensures compatibility with project requirements

✅ **Build Management**
- Supports both release and debug builds
- Configurable build verbosity
- Parallel compilation with fallback for low-memory systems

✅ **Installation**
- Copies compiled binaries to installation directory
- Installs configuration files
- Installs documentation
- Optional binary stripping (Linux/macOS)

✅ **Verification**
- Verifies installation success
- Counts installed binaries
- Provides clear feedback on installation status

✅ **PATH Management**
- Suggests PATH updates
- Provides platform-specific instructions
- Warns if binaries not in PATH

✅ **Comprehensive Logging**
- Color-coded output (info, success, error, warning)
- Clear progress indicators
- Detailed error messages

### Linux/macOS Specific (`install.sh`)

**Features:**
- Detects OS (Linux/macOS) and architecture (x86_64, aarch64)
- Supports custom installation prefix (default: `~/.local`)
- Bash-compatible with error handling
- Automatic binary stripping for smaller size
- Shell-agnostic (works with bash, zsh, sh)

**Options:**
```bash
./scripts/install.sh [OPTIONS]

--prefix PATH       Installation prefix (default: ~/.local)
--release           Build in release mode (default)
--debug             Build in debug mode
--no-strip          Don't strip binaries
--verbose           Show verbose output
--help              Show help message
```

**Installation Locations:**
- Binaries: `$PREFIX/bin/`
- Config: `$PREFIX/etc/ricecoder/`
- Docs: `$PREFIX/share/doc/ricecoder/`

### Windows PowerShell Specific (`install.ps1`)

**Features:**
- Detects Windows architecture (x86_64, aarch64)
- Supports custom installation prefix (default: `$env:LOCALAPPDATA\ricecoder`)
- PowerShell 5.0+ compatible
- MSVC compiler detection
- Colored output with Unicode symbols

**Options:**
```powershell
.\scripts\install.ps1 [OPTIONS]

-Prefix PATH       Installation prefix (default: $env:LOCALAPPDATA\ricecoder)
-Release           Build in release mode (default)
-Debug             Build in debug mode
-Verbose           Show verbose output
-Help              Show help message
```

**Installation Locations:**
- Binaries: `$PREFIX\bin\`
- Config: `$PREFIX\etc\ricecoder\`
- Docs: `$PREFIX\share\doc\ricecoder\`

### Windows CMD Specific (`install.bat`)

**Features:**
- Detects Windows architecture (x86_64, aarch64)
- Supports custom installation prefix (default: `%LOCALAPPDATA%\ricecoder`)
- CMD.exe compatible (Windows 7+)
- MSVC compiler detection
- Batch-compatible error handling

**Options:**
```cmd
scripts\install.bat [OPTIONS]

--prefix PATH       Installation prefix (default: %LOCALAPPDATA%\ricecoder)
--release           Build in release mode (default)
--debug             Build in debug mode
--verbose           Show verbose output
--help              Show help message
```

**Installation Locations:**
- Binaries: `%PREFIX%\bin\`
- Config: `%PREFIX%\etc\ricecoder\`
- Docs: `%PREFIX%\share\doc\ricecoder\`

---

## Usage Examples

### Linux Installation

```bash
# Standard installation to ~/.local
cd ricecoder
chmod +x scripts/install.sh
./scripts/install.sh

# Install to /usr/local
./scripts/install.sh --prefix /usr/local

# Debug build with verbose output
./scripts/install.sh --debug --verbose

# Release build without stripping
./scripts/install.sh --no-strip
```

### macOS Installation

```bash
# Standard installation to ~/.local
cd ricecoder
chmod +x scripts/install.sh
./scripts/install.sh

# Install to /usr/local
./scripts/install.sh --prefix /usr/local

# Debug build
./scripts/install.sh --debug
```

### Windows PowerShell Installation

```powershell
# Standard installation to AppData
cd ricecoder
.\scripts\install.ps1

# Install to Program Files
.\scripts\install.ps1 -Prefix "C:\Program Files\ricecoder"

# Debug build with verbose output
.\scripts\install.ps1 -Debug -Verbose

# Show help
.\scripts\install.ps1 -Help
```

### Windows CMD Installation

```cmd
# Standard installation to AppData
cd ricecoder
scripts\install.bat

# Install to Program Files
scripts\install.bat --prefix "C:\Program Files\ricecoder"

# Debug build
scripts\install.bat --debug

# Show help
scripts\install.bat --help
```

---

## Installation Flow

All scripts follow this standardized flow:

```
1. Parse Command Line Arguments
   ↓
2. Check Prerequisites (Rust, Cargo, Git, Build Tools)
   ↓
3. Update Rust Toolchain
   ↓
4. Build RiceCoder (Release or Debug)
   ↓
5. Install Binaries
   ↓
6. Install Configuration Files
   ↓
7. Install Documentation
   ↓
8. Verify Installation
   ↓
9. Update PATH (with instructions)
   ↓
10. Print Summary
```

---

## Prerequisites by Platform

### Linux

**Required:**
- Rust 1.70+ (from https://rustup.rs/)
- Git
- Build tools: `gcc`, `make`, `pkg-config`
- Development headers: `libssl-dev`, `libffi-dev`

**Installation:**
```bash
# Ubuntu/Debian
sudo apt-get install -y build-essential pkg-config libssl-dev libffi-dev

# Fedora/RHEL
sudo dnf install -y gcc make pkg-config openssl-devel libffi-devel

# Arch
sudo pacman -S base-devel pkg-config openssl
```

### macOS

**Required:**
- Rust 1.70+ (from https://rustup.rs/)
- Git
- Xcode Command Line Tools

**Installation:**
```bash
xcode-select --install
```

### Windows

**Required:**
- Rust 1.70+ (from https://rustup.rs/)
- Git
- Visual Studio Build Tools or MSVC Compiler
- Windows 10/11

**Installation:**
1. Download Visual Studio Build Tools from https://visualstudio.microsoft.com/downloads/
2. Select "Desktop development with C++" workload
3. Install

---

## Configuration

### Configuration File Locations

**Linux/macOS:**
- Project: `.ricecoder/config.yaml`
- User: `~/.ricecoder/config.yaml`
- System: `/etc/ricecoder/config.yaml`

**Windows:**
- Project: `.ricecoder\config.yaml`
- User: `%APPDATA%\ricecoder\config.yaml`
- System: `C:\ProgramData\ricecoder\config.yaml`

### Example Configuration

```yaml
# Theme settings
theme:
  name: "dark"
  colors:
    primary: "#007acc"
    secondary: "#6a9955"

# Keybindings
keybindings:
  quit: "q"
  help: "?"
  execute: "Enter"

# Performance
performance:
  max_workers: 4
  timeout_ms: 30000

# Logging
logging:
  level: "info"
  format: "json"
```

### Environment Variables

Override configuration with environment variables:

```bash
# Linux/macOS
export RICECODER_THEME=dark
export RICECODER_LOG_LEVEL=debug

# Windows (PowerShell)
$env:RICECODER_THEME = "dark"
$env:RICECODER_LOG_LEVEL = "debug"

# Windows (CMD)
set RICECODER_THEME=dark
set RICECODER_LOG_LEVEL=debug
```

---

## Verification

### Check Installation

```bash
# All platforms
ricecoder --version
ricecoder --help
```

### Run Tests

```bash
cd ricecoder
cargo test --release
```

### Run Benchmarks

```bash
cd ricecoder
cargo bench
```

---

## Troubleshooting

### Common Issues

| Issue | Cause | Solution |
|-------|-------|----------|
| **Rust not found** | Rust not installed | Install from https://rustup.rs/ |
| **Build fails** | Outdated Rust | Run `rustup update` |
| **Command not found** | Not in PATH | Add installation directory to PATH |
| **Permission denied** | Binary not executable | Run `chmod +x ~/.local/bin/ricecoder*` |
| **MSVC not found** | Build tools not installed | Install Visual Studio Build Tools |
| **Out of memory** | Insufficient resources | Reduce jobs: `cargo build --release -j 2` |

### Build Failures

**"Linker error" (Linux):**
```bash
# Ubuntu/Debian
sudo apt-get install -y build-essential pkg-config libssl-dev

# Fedora/RHEL
sudo dnf install -y gcc make pkg-config openssl-devel

# Arch
sudo pacman -S base-devel pkg-config openssl
```

**"Out of memory":**
```bash
cargo build --release -j 2
```

### Runtime Issues

**"Command not found":**

Linux/macOS:
```bash
export PATH="$HOME/.local/bin:$PATH"
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
```

Windows (PowerShell):
```powershell
[Environment]::SetEnvironmentVariable(
    "PATH",
    "$env:PATH;$env:LOCALAPPDATA\ricecoder\bin",
    "User"
)
```

---

## Uninstallation

### Linux/macOS

```bash
# Remove binaries
rm -f ~/.local/bin/ricecoder*

# Remove configuration
rm -rf ~/.ricecoder

# Remove documentation
rm -rf ~/.local/share/doc/ricecoder
```

### Windows (PowerShell)

```powershell
# Remove binaries
Remove-Item -Path "$env:LOCALAPPDATA\ricecoder\bin" -Recurse -Force

# Remove configuration
Remove-Item -Path "$env:APPDATA\ricecoder" -Recurse -Force

# Remove documentation
Remove-Item -Path "$env:LOCALAPPDATA\ricecoder\share" -Recurse -Force
```

### Windows (CMD)

```cmd
# Remove binaries
rmdir /s /q "%LOCALAPPDATA%\ricecoder\bin"

# Remove configuration
rmdir /s /q "%APPDATA%\ricecoder"

# Remove documentation
rmdir /s /q "%LOCALAPPDATA%\ricecoder\share"
```

---

## Advanced Usage

### Custom Build Flags

```bash
# Build with specific features
cargo build --release --features "feature1,feature2"

# Build with optimizations
RUSTFLAGS="-C target-cpu=native" cargo build --release

# Build with debug symbols
cargo build --release --debug-assertions
```

### Cross-Compilation

```bash
# List available targets
rustup target list

# Install target
rustup target add x86_64-unknown-linux-gnu

# Build for target
cargo build --release --target x86_64-unknown-linux-gnu
```

### Docker Installation

```dockerfile
FROM rust:latest

WORKDIR /app
COPY . .

RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=0 /app/target/release/ricecoder* /usr/local/bin/

ENTRYPOINT ["ricecoder"]
```

Build and run:
```bash
docker build -t ricecoder .
docker run -it ricecoder --help
```

---

## Script Architecture

### Error Handling

All scripts implement comprehensive error handling:

- **Prerequisite checks**: Verify all dependencies before building
- **Build validation**: Check exit codes and report failures
- **Installation verification**: Confirm binaries were installed correctly
- **Clear error messages**: Provide actionable guidance for failures

### Logging

All scripts provide color-coded output:

- **Blue [INFO]**: Informational messages
- **Green [✓]**: Success messages
- **Red [✗]**: Error messages
- **Yellow [!]**: Warning messages

### Platform Detection

Scripts automatically detect:

- **OS**: Linux, macOS, Windows
- **Architecture**: x86_64, aarch64
- **Shell**: Bash, PowerShell, CMD
- **Build tools**: Rust, Cargo, Git, MSVC

---

## Integration with CI/CD

### GitHub Actions Example

```yaml
name: Install RiceCoder

on: [push, pull_request]

jobs:
  install:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Install (Linux/macOS)
        if: runner.os != 'Windows'
        run: |
          chmod +x scripts/install.sh
          ./scripts/install.sh
      - name: Install (Windows)
        if: runner.os == 'Windows'
        run: .\scripts\install.ps1
      - name: Verify
        run: ricecoder --version
```

---

## Documentation Files

### INSTALLATION.md

Comprehensive installation guide covering:
- Prerequisites by platform
- Step-by-step installation instructions
- Configuration options
- Verification procedures
- Troubleshooting guide
- Uninstallation instructions
- Advanced installation options

### INSTALL_QUICK_REFERENCE.md

Quick reference guide with:
- One-liner installation commands
- Platform-specific quick start
- Installation options summary
- Common issues and solutions
- Installation locations
- Uninstall commands

### INSTALLATION_SCRIPTS_SUMMARY.md

This document covering:
- Script overview and features
- Usage examples
- Installation flow
- Prerequisites
- Configuration
- Troubleshooting
- Advanced usage

---

## File Structure

```
projects/ricecoder/
├── scripts/
│   ├── install.sh          # Linux/macOS installation script
│   ├── install.ps1         # Windows PowerShell installation script
│   └── install.bat         # Windows CMD installation script
├── INSTALLATION.md         # Comprehensive installation guide
├── INSTALL_QUICK_REFERENCE.md  # Quick reference guide
└── INSTALLATION_SCRIPTS_SUMMARY.md  # This document
```

---

## Key Features Summary

✅ **Cross-Platform Support**
- Linux (x86_64, aarch64)
- macOS (Intel, Apple Silicon)
- Windows (x86_64, aarch64)

✅ **Flexible Installation**
- Custom installation prefix
- Release and debug builds
- Optional binary stripping
- Verbose output option

✅ **Comprehensive Checks**
- Prerequisite verification
- Build validation
- Installation verification
- PATH management

✅ **User-Friendly**
- Color-coded output
- Clear error messages
- Helpful suggestions
- Progress indicators

✅ **Production-Ready**
- Error handling
- Rollback capability
- Logging support
- CI/CD integration

---

## Next Steps

1. **Review Documentation**
   - Read `INSTALLATION.md` for comprehensive guide
   - Read `INSTALL_QUICK_REFERENCE.md` for quick start

2. **Test Installation**
   - Run installation script on target platform
   - Verify installation with `ricecoder --version`
   - Run tests with `cargo test --release`

3. **Configure RiceCoder**
   - Create `~/.ricecoder/config.yaml`
   - Set environment variables as needed
   - Customize keybindings and theme

4. **Get Started**
   - Run `ricecoder --help` for available commands
   - Read wiki documentation
   - Join community discussions

---

## Support

- **Documentation**: https://github.com/moabualruz/ricecoder/wiki
- **Issues**: https://github.com/moabualruz/ricecoder/issues
- **Discussions**: https://github.com/moabualruz/ricecoder/discussions

---

## See Also

- [INSTALLATION.md](./INSTALLATION.md) - Comprehensive installation guide
- [INSTALL_QUICK_REFERENCE.md](./INSTALL_QUICK_REFERENCE.md) - Quick reference
- [README.md](./README.md) - Project overview
- [CONTRIBUTING.md](./CONTRIBUTING.md) - Contributing guidelines

---

**Created**: December 9, 2025

**Status**: Complete ✅

**Maintained by**: RiceCoder Development Team
