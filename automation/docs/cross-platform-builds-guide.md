# Cross-Platform Builds Guide

## Overview

The cross-platform build system enables you to compile the automation tool for multiple target platforms (Linux, macOS, and Windows) from a single build configuration. This guide covers configuration, execution, verification, and troubleshooting.

## Supported Platforms

The build system supports the following platform and architecture combinations:

| Platform | Architecture | Rust Target | Binary Name |
|----------|--------------|-------------|------------|
| Linux | x86_64 | x86_64-unknown-linux-gnu | automation-linux-x86_64 |
| macOS | x86_64 | x86_64-apple-darwin | automation-macos-x86_64 |
| macOS | ARM64 | aarch64-apple-darwin | automation-macos-arm64 |
| Windows | x86_64 | x86_64-pc-windows-msvc | automation-windows-x86_64.exe |

## Configuration

### Build Configuration File

Create a `build-config.toml` file in your project root to define build targets:

```toml
[[targets]]
name = "linux-x86_64"
rustup_target = "x86_64-unknown-linux-gnu"
os = "linux"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []

[[targets]]
name = "macos-x86_64"
rustup_target = "x86_64-apple-darwin"
os = "macos"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []

[[targets]]
name = "macos-arm64"
rustup_target = "aarch64-apple-darwin"
os = "macos"
arch = "arm64"
binary_suffix = ""
compiler_flags = []

[[targets]]
name = "windows-x86_64"
rustup_target = "x86_64-pc-windows-msvc"
os = "windows"
arch = "x86_64"
binary_suffix = ".exe"
compiler_flags = []
```

### Default Configuration

If no configuration file is specified, the build system uses a default configuration that includes all supported platforms.

## CLI Commands

### 1. Cross-Platform Build

Execute builds for all configured targets:

```bash
# Build with default configuration
automation dev build cross-platform

# Build with custom configuration file
automation dev build cross-platform --config build-config.toml

# Build with custom output directory
automation dev build cross-platform --output ./binaries

# Build with custom configuration and output
automation dev build cross-platform --config build-config.toml --output ./binaries
```

**Output:**
- Binaries are organized in the output directory with platform-specific names
- Build progress is displayed during execution
- Errors are reported with specific target information

**Example Output:**
```
Starting cross-platform build...
Loaded 4 build targets
  - linux-x86_64: x86_64-unknown-linux-gnu
  - macos-x86_64: x86_64-apple-darwin
  - macos-arm64: aarch64-apple-darwin
  - windows-x86_64: x86_64-pc-windows-msvc
Build targets validated successfully
Toolchain status:
  - linux-x86_64: ✓ Available
  - macos-x86_64: ✓ Available
  - macos-arm64: ✓ Available
  - windows-x86_64: ✓ Available
Build results:
  - linux-x86_64: ✓ Success (5234 ms)
  - macos-x86_64: ✓ Success (4891 ms)
  - macos-arm64: ✓ Success (5123 ms)
  - windows-x86_64: ✓ Success (5456 ms)
Artifacts organized successfully
✓ Cross-platform build completed successfully
```

### 2. Verify Builds

Verify that all produced binaries are correct and functional:

```bash
# Verify binaries in default output directory
automation dev build verify

# Verify binaries in custom output directory
automation dev build verify --output ./binaries
```

**Verification Checks:**
- Binary file integrity (size > 0, readable)
- Binary functionality (--version, --help commands)
- Platform-specific binary naming

**Example Output:**
```
Starting binary verification...
Verifying: target/release/automation-linux-x86_64
  ✓ Verification passed
Verifying: target/release/automation-macos-x86_64
  ✓ Verification passed
Verifying: target/release/automation-macos-arm64
  ✓ Verification passed
Verifying: target/release/automation-windows-x86_64.exe
  ✓ Verification passed

=== Verification Report ===
Timestamp: 2025-01-15T10:30:45Z
Total targets: 4
Successful: 4
Failed: 0

✓ All binaries verified successfully
```

### 3. Toolchain Status

Check the status of required toolchains:

```bash
# Check toolchain status
automation dev build toolchain-status
```

**Output:**
- Lists all configured targets
- Shows which toolchains are available
- Provides installation instructions for missing toolchains

**Example Output:**
```
Checking toolchain status...

=== Toolchain Status ===
linux-x86_64 (x86_64-unknown-linux-gnu): ✓ Available
macos-x86_64 (x86_64-apple-darwin): ✓ Available
macos-arm64 (aarch64-apple-darwin): ✓ Available
windows-x86_64 (x86_64-pc-windows-msvc): ✓ Available

✓ All required toolchains are available
```

## Toolchain Setup

### Prerequisites

- Rust toolchain installed (via rustup)
- rustup targets for each platform you want to build for

### Installing Toolchains

If the toolchain status command shows missing toolchains, install them using rustup:

```bash
# Install Linux toolchain
rustup target add x86_64-unknown-linux-gnu

# Install macOS x86_64 toolchain
rustup target add x86_64-apple-darwin

# Install macOS ARM64 toolchain
rustup target add aarch64-apple-darwin

# Install Windows toolchain
rustup target add x86_64-pc-windows-msvc
```

### Platform-Specific Requirements

#### Linux
- GCC or Clang compiler
- Standard development tools (build-essential on Ubuntu/Debian)

#### macOS
- Xcode Command Line Tools
- Apple Silicon support for ARM64 builds

#### Windows
- Visual Studio Build Tools or Visual Studio Community
- Windows SDK

## Troubleshooting

### Missing Toolchains

**Error:** "Some required toolchains are missing"

**Solution:**
1. Run `automation dev build toolchain-status` to see which toolchains are missing
2. Install missing toolchains using `rustup target add <target>`
3. Retry the build

### Compilation Failures

**Error:** "Build failed: [target] Compilation Failed"

**Solution:**
1. Check the error message for specific compilation issues
2. Verify that all dependencies are available
3. Ensure the target platform is supported
4. Check for platform-specific code issues

### Binary Verification Failures

**Error:** "Verification failed"

**Solution:**
1. Check that binaries exist in the output directory
2. Verify binary file permissions
3. Ensure the binary is compatible with the target platform
4. Check for missing runtime dependencies

### Configuration Errors

**Error:** "Failed to load build targets"

**Solution:**
1. Verify the configuration file exists and is readable
2. Check TOML syntax in the configuration file
3. Ensure all required fields are present
4. Verify target names and Rust toolchain identifiers

## Examples

### Example 1: Build for All Platforms

```bash
# Check toolchain status first
automation dev build toolchain-status

# Execute cross-platform build
automation dev build cross-platform

# Verify all binaries
automation dev build verify
```

### Example 2: Build with Custom Configuration

```bash
# Create custom configuration
cat > custom-build.toml << EOF
[[targets]]
name = "linux-x86_64"
rustup_target = "x86_64-unknown-linux-gnu"
os = "linux"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []

[[targets]]
name = "windows-x86_64"
rustup_target = "x86_64-pc-windows-msvc"
os = "windows"
arch = "x86_64"
binary_suffix = ".exe"
compiler_flags = []
EOF

# Build with custom configuration
automation dev build cross-platform --config custom-build.toml --output ./release-binaries

# Verify binaries
automation dev build verify --output ./release-binaries
```

### Example 3: CI/CD Integration

```bash
#!/bin/bash
set -e

# Check toolchains
echo "Checking toolchains..."
automation dev build toolchain-status

# Build for all platforms
echo "Building for all platforms..."
automation dev build cross-platform --output ./dist

# Verify binaries
echo "Verifying binaries..."
automation dev build verify --output ./dist

# Create release archive
echo "Creating release archive..."
tar -czf automation-release.tar.gz -C dist .

echo "✓ Build and verification complete"
```

## Performance Considerations

### Build Times

Typical build times for each platform:
- Linux x86_64: 5-6 minutes
- macOS x86_64: 4-5 minutes
- macOS ARM64: 5-6 minutes
- Windows x86_64: 5-7 minutes

Total time for all platforms: 20-25 minutes

### Optimization Tips

1. **Use release builds:** Builds are optimized for release by default
2. **Parallel compilation:** Rust automatically uses all available CPU cores
3. **Incremental builds:** Unchanged code is not recompiled
4. **Caching:** Build artifacts are cached between builds

## Best Practices

1. **Always verify toolchains before building:** Run `automation dev build toolchain-status` first
2. **Verify binaries after building:** Run `automation dev build verify` to ensure quality
3. **Use version control for configuration:** Commit `build-config.toml` to version control
4. **Test on target platforms:** Verify binaries work on their target platforms
5. **Document platform-specific issues:** Keep notes on platform-specific build requirements
6. **Automate in CI/CD:** Use the CLI commands in your CI/CD pipeline

## See Also

- [Build System Architecture](./architecture.md)
- [Toolchain Configuration](./toolchain-configuration.md)
- [Binary Verification](./binary-verification.md)
- [CI/CD Integration](./ci-cd-integration.md)
