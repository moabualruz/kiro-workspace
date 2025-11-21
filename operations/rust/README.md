# Rust Operations Guide

## Overview

This guide covers build configuration, cross-compilation, CI/CD pipelines, versioning strategies, packaging, and release automation for Rust projects. It provides practical guidance for DevOps engineers and developers managing Rust project workflows.

## Contents

- **[Build Configuration](build-configuration.md)** - Cargo.toml optimization, profiles, and feature flags
- **[Cross-Compilation](cross-compilation.md)** - Building for multiple platforms and targets
- **[CI/CD Pipelines](ci-cd-pipelines.md)** - GitHub Actions and GitLab CI setup
- **[Versioning Strategies](versioning-strategies.md)** - Semantic versioning and changelog generation
- **[Packaging and Distribution](packaging-distribution.md)** - Creating installers and distributing binaries
- **[Release Automation](release-automation.md)** - Automating the release process
- **[CLI Distribution](cli-distribution.md)** - Distributing command-line tools

## Quick Start

### Development Build
```bash
cargo build
```

### Release Build
```bash
cargo build --release
```

### Cross-Compile
```bash
rustup target add x86_64-unknown-linux-gnu
cargo build --target x86_64-unknown-linux-gnu --release
```

### Run Tests
```bash
cargo test
```

### Check Code Quality
```bash
cargo clippy
cargo fmt --check
```

## Key Concepts

### Build Profiles

Cargo provides multiple build profiles optimized for different scenarios:

- **dev**: Fast compilation, debug info, no optimizations (default for `cargo build`)
- **release**: Slow compilation, optimized, minimal debug info (default for `cargo build --release`)
- **test**: Similar to dev, used for `cargo test`
- **bench**: Similar to release, used for `cargo bench`
- **custom**: User-defined profiles for specific needs

### Targets

Rust can compile to many targets:

- **x86_64-unknown-linux-gnu** - Linux x86_64
- **aarch64-unknown-linux-gnu** - Linux ARM64
- **x86_64-apple-darwin** - macOS Intel
- **aarch64-apple-darwin** - macOS Apple Silicon
- **x86_64-pc-windows-msvc** - Windows x86_64
- **wasm32-unknown-unknown** - WebAssembly

### Versioning

Follow Semantic Versioning (SemVer):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes (backward compatible)

Example: `1.2.3` means major version 1, minor version 2, patch version 3.

## Common Tasks

### Build for Production
See [Build Configuration](build-configuration.md) for optimization settings.

### Support Multiple Platforms
See [Cross-Compilation](cross-compilation.md) for setup and [CI/CD Pipelines](ci-cd-pipelines.md) for automation.

### Automate Releases
See [Release Automation](release-automation.md) for end-to-end workflows.

### Distribute CLI Tools
See [CLI Distribution](cli-distribution.md) for packaging and distribution strategies.

## Best Practices

1. **Profile Your Builds**: Identify bottlenecks before optimizing
2. **Test on Target Platforms**: Cross-compilation can hide platform-specific issues
3. **Automate Everything**: Use CI/CD for consistent, repeatable builds
4. **Version Carefully**: Follow SemVer to avoid breaking user code
5. **Document Changes**: Maintain clear changelogs for users
6. **Sign Releases**: Provide checksums and signatures for security
7. **Support Multiple Distributions**: Offer binaries, packages, and source

## Tools and Resources

### Build Tools
- **cargo** - Rust's package manager and build system
- **rustup** - Rust toolchain installer
- **cross** - Cross-compilation tool

### CI/CD
- **GitHub Actions** - GitHub's CI/CD platform
- **GitLab CI/CD** - GitLab's CI/CD platform

### Release Tools
- **cargo-release** - Automate versioning and releases
- **release-plz** - Semantic versioning and changelog automation
- **git-cliff** - Changelog generation from git history
- **cargo-semver-checks** - Verify semantic versioning compliance

### Packaging
- **cargo-deb** - Create Debian packages
- **cargo-rpm** - Create RPM packages
- **WiX Toolset** - Create Windows MSI installers

## Related Documentation

- **[Rust Style Guide](../../style-guides/rust.md)** - Code style and conventions
- **[Rust Best Practices](../../best-practices/rust/)** - Idiomatic Rust patterns
- **[Testing Strategies](../../testing/rust/)** - Testing approaches
- **[Architecture Patterns](../../architecture-patterns/rust/)** - Design patterns

## Troubleshooting

### Slow Builds
- See [Build Configuration](build-configuration.md) for optimization tips
- Use `cargo build -j 1` to identify slow crates
- Consider splitting large crates into smaller ones

### Cross-Compilation Issues
- See [Cross-Compilation](cross-compilation.md) for common problems
- Use the `cross` tool for complex scenarios
- Test on actual target platform

### Release Failures
- See [Release Automation](release-automation.md) for debugging
- Check CI/CD logs for detailed error messages
- Verify all tests pass before releasing

## Contributing

When adding new operations documentation:

1. Follow the structure of existing documents
2. Include practical examples and code snippets
3. Reference related documentation
4. Test all examples before committing
5. Keep documentation up-to-date with latest tools

