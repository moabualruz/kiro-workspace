# Build Configuration

## Overview

Cargo's build system is highly configurable through `Cargo.toml` and `.cargo/config.toml`. This guide covers optimization levels, feature flags, and profile configuration for different scenarios.

## Cargo Profiles

### Development Profile (dev)

Used by `cargo build` and `cargo test`.

```toml
[profile.dev]
opt-level = 0           # No optimization
debug = true            # Include debug info
debug-assertions = true # Enable debug assertions
overflow-checks = true  # Check for integer overflow
lto = false             # No link-time optimization
codegen-units = 256     # Parallel codegen for faster builds
```

**Characteristics**:
- Fast compilation
- Large binaries
- Full debug information
- Useful for development and debugging

### Release Profile (release)

Used by `cargo build --release` and `cargo run --release`.

```toml
[profile.release]
opt-level = 3           # Maximum optimization
debug = false           # No debug info
debug-assertions = false # Disable debug assertions
overflow-checks = false # No overflow checks
lto = true              # Link-time optimization
codegen-units = 1       # Single-threaded codegen for better optimization
strip = true            # Strip symbols from binary
```

**Characteristics**:
- Slow compilation
- Small, fast binaries
- No debug information
- Suitable for production

### Custom Profiles

Create custom profiles for specific needs:

```toml
# Fast release builds (less optimization)
[profile.release-fast]
inherits = "release"
opt-level = 2
lto = false
codegen-units = 16

# Debug release builds (with debug info)
[profile.release-debug]
inherits = "release"
debug = true
strip = false

# Profiling builds (optimized with debug info)
[profile.profiling]
inherits = "release"
debug = true
strip = false
```

Use custom profiles:
```bash
cargo build --profile release-fast
cargo build --profile profiling
```

## Optimization Levels

### opt-level

Controls optimization intensity:

- **0**: No optimization (fastest compilation)
- **1**: Basic optimization
- **2**: Good optimization (default for release)
- **3**: Maximum optimization (slowest compilation)
- **"s"**: Optimize for size
- **"z"**: Optimize for size (more aggressive)

```toml
[profile.release]
opt-level = 3  # Maximum optimization
```

### Link-Time Optimization (LTO)

Enables optimization across compilation units:

```toml
[profile.release]
lto = true      # Full LTO (slow compilation)
lto = "thin"    # Thin LTO (faster, less optimization)
lto = "fat"     # Fat LTO (same as true)
```

**Trade-offs**:
- ✅ Better runtime performance
- ✅ Smaller binaries
- ❌ Slower compilation
- ❌ Higher memory usage during compilation

### Codegen Units

Controls parallelization of code generation:

```toml
[profile.dev]
codegen-units = 256  # Parallel (fast compilation)

[profile.release]
codegen-units = 1    # Single-threaded (better optimization)
```

**Trade-offs**:
- Higher values: Faster compilation, worse optimization
- Lower values: Slower compilation, better optimization

## Debug Information

### Debug Symbols

Control debug information included in binaries:

```toml
[profile.dev]
debug = true            # Full debug info

[profile.release]
debug = false           # No debug info
debug = "line-tables-only"  # Minimal debug info (good for backtraces)
```

### Strip Symbols

Remove symbols from release binaries:

```toml
[profile.release]
strip = true   # Remove all symbols
strip = "symbols"  # Remove only symbols
strip = "debuginfo"  # Remove only debug info
```

## Feature Flags

### Defining Features

In `Cargo.toml`:

```toml
[features]
default = ["std"]
std = []           # Standard library support
async = ["tokio"]  # Async runtime support
cli = ["clap"]     # CLI support
```

### Using Features

```toml
[dependencies]
tokio = { version = "1.0", optional = true }
clap = { version = "4.0", optional = true }
```

### Building with Features

```bash
# Build with default features
cargo build

# Build with specific features
cargo build --features "async,cli"

# Build with all features
cargo build --all-features

# Build with no features
cargo build --no-default-features

# Build with specific features and no defaults
cargo build --no-default-features --features "async"
```

## Dependency Configuration

### Workspace Configuration

In `.cargo/config.toml`:

```toml
[build]
# Number of parallel jobs
jobs = 4

# Rustflags for all builds
rustflags = ["-C", "link-arg=-fuse-ld=lld"]

# Target-specific configuration
[target.x86_64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=lld"]
```

### Dependency Optimization

Optimize specific dependencies:

```toml
[profile.dev.package."*"]
opt-level = 2  # Optimize all dependencies in dev builds

[profile.dev.package.tokio]
opt-level = 3  # Optimize tokio specifically
```

## Build Performance Optimization

### Reduce Debug Information

For faster development builds:

```toml
[profile.dev]
debug = "line-tables-only"  # Minimal debug info

[profile.dev.package."*"]
debug = false  # No debug info for dependencies
```

### Use Alternative Linker

On Linux, use faster linkers:

```toml
[target.x86_64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

### Parallel Frontend (Nightly)

Enable experimental parallel frontend:

```toml
[build]
rustflags = ["-Zthreads=8"]
```

Requires nightly Rust:
```bash
rustup default nightly
```

### Cranelift Backend (Nightly)

Use faster code generation:

```bash
rustup component add rustc-codegen-cranelift-preview --toolchain nightly
```

```toml
[profile.dev]
codegen-backend = "cranelift"
```

## Binary Size Optimization

### Strip Symbols

```toml
[profile.release]
strip = true
```

### Optimize for Size

```toml
[profile.release]
opt-level = "z"  # Aggressive size optimization
lto = true
codegen-units = 1
```

### Use `cargo-bloat`

Identify large functions:

```bash
cargo install cargo-bloat
cargo bloat --release
```

## Incremental Compilation

Control incremental compilation:

```bash
# Enable incremental compilation (default in dev)
CARGO_INCREMENTAL=1 cargo build

# Disable incremental compilation
CARGO_INCREMENTAL=0 cargo build
```

## Environment Variables

### Build Configuration

```bash
# Number of parallel jobs
CARGO_BUILD_JOBS=4

# Incremental compilation
CARGO_INCREMENTAL=1

# Verbose output
CARGO_VERBOSE=true

# Offline mode
CARGO_NET_OFFLINE=true
```

### Compiler Flags

```bash
# Rust compiler flags
RUSTFLAGS="-C opt-level=3 -C lto"

# Linker flags
RUSTFLAGS="-C link-arg=-fuse-ld=lld"
```

## Example Configurations

### Fast Development Builds

```toml
[profile.dev]
opt-level = 0
debug = "line-tables-only"
debug-assertions = true
overflow-checks = true
lto = false
codegen-units = 256

[profile.dev.package."*"]
debug = false
```

### Optimized Release Builds

```toml
[profile.release]
opt-level = 3
debug = false
debug-assertions = false
overflow-checks = false
lto = true
codegen-units = 1
strip = true
```

### Profiling Builds

```toml
[profile.profiling]
inherits = "release"
debug = true
strip = false
lto = "thin"
```

### Size-Optimized Builds

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

## Troubleshooting

### Slow Builds

1. Check which crates are slow:
   ```bash
   cargo build -j 1 --verbose
   ```

2. Reduce optimization in dev profile:
   ```toml
   [profile.dev]
   opt-level = 0
   ```

3. Use faster linker:
   ```toml
   [target.x86_64-unknown-linux-gnu]
   linker = "clang"
   rustflags = ["-C", "link-arg=-fuse-ld=mold"]
   ```

### Out of Memory During Compilation

1. Reduce parallel jobs:
   ```bash
   cargo build -j 2
   ```

2. Disable LTO:
   ```toml
   [profile.release]
   lto = false
   ```

3. Use thin LTO:
   ```toml
   [profile.release]
   lto = "thin"
   ```

### Large Binaries

1. Enable stripping:
   ```toml
   [profile.release]
   strip = true
   ```

2. Optimize for size:
   ```toml
   [profile.release]
   opt-level = "z"
   ```

3. Check what's taking space:
   ```bash
   cargo install cargo-bloat
   cargo bloat --release
   ```

## Best Practices

1. **Profile Before Optimizing**: Measure build times and binary sizes
2. **Use Appropriate Profiles**: Don't over-optimize development builds
3. **Test Optimizations**: Ensure optimizations don't break functionality
4. **Document Custom Profiles**: Explain why custom profiles exist
5. **Keep Dependencies Updated**: Newer versions may have better optimization
6. **Monitor Build Times**: Track build performance over time
7. **Use CI/CD for Releases**: Ensure consistent release builds

## Related Documentation

- **[Cross-Compilation](cross-compilation.md)** - Building for multiple platforms
- **[CI/CD Pipelines](ci-cd-pipelines.md)** - Automated builds
- **[Release Automation](release-automation.md)** - Release workflows

## Resources

- [Cargo Book: Build Configuration](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Rust Performance Book: Build Configuration](https://nnethercote.github.io/perf-book/build-configuration.html)
- [Cargo Book: Optimizing Build Performance](https://doc.rust-lang.org/cargo/guide/build-performance.html)

