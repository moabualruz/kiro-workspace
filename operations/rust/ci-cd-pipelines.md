# CI/CD Pipelines

## Overview

This guide covers setting up continuous integration and continuous deployment pipelines for Rust projects using GitHub Actions and GitLab CI/CD. Both platforms support automated testing, building, and releasing.

## GitHub Actions

### Basic Setup

Create `.github/workflows/ci.yml`:

```yaml
name: CI

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true
      
      - uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/bin/
            ~/.cargo/registry/index/
            ~/.cargo/registry/cache/
            ~/.cargo/git/db/
            target/
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
      
      - run: cargo test --verbose
```

### Multi-Platform Testing

Test on multiple operating systems:

```yaml
name: Multi-Platform CI

on: [push, pull_request]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        rust: [stable, nightly]
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: ${{ matrix.rust }}
          override: true
      
      - uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/bin/
            ~/.cargo/registry/index/
            ~/.cargo/registry/cache/
            ~/.cargo/git/db/
            target/
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
      
      - run: cargo test --verbose
```

### Cross-Compilation

Build for multiple targets:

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
          override: true
      
      - uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/bin/
            ~/.cargo/registry/index/
            ~/.cargo/registry/cache/
            ~/.cargo/git/db/
            target/
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
      
      - run: cargo build --target ${{ matrix.target }} --release
      
      - uses: actions/upload-artifact@v3
        with:
          name: binary-${{ matrix.target }}
          path: target/${{ matrix.target }}/release/myapp
```

### Code Quality Checks

```yaml
name: Code Quality

on: [push, pull_request]

jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true
          components: rustfmt, clippy
      
      - uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/bin/
            ~/.cargo/registry/index/
            ~/.cargo/registry/cache/
            ~/.cargo/git/db/
            target/
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
      
      - run: cargo fmt -- --check
      - run: cargo clippy -- -D warnings
      - run: cargo check
```

### Release Workflow

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true
      
      - run: cargo build --release
      
      - uses: softprops/action-gh-release@v1
        with:
          files: target/release/myapp
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

## GitLab CI/CD

### Basic Setup

Create `.gitlab-ci.yml`:

```yaml
stages:
  - test
  - build
  - release

variables:
  CARGO_HOME: $CI_PROJECT_DIR/.cargo

cache:
  paths:
    - .cargo/
    - target/

test:
  stage: test
  image: rust:latest
  script:
    - cargo test --verbose

build:
  stage: build
  image: rust:latest
  script:
    - cargo build --release
  artifacts:
    paths:
      - target/release/myapp
    expire_in: 1 week
```

### Multi-Platform Testing

```yaml
stages:
  - test

test:linux:
  stage: test
  image: rust:latest
  script:
    - cargo test --verbose

test:macos:
  stage: test
  tags:
    - macos
  script:
    - cargo test --verbose

test:windows:
  stage: test
  tags:
    - windows
  script:
    - cargo test --verbose
```

### Cross-Compilation

```yaml
stages:
  - build

build:linux-x86_64:
  stage: build
  image: rust:latest
  script:
    - cargo build --target x86_64-unknown-linux-gnu --release
  artifacts:
    paths:
      - target/x86_64-unknown-linux-gnu/release/myapp

build:linux-aarch64:
  stage: build
  image: rust:latest
  script:
    - apt-get update && apt-get install -y gcc-aarch64-linux-gnu
    - rustup target add aarch64-unknown-linux-gnu
    - cargo build --target aarch64-unknown-linux-gnu --release
  artifacts:
    paths:
      - target/aarch64-unknown-linux-gnu/release/myapp

build:windows:
  stage: build
  image: rust:latest
  script:
    - apt-get update && apt-get install -y mingw-w64
    - rustup target add x86_64-pc-windows-gnu
    - cargo build --target x86_64-pc-windows-gnu --release
  artifacts:
    paths:
      - target/x86_64-pc-windows-gnu/release/myapp.exe
```

### Code Quality

```yaml
stages:
  - quality

fmt:
  stage: quality
  image: rust:latest
  script:
    - rustup component add rustfmt
    - cargo fmt -- --check

clippy:
  stage: quality
  image: rust:latest
  script:
    - rustup component add clippy
    - cargo clippy -- -D warnings

check:
  stage: quality
  image: rust:latest
  script:
    - cargo check
```

### Release Pipeline

```yaml
stages:
  - test
  - build
  - release

test:
  stage: test
  image: rust:latest
  script:
    - cargo test --verbose

build:
  stage: build
  image: rust:latest
  script:
    - cargo build --release
  artifacts:
    paths:
      - target/release/myapp

release:
  stage: release
  image: rust:latest
  script:
    - cargo publish --token $CARGO_TOKEN
  only:
    - tags
```

## Best Practices

### Caching

Properly cache dependencies to speed up builds:

**GitHub Actions**:
```yaml
- uses: actions/cache@v3
  with:
    path: |
      ~/.cargo/bin/
      ~/.cargo/registry/index/
      ~/.cargo/registry/cache/
      ~/.cargo/git/db/
      target/
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
    restore-keys: |
      ${{ runner.os }}-cargo-
```

**GitLab CI**:
```yaml
cache:
  paths:
    - .cargo/
    - target/
  key: $CI_COMMIT_REF_SLUG
```

### Parallel Jobs

Use matrix strategy for parallel testing:

**GitHub Actions**:
```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
    rust: [stable, beta, nightly]
```

**GitLab CI**:
```yaml
parallel:
  matrix:
    - OS: ubuntu
      RUST: stable
    - OS: macos
      RUST: stable
    - OS: windows
      RUST: stable
```

### Secrets Management

Store sensitive data securely:

**GitHub Actions**:
```yaml
- run: cargo publish --token ${{ secrets.CARGO_TOKEN }}
```

**GitLab CI**:
```yaml
- run: cargo publish --token $CARGO_TOKEN
```

### Artifacts

Save build outputs:

**GitHub Actions**:
```yaml
- uses: actions/upload-artifact@v3
  with:
    name: binary-${{ matrix.target }}
    path: target/${{ matrix.target }}/release/myapp
```

**GitLab CI**:
```yaml
artifacts:
  paths:
    - target/release/myapp
  expire_in: 1 week
```

## Performance Optimization

### Reduce Build Time

1. **Use Incremental Compilation**:
   ```yaml
   env:
     CARGO_INCREMENTAL: 1
   ```

2. **Cache Dependencies**:
   ```yaml
   cache:
     paths:
       - .cargo/
       - target/
   ```

3. **Parallel Jobs**:
   ```yaml
   strategy:
     matrix:
       target: [x86_64, aarch64]
   ```

4. **Skip Unnecessary Checks**:
   ```yaml
   - run: cargo check --release
   ```

### Reduce Artifact Size

1. **Strip Binaries**:
   ```bash
   strip target/release/myapp
   ```

2. **Compress Artifacts**:
   ```yaml
   - run: tar -czf myapp.tar.gz target/release/myapp
   ```

3. **Set Expiration**:
   ```yaml
   artifacts:
     expire_in: 1 week
   ```

## Troubleshooting

### Cache Issues

**Problem**: Cache not being used

**Solution**: Ensure cache key is consistent:
```yaml
key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
```

### Timeout Issues

**Problem**: Build times out

**Solution**: Increase timeout or optimize build:
```yaml
timeout-minutes: 60
```

### Dependency Issues

**Problem**: Dependency resolution fails

**Solution**: Update dependencies:
```bash
cargo update
```

### Platform-Specific Failures

**Problem**: Build fails on specific platform

**Solution**: Test locally on that platform or use Docker

## Example Complete Pipeline

### GitHub Actions

```yaml
name: Complete CI/CD

on:
  push:
    branches: [main]
    tags: ['v*']
  pull_request:
    branches: [main]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/bin/
            ~/.cargo/registry/index/
            ~/.cargo/registry/cache/
            ~/.cargo/git/db/
            target/
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
      - run: cargo test --verbose

  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          components: rustfmt, clippy
      - run: cargo fmt -- --check
      - run: cargo clippy -- -D warnings

  build:
    runs-on: ubuntu-latest
    needs: [test, quality]
    strategy:
      matrix:
        target:
          - x86_64-unknown-linux-gnu
          - aarch64-unknown-linux-gnu
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          target: ${{ matrix.target }}
      - run: cargo build --target ${{ matrix.target }} --release
      - uses: actions/upload-artifact@v3
        with:
          name: binary-${{ matrix.target }}
          path: target/${{ matrix.target }}/release/myapp

  release:
    runs-on: ubuntu-latest
    needs: build
    if: startsWith(github.ref, 'refs/tags/')
    steps:
      - uses: actions/checkout@v3
      - uses: actions/download-artifact@v3
      - uses: softprops/action-gh-release@v1
        with:
          files: binary-*/myapp
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

## Related Documentation

- **[Build Configuration](build-configuration.md)** - Optimization settings
- **[Cross-Compilation](cross-compilation.md)** - Building for multiple platforms
- **[Release Automation](release-automation.md)** - Release workflows

## Resources

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [GitLab CI/CD Documentation](https://docs.gitlab.com/ci/)
- [Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html)

