# Cross-Platform Build Configuration

## Configuration File Format

The build configuration file uses TOML format and defines all target platforms for cross-platform compilation.

### File Location

Place the configuration file in your project root:
```
project-root/
├── build-config.toml          # Build configuration (optional)
├── Cargo.toml
├── src/
└── ...
```

### Configuration Structure

```toml
# Each [[targets]] section defines a build target

[[targets]]
name = "linux-x86_64"                          # Unique target identifier
rustup_target = "x86_64-unknown-linux-gnu"     # Rust toolchain identifier
os = "linux"                                    # Operating system (linux, macos, windows)
arch = "x86_64"                                 # Architecture (x86_64, arm64)
binary_suffix = ""                              # File suffix (empty for Unix, ".exe" for Windows)
compiler_flags = []                             # Platform-specific compiler flags
```

### Complete Example

```toml
# Linux x86_64 target
[[targets]]
name = "linux-x86_64"
rustup_target = "x86_64-unknown-linux-gnu"
os = "linux"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []

# macOS x86_64 target
[[targets]]
name = "macos-x86_64"
rustup_target = "x86_64-apple-darwin"
os = "macos"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []

# macOS ARM64 target (Apple Silicon)
[[targets]]
name = "macos-arm64"
rustup_target = "aarch64-apple-darwin"
os = "macos"
arch = "arm64"
binary_suffix = ""
compiler_flags = []

# Windows x86_64 target
[[targets]]
name = "windows-x86_64"
rustup_target = "x86_64-pc-windows-msvc"
os = "windows"
arch = "x86_64"
binary_suffix = ".exe"
compiler_flags = []
```

## Configuration Fields

### name
- **Type:** String
- **Required:** Yes
- **Description:** Unique identifier for the target platform
- **Format:** `{os}-{arch}` (e.g., `linux-x86_64`, `macos-arm64`)
- **Example:** `"linux-x86_64"`

### rustup_target
- **Type:** String
- **Required:** Yes
- **Description:** Rust toolchain identifier for the target platform
- **Valid Values:**
  - `x86_64-unknown-linux-gnu` - Linux x86_64
  - `x86_64-apple-darwin` - macOS x86_64
  - `aarch64-apple-darwin` - macOS ARM64
  - `x86_64-pc-windows-msvc` - Windows x86_64
- **Example:** `"x86_64-unknown-linux-gnu"`

### os
- **Type:** String
- **Required:** Yes
- **Description:** Operating system identifier
- **Valid Values:** `linux`, `macos`, `windows`
- **Example:** `"linux"`

### arch
- **Type:** String
- **Required:** Yes
- **Description:** CPU architecture identifier
- **Valid Values:** `x86_64`, `arm64`
- **Example:** `"x86_64"`

### binary_suffix
- **Type:** String
- **Required:** Yes
- **Description:** File extension for the compiled binary
- **Notes:** Use `.exe` for Windows, empty string for Unix-like systems
- **Example:** `".exe"` or `""`

### compiler_flags
- **Type:** Array of Strings
- **Required:** Yes (can be empty)
- **Description:** Platform-specific compiler flags
- **Example:** `[]` or `["-C", "target-feature=+crt-static"]`

## Validation Rules

The configuration file is validated against the following rules:

1. **Target Name Uniqueness:** Each target must have a unique name
2. **Rust Target Validity:** Each rustup_target must be a valid Rust toolchain identifier
3. **OS Validity:** OS must be one of: linux, macos, windows
4. **Architecture Validity:** Architecture must be one of: x86_64, arm64
5. **Binary Suffix Format:** Binary suffix must be empty or start with a dot (e.g., `.exe`)

## Default Configuration

If no configuration file is specified, the build system uses this default configuration:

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

## Platform-Specific Examples

### Linux Only

```toml
[[targets]]
name = "linux-x86_64"
rustup_target = "x86_64-unknown-linux-gnu"
os = "linux"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []
```

### macOS Only (Both Architectures)

```toml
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
```

### Windows Only

```toml
[[targets]]
name = "windows-x86_64"
rustup_target = "x86_64-pc-windows-msvc"
os = "windows"
arch = "x86_64"
binary_suffix = ".exe"
compiler_flags = []
```

### Minimal Configuration (Single Target)

```toml
[[targets]]
name = "linux-x86_64"
rustup_target = "x86_64-unknown-linux-gnu"
os = "linux"
arch = "x86_64"
binary_suffix = ""
compiler_flags = []
```

## Configuration Validation

### Validate Configuration

To validate your configuration file without building:

```bash
automation dev build cross-platform --config build-config.toml
```

The build system will validate the configuration and report any errors before attempting to build.

### Common Configuration Errors

#### Invalid Rust Target

**Error:** "Invalid rustup_target: unknown-target"

**Solution:** Use a valid Rust toolchain identifier from the list above.

#### Invalid OS

**Error:** "Invalid os: linux-gnu"

**Solution:** Use one of: `linux`, `macos`, `windows`

#### Invalid Architecture

**Error:** "Invalid arch: x64"

**Solution:** Use one of: `x86_64`, `arm64`

#### Duplicate Target Names

**Error:** "Duplicate target name: linux-x86_64"

**Solution:** Ensure each target has a unique name.

#### Missing Required Fields

**Error:** "Missing required field: rustup_target"

**Solution:** Ensure all required fields are present in each target definition.

## Advanced Configuration

### Custom Compiler Flags

Add platform-specific compiler flags:

```toml
[[targets]]
name = "windows-x86_64"
rustup_target = "x86_64-pc-windows-msvc"
os = "windows"
arch = "x86_64"
binary_suffix = ".exe"
compiler_flags = ["-C", "target-feature=+crt-static"]
```

### Environment-Specific Configuration

Create multiple configuration files for different environments:

```
build-config.toml              # Default configuration
build-config.dev.toml          # Development configuration
build-config.release.toml      # Release configuration
build-config.ci.toml           # CI/CD configuration
```

Use the appropriate configuration:

```bash
# Development build
automation dev build cross-platform --config build-config.dev.toml

# Release build
automation dev build cross-platform --config build-config.release.toml

# CI/CD build
automation dev build cross-platform --config build-config.ci.toml
```

## Best Practices

1. **Version Control:** Commit `build-config.toml` to version control
2. **Documentation:** Document any custom compiler flags or platform-specific settings
3. **Consistency:** Use consistent naming conventions for targets
4. **Validation:** Validate configuration before committing
5. **Testing:** Test configuration on all target platforms
6. **Maintenance:** Keep configuration up-to-date with supported platforms

## See Also

- [Cross-Platform Builds Guide](./cross-platform-builds-guide.md)
- [Toolchain Configuration](./toolchain-configuration.md)
- [Build System Architecture](./architecture.md)
