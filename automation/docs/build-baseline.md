# Build Baseline System

## Overview

The Build Baseline System ensures consistent, high-quality builds by enforcing a zero-warning policy, monitoring build performance, and generating comprehensive quality reports. This system helps maintain professional code quality standards and enables continuous improvement tracking.

## Key Features

- **Zero-Warning Policy**: Enforces zero warnings from both `cargo build` and `cargo clippy`
- **Build Performance Monitoring**: Tracks build times and enforces performance thresholds
- **Reproducible Builds**: Ensures deterministic builds across different environments
- **Quality Reporting**: Generates detailed JSON and HTML reports with build metrics
- **CI/CD Integration**: Seamlessly integrates with GitHub Actions and other CI systems

## Quick Start

### Basic Build

Run a standard build with quality checks:

```bash
wst build
```

This command:

- Compiles the project with zero-warning enforcement
- Collects build metrics (duration, warnings, errors)
- Displays a summary in the console

### Generate Build Report

Create a detailed JSON report:

```bash
wst build --report
```

Report location: `automation/logs/build-YYYYMMDD-HHMMSS.json`

### Check Build Time Threshold

Enforce a maximum build time (in seconds):

```bash
wst build --check-threshold 120
```

This will fail if the build takes longer than 120 seconds, useful for CI/CD pipelines.

### Verify Build Reproducibility

Ensure builds are deterministic:

```bash
wst build --verify-reproducible
```

This command:

1. Builds the project and computes artifact hash
2. Cleans the build directory
3. Rebuilds and computes hash again
4. Compares hashes to verify reproducibility

## CLI Commands

### `wst build`

Compile the project with quality checks.

**Usage:**

```bash
wst build [OPTIONS]
```

**Options:**

- `--report` - Generate detailed JSON build report
- `--check-threshold <SECONDS>` - Fail if build exceeds time limit
- `--verify-reproducible` - Verify build determinism
- `--verbose` - Show detailed build output
- `--quiet` - Suppress non-error output

**Examples:**

```bash
# Standard build
wst build

# Build with report generation
wst build --report

# Build with time threshold check
wst build --check-threshold 120

# Build with all checks
wst build --report --check-threshold 120 --verify-reproducible

# Verbose build output
wst build --verbose
```

**Exit Codes:**

- `0` - Build successful, all checks passed
- `1` - Build failed (compilation errors)
- `2` - Warnings detected (zero-warning policy violated)
- `3` - Build time threshold exceeded
- `4` - Build not reproducible

### `wst check`

Run fast compilation check without producing binaries.

**Usage:**

```bash
wst check [OPTIONS]
```

**Options:**

- Same as `wst build`

**Note:** `cargo check` is faster than `cargo build` but doesn't produce executable artifacts.

### `wst clippy`

Run Clippy linter with zero-warning enforcement.

**Usage:**

```bash
wst clippy [OPTIONS]
```

**Options:**

- `--fix` - Automatically fix warnings where possible
- `--verbose` - Show detailed linter output

**Examples:**

```bash
# Run clippy checks
wst clippy

# Auto-fix warnings
wst clippy --fix
```

## Build Reports

### JSON Report Format

Build reports are stored in `automation/logs/` with the following structure:

```json
{
  "timestamp": "2025-11-18T10:30:00Z",
  "rust_version": "1.75.0",
  "build_duration_seconds": 87.5,
  "warnings": {
    "total": 0,
    "by_category": {
      "unused_variables": 0,
      "dead_code": 0,
      "clippy": 0
    }
  },
  "errors": {
    "total": 0,
    "compilation": 0,
    "lint": 0
  },
  "dependencies": {
    "total": 42,
    "direct": 15,
    "transitive": 27,
    "duplicates": []
  },
  "binary_size_bytes": 5242880,
  "test_results": {
    "total": 156,
    "passed": 156,
    "failed": 0,
    "duration_seconds": 12.3
  }
}
```

### Report Interpretation

#### Build Duration

- **Target**: < 120 seconds
- **Good**: < 90 seconds
- **Needs Attention**: > 100 seconds
- **Critical**: > 120 seconds

**Tip:** If build times are increasing, check for:

- New heavy dependencies
- Increased code complexity
- Disabled incremental compilation

#### Warnings

- **Target**: 0 warnings
- **Any warnings**: Immediate attention required

**Common Warning Categories:**

- `unused_variables` - Variables declared but never used
- `dead_code` - Functions or modules never called
- `unused_imports` - Imported items not used
- `clippy` - Linter suggestions for code improvements

#### Dependencies

Monitor dependency count growth:

- **Direct dependencies**: Explicitly listed in `Cargo.toml`
- **Transitive dependencies**: Dependencies of your dependencies
- **Duplicates**: Same crate with multiple versions (should be minimized)

**Tip:** Use `cargo tree` to visualize dependency tree.

#### Binary Size

Track binary size growth over time:

- **Typical range**: 3-10 MB for CLI tools
- **Concern**: Sudden increases > 20%

**Optimization tips:**

- Enable LTO in release builds
- Use `strip = true` in release profile
- Remove unused features from dependencies

### HTML Dashboard

When using `--report`, an HTML dashboard is also generated at `automation/logs/build-dashboard.html`.

The dashboard includes:

- Current build status
- Build time trend chart
- Warning count history
- Dependency growth chart
- Quick links to detailed logs

## Configuration

### Rust Toolchain

The project uses a pinned Rust version defined in `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.75.0"
components = ["rustfmt", "clippy", "rust-src"]
targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc", "x86_64-apple-darwin"]
profile = "minimal"
```

**Why pin the version?**

- Ensures reproducible builds
- Prevents unexpected breakage from Rust updates
- Consistent behavior across team members and CI

### Lint Configuration

Workspace-level lints are configured in `Cargo.toml`:

```toml
[workspace.lints.rust]
warnings = "deny"
unsafe_code = "forbid"
unused_imports = "deny"
unused_variables = "deny"
dead_code = "deny"

[workspace.lints.clippy]
all = "deny"
pedantic = "warn"
nursery = "warn"
cargo = "warn"
```

### Clippy Configuration

Project-specific Clippy settings in `clippy.toml`:

```toml
cognitive-complexity-threshold = 30
too-many-arguments-threshold = 8
doc-valid-idents = ["WST", "CLI", "API", "JSON", "YAML", "TOML"]
```

### Build Optimization

Build settings in `.cargo/config.toml`:

```toml
[build]
incremental = true
pipelining = true

[profile.dev.package."*"]
opt-level = 2
debug = false
```

**Key optimizations:**

- **Incremental compilation**: Faster rebuilds
- **Pipelining**: Parallel compilation stages
- **Optimized dependencies**: Faster dev builds

## Troubleshooting

### Build Warnings Detected

**Problem:** Build fails with warning count > 0

**Solution:**

1. Run `wst build --verbose` to see detailed warnings
2. Fix each warning in the source code
3. Run `wst clippy --fix` to auto-fix simple issues
4. Rebuild to verify zero warnings

**Common fixes:**

- Remove unused variables: Delete or prefix with `_`
- Remove dead code: Delete unused functions or add `#[allow(dead_code)]` if intentional
- Remove unused imports: Delete the import statement

### Build Time Exceeds Threshold

**Problem:** Build takes longer than 120 seconds

**Solution:**

1. Check for new dependencies: `cargo tree --depth 1`
2. Review recent code changes for complexity
3. Verify incremental compilation is enabled
4. Clear target directory and rebuild: `cargo clean && wst build`

**Performance tips:**

- Use `cargo check` during development (faster than `cargo build`)
- Enable sccache for distributed caching
- Reduce dependency features: `default-features = false`

### Build Not Reproducible

**Problem:** `--verify-reproducible` fails with hash mismatch

**Causes:**

- Timestamps embedded in binaries
- Non-deterministic code generation
- Environment-dependent compilation
- Missing `Cargo.lock` file

**Solution:**

1. Ensure `Cargo.lock` is committed to git
2. Verify `rust-toolchain.toml` exists
3. Check for `__TIME__` or `__DATE__` macros
4. Review build scripts for non-deterministic behavior

### Cargo.lock Not Found

**Problem:** Error message "Cargo.lock not found"

**Solution:**

```bash
cd automation
cargo generate-lockfile
git add Cargo.lock
git commit -m "Add Cargo.lock for reproducible builds"
```

### Rust Toolchain Not Pinned

**Problem:** Error message "rust-toolchain.toml not found"

**Solution:**
The file should already exist. If missing, create it:

```toml
[toolchain]
channel = "1.75.0"
components = ["rustfmt", "clippy", "rust-src"]
profile = "minimal"
```

### Out of Memory During Build

**Problem:** Build fails with OOM error

**Solution:**

1. Reduce parallel jobs: `cargo build -j 2`
2. Increase system swap space
3. Close other applications
4. Build in release mode: `cargo build --release` (uses less memory)

### Clippy Warnings After Update

**Problem:** New Clippy warnings after Rust version update

**Solution:**

1. Review new warnings: `wst clippy --verbose`
2. Fix legitimate issues
3. For false positives, add `#[allow(clippy::lint_name)]`
4. Update `clippy.toml` thresholds if needed

### CI Build Fails Locally Passes

**Problem:** Build passes locally but fails in CI

**Causes:**

- Different Rust version
- Missing `Cargo.lock` in git
- Environment-specific code
- Cached artifacts locally

**Solution:**

1. Verify `rust-toolchain.toml` is committed
2. Ensure `Cargo.lock` is committed
3. Run `cargo clean && wst build` locally
4. Check CI logs for specific errors

## CI/CD Integration

### GitHub Actions

Example workflow configuration:

```yaml
name: Build Baseline Check

on: [push, pull_request]

jobs:
  build-baseline:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          profile: minimal
          toolchain: 1.75.0
          override: true
          components: rustfmt, clippy
      
      - name: Cache cargo
        uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            target
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
      
      - name: Build with zero warnings
        run: |
          cd automation
          wst build --check-threshold 120
      
      - name: Run clippy
        run: |
          cd automation
          wst clippy
      
      - name: Generate report
        run: |
          cd automation
          wst build --report
      
      - name: Upload report
        uses: actions/upload-artifact@v3
        with:
          name: build-report
          path: automation/logs/build-*.json
```

### GitLab CI

Example `.gitlab-ci.yml`:

```yaml
build-baseline:
  image: rust:1.75.0
  script:
    - cd automation
    - cargo install --path .
    - wst build --check-threshold 120 --report
  artifacts:
    paths:
      - automation/logs/build-*.json
    expire_in: 30 days
  cache:
    paths:
      - target/
      - .cargo/
```

### Jenkins

Example Jenkinsfile:

```groovy
pipeline {
    agent any
    stages {
        stage('Build') {
            steps {
                sh 'cd automation && wst build --check-threshold 120'
            }
        }
        stage('Clippy') {
            steps {
                sh 'cd automation && wst clippy'
            }
        }
        stage('Report') {
            steps {
                sh 'cd automation && wst build --report'
                archiveArtifacts artifacts: 'automation/logs/build-*.json'
            }
        }
    }
}
```

## Best Practices

### Development Workflow

1. **Before committing:**

   ```bash
   wst build
   wst clippy
   ```

2. **Before pushing:**

   ```bash
   wst build --report --check-threshold 120
   ```

3. **Regular maintenance:**

   ```bash
   cargo update
   wst build --verify-reproducible
   ```

### Code Quality

- Fix warnings immediately, don't let them accumulate
- Run `wst clippy` frequently during development
- Review build reports weekly to track trends
- Keep build times under 90 seconds for good developer experience

### Dependency Management

- Minimize direct dependencies
- Avoid duplicate dependencies (check reports)
- Use `default-features = false` when possible
- Regularly update dependencies: `cargo update`

### Performance Optimization

- Use `cargo check` during development
- Enable incremental compilation (default in dev)
- Consider sccache for distributed caching
- Profile slow builds: `cargo build --timings`

## Related Documentation

- [CLI Commands Reference](cli-commands.md) - Complete CLI documentation
- [API Reference](api-reference.md) - Rust API documentation
- [Error Codes](error-codes.md) - Error code reference
- [Contributing Guide](../CONTRIBUTING.md) - Contribution guidelines

## Support

For issues or questions:

- Check [Troubleshooting](#troubleshooting) section above
- Review [FAQ](../FAQ.md)
- Open an issue on GitHub
- Consult [TROUBLESHOOTING.md](../TROUBLESHOOTING.md)

---

**Last Updated:** November 18, 2025  
**Version:** 1.0
