# Cross-Platform Build Guide for workspace-tools

This guide explains how to build workspace-tools binaries for all supported platforms.

## Supported Platforms

workspace-tools can be built for the following platforms:

### Linux
- **x86_64** (Intel/AMD 64-bit): `x86_64-unknown-linux-gnu`
- **aarch64** (ARM 64-bit): `aarch64-unknown-linux-gnu`

### macOS
- **x86_64** (Intel 64-bit): `x86_64-apple-darwin`
- **aarch64** (Apple Silicon): `aarch64-apple-darwin`

### Windows
- **x86_64** (Intel/AMD 64-bit): `x86_64-pc-windows-msvc`

## Prerequisites

### Required Tools

1. **Rust Toolchain** (1.70+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Cross-Compilation Tools** (platform-specific)

   **For Linux builds:**
   ```bash
   # Ubuntu/Debian
   sudo apt-get install build-essential gcc-aarch64-linux-gnu

   # macOS
   brew install llvm

   # Windows (MSVC)
   # Install Visual Studio Build Tools or Visual Studio Community
   ```

   **For macOS builds:**
   ```bash
   # Requires Xcode Command Line Tools
   xcode-select --install
   ```

   **For Windows builds:**
   ```bash
   # Requires Visual Studio Build Tools or Visual Studio Community
   # Download from: https://visualstudio.microsoft.com/downloads/
   ```

### Install Cross-Compilation Targets

```bash
# Install all targets at once
rustup target add x86_64-unknown-linux-gnu
rustup target add aarch64-unknown-linux-gnu
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin
rustup target add x86_64-pc-windows-msvc

# Or use the convenience script
make install-targets
```

## Building Binaries

### Using Make (Recommended)

```bash
# Build debug binaries for all platforms
make build-all

# Build release binaries for all platforms
make build-release

# Build for specific platform
make build-linux      # Linux only
make build-macos      # macOS only
make build-windows    # Windows only
```

### Using PowerShell (Windows)

```powershell
# Build all platforms (debug)
.\scripts\build\build-all-platforms.ps1

# Build all platforms (release)
.\scripts\build\build-all-platforms.ps1 -Release

# Build specific target
.\scripts\build\build-all-platforms.ps1 -Target linux-x86_64 -Release

# Verbose output
.\scripts\build\build-all-platforms.ps1 -Verbose
```

### Using Shell Script (Unix-like)

```bash
# Build all platforms (debug)
./scripts/build/build-all-platforms.sh

# Build all platforms (release)
./scripts/build/build-all-platforms.sh --release

# Build specific target
./scripts/build/build-all-platforms.sh linux-x86_64 --release

# Verbose output
./scripts/build/build-all-platforms.sh all --release --verbose
```

### Using Cargo Directly

```bash
# Build for specific target
cargo build --release --target x86_64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-pc-windows-msvc

# Build for all targets
cargo build --release --all-targets
```

## Build Output

Binaries are placed in the following locations:

```
target/
├── x86_64-unknown-linux-gnu/
│   └── release/wst
├── aarch64-unknown-linux-gnu/
│   └── release/wst
├── x86_64-apple-darwin/
│   └── release/wst
├── aarch64-apple-darwin/
│   └── release/wst
└── x86_64-pc-windows-msvc/
    └── release/wst.exe
```

When using the build scripts, binaries are also copied to the `dist/` directory:

```
dist/
├── wst-linux-x86_64
├── wst-linux-aarch64
├── wst-macos-x86_64
├── wst-macos-aarch64
└── wst-windows-x86_64.exe
```

## Build Configuration

### Cargo Configuration

The build configuration is defined in `.cargo/config.toml`:

- **Linker**: Uses `clang` and `lld` for faster linking
- **Optimization**: Release builds use LTO and single codegen unit for maximum optimization
- **Stripping**: Release binaries are stripped of debug symbols

### Platform-Specific Settings

#### Linux
- Uses `clang` linker with `lld` for faster builds
- aarch64 builds use `aarch64-linux-gnu-gcc` cross-compiler

#### macOS
- Uses `clang` linker with `lld`
- Supports both Intel and Apple Silicon architectures

#### Windows
- Uses MSVC linker (default)
- Requires Visual Studio Build Tools

## Reproducible Builds

To ensure reproducible builds:

1. Use the same Rust version:
   ```bash
   rustup install 1.91.1
   rustup default 1.91.1
   ```

2. Use release profile:
   ```bash
   cargo build --release
   ```

3. Verify binary checksums:
   ```bash
   sha256sum dist/wst-*
   ```

## Troubleshooting

### Build Fails with "linker not found"

**Solution**: Install the required cross-compilation tools for your platform.

```bash
# Linux
sudo apt-get install build-essential gcc-aarch64-linux-gnu

# macOS
brew install llvm

# Windows
# Install Visual Studio Build Tools
```

### "Target not installed" Error

**Solution**: Install the missing target:

```bash
rustup target add <target-triple>
```

### Slow Builds

**Solution**: Use incremental compilation and parallel builds:

```bash
# Enable incremental compilation (already in .cargo/config.toml)
export CARGO_INCREMENTAL=1

# Use parallel builds
cargo build -j 4
```

### Out of Memory During Build

**Solution**: Reduce parallelism:

```bash
cargo build -j 1
```

## Performance Optimization

### Release Build Optimizations

The release profile includes:

- **LTO (Link-Time Optimization)**: Enabled for maximum optimization
- **Single Codegen Unit**: Ensures all code is optimized together
- **Stripping**: Debug symbols are removed to reduce binary size
- **Panic Abort**: Reduces binary size by using abort instead of unwinding

### Binary Size

Typical release binary sizes:

- Linux x86_64: ~15-20 MB
- Linux aarch64: ~15-20 MB
- macOS x86_64: ~15-20 MB
- macOS aarch64: ~15-20 MB
- Windows x86_64: ~15-20 MB

## Continuous Integration

For CI/CD pipelines, use the build scripts:

```bash
# GitHub Actions
- name: Build all platforms
  run: ./scripts/build/build-all-platforms.sh --release

# GitLab CI
script:
  - ./scripts/build/build-all-platforms.sh --release
```

## See Also

- [Cargo Documentation](https://doc.rust-lang.org/cargo/)
- [Rust Platform Support](https://doc.rust-lang.org/nightly/rustc/platform-support.html)
- [Cross-Compilation Guide](https://rust-lang.github.io/rustup/cross-compilation.html)
- [Reproducible Builds](https://reproducible-builds.org/)
