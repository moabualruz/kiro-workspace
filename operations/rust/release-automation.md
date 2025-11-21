# Release Automation

## Overview

This guide covers automating the entire release process for Rust projects, from version bumping through publishing to multiple channels. Automation ensures consistency and reduces manual errors.

## Release Workflow

### Manual Release Steps

1. **Prepare**: Update version, changelog, and documentation
2. **Test**: Run full test suite and quality checks
3. **Build**: Compile for all target platforms
4. **Tag**: Create git tag for release
5. **Publish**: Push to crates.io and GitHub Releases
6. **Announce**: Notify users of new release

### Automated Workflow

Automate these steps using CI/CD and release tools.

## Tools for Release Automation

### cargo-release

Automates versioning, tagging, and publishing.

**Install**:
```bash
cargo install cargo-release
```

**Configuration** in `Cargo.toml`:

```toml
[package.metadata.release]
pre-release-commit-message = "chore: release {{version}}"
pre-release-replacements = [
    {file = "README.md", search = "myapp = \"[^\"]+\"", replace = "myapp = \"{{version}}\""},
]
tag-message = "Release {{version}}"
tag-prefix = "v"
consolidate-commits = true
```

**Usage**:

```bash
# Dry run to see what will happen
cargo release --dry-run

# Perform release
cargo release

# Release specific version
cargo release 1.2.3

# Release with specific level
cargo release patch
cargo release minor
cargo release major
```

### release-plz

Automated semantic versioning and changelog generation.

**Install**:
```bash
cargo install release-plz
```

**Configuration** in `release-plz.toml`:

```toml
[workspace]
changelog_update = true
git_push = true
git_tag = true
publish = true

[changelog]
# Changelog configuration
```

**Usage**:

```bash
# Create release PR
release-plz create-pr

# Publish release
release-plz publish
```

## GitHub Actions Release Workflow

### Complete Release Pipeline

Create `.github/workflows/release.yml`:

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  test:
    runs-on: ubuntu-latest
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

  build:
    needs: test
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
            artifact: myapp
          - os: macos-latest
            target: x86_64-apple-darwin
            artifact: myapp
          - os: macos-latest
            target: aarch64-apple-darwin
            artifact: myapp
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            artifact: myapp.exe
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          target: ${{ matrix.target }}
      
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
      
      - run: |
          mkdir -p artifacts
          cp target/${{ matrix.target }}/release/${{ matrix.artifact }} artifacts/myapp-${{ matrix.target }}
      
      - uses: actions/upload-artifact@v3
        with:
          name: artifacts-${{ matrix.target }}
          path: artifacts/

  publish:
    needs: build
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - run: cargo publish --token ${{ secrets.CARGO_TOKEN }}
      
      - uses: actions/download-artifact@v3
        with:
          path: artifacts
      
      - run: |
          mkdir -p release-artifacts
          find artifacts -type f -name "myapp-*" -exec cp {} release-artifacts/ \;
      
      - run: |
          cd release-artifacts
          sha256sum * > SHA256SUMS
          cat SHA256SUMS
      
      - uses: softprops/action-gh-release@v1
        with:
          files: release-artifacts/*
          body_path: CHANGELOG.md
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

### Automated Version Bumping

Create `.github/workflows/version-bump.yml`:

```yaml
name: Version Bump

on:
  workflow_dispatch:
    inputs:
      bump:
        description: 'Version bump type'
        required: true
        default: 'patch'
        type: choice
        options:
          - patch
          - minor
          - major

jobs:
  bump:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
        with:
          token: ${{ secrets.GITHUB_TOKEN }}
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - run: cargo install cargo-release
      
      - run: cargo release ${{ github.event.inputs.bump }} --execute
      
      - uses: actions/create-github-app-token@v1
        id: app-token
        with:
          app-id: ${{ secrets.APP_ID }}
          private-key: ${{ secrets.APP_PRIVATE_KEY }}
      
      - run: git push origin main --tags
        env:
          GITHUB_TOKEN: ${{ steps.app-token.outputs.token }}
```

## GitLab CI Release Workflow

### Complete Release Pipeline

Create `.gitlab-ci.yml`:

```yaml
stages:
  - test
  - build
  - publish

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

build:linux:
  stage: build
  image: rust:latest
  script:
    - cargo build --target x86_64-unknown-linux-gnu --release
  artifacts:
    paths:
      - target/x86_64-unknown-linux-gnu/release/myapp
    expire_in: 1 week
  only:
    - tags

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
    expire_in: 1 week
  only:
    - tags

publish:crates:
  stage: publish
  image: rust:latest
  script:
    - cargo publish --token $CARGO_TOKEN
  only:
    - tags

publish:release:
  stage: publish
  image: registry.gitlab.com/gitlab-org/release-cli:latest
  script:
    - echo "Creating release"
  release:
    tag_name: $CI_COMMIT_TAG
    description: $CI_COMMIT_MESSAGE
    assets:
      links:
        - name: Linux Binary
          url: $CI_PROJECT_URL/-/jobs/$CI_JOB_ID/artifacts/raw/target/x86_64-unknown-linux-gnu/release/myapp
        - name: Windows Binary
          url: $CI_PROJECT_URL/-/jobs/$CI_JOB_ID/artifacts/raw/target/x86_64-pc-windows-gnu/release/myapp.exe
  only:
    - tags
```

## Release Checklist

Before releasing, verify:

- [ ] All tests pass
- [ ] Code quality checks pass (clippy, fmt)
- [ ] Documentation is up-to-date
- [ ] CHANGELOG.md is updated
- [ ] Version number is bumped
- [ ] Git tag is created
- [ ] Binaries build for all platforms
- [ ] Binaries are tested on target platforms
- [ ] Checksums are generated
- [ ] Release notes are written
- [ ] crates.io publish succeeds
- [ ] GitHub Release is created
- [ ] Package managers are updated
- [ ] Users are notified

## Automated Release Script

Create `scripts/release.sh`:

```bash
#!/bin/bash

set -e

VERSION=$1

if [ -z "$VERSION" ]; then
    echo "Usage: $0 <version>"
    exit 1
fi

echo "Releasing version $VERSION..."

# Update version
sed -i "s/version = \".*\"/version = \"$VERSION\"/" Cargo.toml

# Update changelog
echo "## [$VERSION] - $(date +%Y-%m-%d)" >> CHANGELOG.md

# Commit
git add Cargo.toml CHANGELOG.md
git commit -m "chore: release $VERSION"

# Tag
git tag -a "v$VERSION" -m "Release $VERSION"

# Build
cargo build --release

# Test
cargo test --release

# Publish
cargo publish --token "$CARGO_TOKEN"

# Push
git push origin main
git push origin "v$VERSION"

echo "Release $VERSION complete!"
```

## Continuous Release

### Automatic Patch Releases

Create `.github/workflows/auto-patch.yml`:

```yaml
name: Auto Patch Release

on:
  schedule:
    - cron: '0 0 * * 0'  # Weekly

jobs:
  patch:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - run: cargo install cargo-release
      
      - run: cargo release patch --execute
```

### Nightly Releases

Create `.github/workflows/nightly.yml`:

```yaml
name: Nightly Release

on:
  schedule:
    - cron: '0 2 * * *'  # Daily at 2 AM

jobs:
  nightly:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - run: cargo build --release
      
      - uses: softprops/action-gh-release@v1
        with:
          files: target/release/myapp
          tag_name: nightly
          prerelease: true
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

## Troubleshooting

### Publish Fails

**Problem**: `cargo publish` fails

**Solution**:
1. Check crates.io token: `cargo login`
2. Verify Cargo.toml is valid
3. Check for duplicate version
4. Review error message for details

### Tag Already Exists

**Problem**: Git tag already exists

**Solution**:
```bash
# Delete local tag
git tag -d v1.0.0

# Delete remote tag
git push origin :refs/tags/v1.0.0

# Recreate tag
git tag -a v1.0.0 -m "Release 1.0.0"
git push origin v1.0.0
```

### Build Fails on CI

**Problem**: Build succeeds locally but fails on CI

**Solution**:
1. Check CI environment matches local
2. Verify all dependencies are specified
3. Check for platform-specific issues
4. Review CI logs for detailed errors

## Best Practices

1. **Automate Everything**: Reduce manual steps
2. **Test Before Release**: Run full test suite
3. **Use Semantic Versioning**: Follow SemVer strictly
4. **Document Changes**: Maintain detailed changelog
5. **Sign Releases**: Use GPG signatures
6. **Provide Checksums**: Help users verify downloads
7. **Test Packages**: Verify on target platforms
8. **Notify Users**: Announce releases
9. **Keep History**: Archive old releases
10. **Monitor Failures**: Alert on release failures

## Related Documentation

- **[Versioning Strategies](versioning-strategies.md)** - Version management
- **[Packaging and Distribution](packaging-distribution.md)** - Distributing binaries
- **[CI/CD Pipelines](ci-cd-pipelines.md)** - Build automation

## Resources

- [cargo-release](https://github.com/crate-ci/cargo-release)
- [release-plz](https://release-plz.ieni.dev/)
- [GitHub Actions](https://docs.github.com/en/actions)
- [GitLab CI/CD](https://docs.gitlab.com/ci/)
- [Cargo Book: Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)

