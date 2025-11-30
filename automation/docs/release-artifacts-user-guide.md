# Release Artifacts User Guide

## Overview

The Release Artifacts feature provides an automated pipeline for preparing and publishing releases. It handles creating semantic version tags, generating release notes from commit history, building platform-specific binaries, and verifying artifacts before publication.

This guide covers how to use the release commands to prepare your project for public release.

## Quick Start

The simplest way to prepare a release is to run the complete pipeline:

```bash
wst release full
```

This command will:
1. Create a semantic version tag (vX.Y.Z)
2. Generate release notes from commit history
3. Build binaries for all platforms (Linux, macOS, Windows)
4. Verify all artifacts meet quality requirements

## Prerequisites

Before running release commands, ensure:

- Your project is a Git repository with remote configured
- `Cargo.toml` contains the correct version number
- All changes are committed to Git
- You have permission to push tags to the remote repository
- Your working directory is clean (no uncommitted changes)

## Release Commands

### 1. Create Release Tag

Creates a semantic version tag and pushes it to the remote repository.

```bash
wst release create-tag
```

**What it does:**
- Reads version from `Cargo.toml`
- Validates version follows semantic versioning (X.Y.Z format)
- Creates an annotated Git tag with format `vX.Y.Z`
- Verifies tag points to current commit
- Pushes tag to remote repository

**Example output:**
```
Creating release tag for version 1.2.3...
✓ Release tag created: v1.2.3
✓ Tag pushed to remote repository
```

**Troubleshooting:**
- **Tag already exists**: Delete the tag locally and remotely, then try again
  ```bash
  git tag -d v1.2.3
  git push origin :refs/tags/v1.2.3
  ```
- **Version mismatch**: Ensure `Cargo.toml` version matches the tag you want to create
- **Permission denied**: Verify you have push access to the remote repository

### 2. Generate Release Notes

Generates release notes from commit history between the previous tag and current tag.

```bash
wst release generate-notes
```

**What it does:**
- Finds the previous release tag
- Extracts all commits between previous and current tag
- Categorizes commits by type (features, bug fixes, breaking changes, documentation)
- Generates markdown-formatted release notes
- Saves to `RELEASE_NOTES.md`

**Commit Message Format:**

The release notes generator uses conventional commit format to categorize changes:

```
feat: Add new feature
fix: Fix a bug
docs: Update documentation
breaking: Breaking change
```

**Example output:**
```
Generating release notes for version 1.2.3...
✓ Release notes generated
  - Breaking changes: 1
  - Features: 5
  - Bug fixes: 3
  - Documentation: 2
✓ Release notes saved to RELEASE_NOTES.md
```

**Generated RELEASE_NOTES.md structure:**
```markdown
# Release 1.2.3

## Breaking Changes
- [#123] Breaking change description

## Features
- [#124] New feature 1
- [#125] New feature 2

## Bug Fixes
- [#126] Fixed issue 1
- [#127] Fixed issue 2

## Documentation
- [#128] Updated guide
```

**Troubleshooting:**
- **No commits found**: Ensure you have created a previous release tag
- **Empty categories**: Check that commit messages follow conventional commit format
- **Issue links not appearing**: Ensure commit messages include issue references (e.g., `#123`, `fixes #456`)

### 3. Prepare Binaries

Builds platform-specific binaries for all supported platforms.

```bash
wst release prepare-binaries
```

**What it does:**
- Builds release binaries for:
  - Linux x86_64 (musl for portability)
  - macOS x86_64
  - macOS ARM64 (Apple Silicon)
  - Windows x86_64
- Strips debug symbols and optimizes for size
- Generates SHA256 checksums for each binary
- Creates platform-specific archives (tar.gz for Unix, zip for Windows)
- Saves checksums to `SHA256SUMS`

**Example output:**
```
Preparing binaries for version 1.2.3...
✓ Binaries prepared
  - Linux x86_64 (15234567 bytes, SHA256: a1b2c3d4...)
  - macOS x86_64 (12345678 bytes, SHA256: e5f6g7h8...)
  - macOS ARM64 (11234567 bytes, SHA256: i9j0k1l2...)
  - Windows x86_64 (14234567 bytes, SHA256: m3n4o5p6...)
✓ Checksums generated and saved to SHA256SUMS
```

**Artifacts created:**
- `target/release/wst-linux-x86_64.tar.gz`
- `target/release/wst-macos-x86_64.tar.gz`
- `target/release/wst-macos-arm64.tar.gz`
- `target/release/wst-windows-x86_64.zip`
- `SHA256SUMS` (checksums for all binaries)

**Troubleshooting:**
- **Build fails**: Ensure all dependencies are installed and code compiles
- **Cross-compilation issues**: Install required cross-compilation targets
  ```bash
  rustup target add x86_64-unknown-linux-musl
  rustup target add aarch64-apple-darwin
  ```
- **Disk space**: Binary builds require significant disk space; ensure you have at least 5GB free

### 4. Verify Artifacts

Verifies all artifacts meet quality and functional requirements.

```bash
wst release verify
```

**What it does:**
- Executes each binary with `--version` and verifies output matches release version
- Executes each binary with `--help` and verifies help text is displayed
- Runs full test suite and verifies all tests pass
- Verifies checksums are valid (SHA256 round-trip verification)
- Generates verification report

**Example output:**
```
Verifying artifacts for version 1.2.3...
✓ Verification report generated
  - Total checks: 12
  ✓ Binary version check (Linux x86_64): PASSED
  ✓ Binary help text check (Linux x86_64): PASSED
  ✓ Checksum verification (Linux x86_64): PASSED
  ✓ Binary version check (macOS x86_64): PASSED
  ✓ Binary help text check (macOS x86_64): PASSED
  ✓ Checksum verification (macOS x86_64): PASSED
  ✓ Binary version check (macOS ARM64): PASSED
  ✓ Binary help text check (macOS ARM64): PASSED
  ✓ Checksum verification (macOS ARM64): PASSED
  ✓ Binary version check (Windows x86_64): PASSED
  ✓ Binary help text check (Windows x86_64): PASSED
  ✓ Checksum verification (Windows x86_64): PASSED
✓ All verification checks passed
✓ Verification report saved to VERIFICATION_REPORT.md
```

**Verification checks:**
1. **Binary version check**: Verifies `--version` output matches release version
2. **Binary help text check**: Verifies `--help` output is available and complete
3. **Test suite check**: Verifies all tests pass
4. **Checksum verification**: Verifies SHA256 checksums are valid

**Troubleshooting:**
- **Version mismatch**: Ensure binary version output matches the release version
- **Help text missing**: Verify `--help` flag is implemented in CLI
- **Tests failing**: Fix failing tests before running verification
- **Checksum mismatch**: Regenerate binaries and checksums

### 5. Complete Release Pipeline

Runs all release operations in sequence.

```bash
wst release full
```

**What it does:**
- Runs all four release operations in order:
  1. Create release tag
  2. Generate release notes
  3. Prepare binaries
  4. Verify artifacts
- If any step fails, attempts to rollback previous steps
- Generates a release summary

**Example output:**
```
Starting release pipeline for version 1.2.3...

Creating release tag for version 1.2.3...
✓ Release tag created: v1.2.3
✓ Tag pushed to remote repository

Generating release notes for version 1.2.3...
✓ Release notes generated
  - Breaking changes: 1
  - Features: 5
  - Bug fixes: 3
  - Documentation: 2
✓ Release notes saved to RELEASE_NOTES.md

Preparing binaries for version 1.2.3...
✓ Binaries prepared
  - Linux x86_64 (15234567 bytes, SHA256: a1b2c3d4...)
  - macOS x86_64 (12345678 bytes, SHA256: e5f6g7h8...)
  - macOS ARM64 (11234567 bytes, SHA256: i9j0k1l2...)
  - Windows x86_64 (14234567 bytes, SHA256: m3n4o5p6...)
✓ Checksums generated and saved to SHA256SUMS

Verifying artifacts for version 1.2.3...
✓ All verification checks passed
✓ Verification report saved to VERIFICATION_REPORT.md

✓ Release pipeline completed successfully

Release Summary:
  Version: 1.2.3
  Tag: v1.2.3
  Binaries: 4
  Verification: PASSED

Artifacts are ready for publication!
```

**Skipping steps:**

You can skip specific steps using the `--skip` flag:

```bash
wst release full --skip verify
```

This is useful if you want to skip verification and publish immediately.

## Release Workflow

### Step-by-Step Release Process

1. **Prepare your code**
   - Ensure all changes are committed
   - Update `Cargo.toml` with new version number
   - Commit version bump: `git commit -m "Bump version to 1.2.3"`

2. **Create release tag**
   ```bash
   wst release create-tag
   ```

3. **Generate release notes**
   ```bash
   wst release generate-notes
   ```
   - Review `RELEASE_NOTES.md`
   - Edit if needed to add context or clarifications

4. **Prepare binaries**
   ```bash
   wst release prepare-binaries
   ```
   - This may take several minutes depending on your system

5. **Verify artifacts**
   ```bash
   wst release verify
   ```
   - Review `VERIFICATION_REPORT.md`
   - Ensure all checks passed

6. **Publish artifacts**
   - Upload binaries to GitHub Releases
   - Upload to package registries (crates.io, npm, etc.)
   - Announce release on social media

### Alternative: One-Command Release

For experienced users, run the complete pipeline:

```bash
wst release full
```

This runs all steps in sequence and is equivalent to running each command individually.

## Configuration

### Version Management

The release system reads the version from `Cargo.toml`:

```toml
[package]
name = "wst"
version = "1.2.3"
```

Update this file before creating a release tag.

### Artifact Output Directory

Binaries and checksums are saved to:
- `target/release/` (default)

You can customize this by setting the `RELEASE_ARTIFACTS_DIR` environment variable:

```bash
export RELEASE_ARTIFACTS_DIR=/path/to/artifacts
wst release prepare-binaries
```

### Commit Message Format

The release notes generator uses conventional commit format:

- `feat:` - New features
- `fix:` - Bug fixes
- `docs:` - Documentation changes
- `breaking:` - Breaking changes

Example commit messages:

```
feat: Add support for custom themes
fix: Resolve memory leak in parser
docs: Update installation guide
breaking: Remove deprecated API endpoints
```

## Common Scenarios

### Scenario 1: First Release

For your first release, there may be no previous tag:

```bash
wst release full
```

The system will:
- Create tag `v1.0.0`
- Generate release notes from all commits
- Build binaries
- Verify artifacts

### Scenario 2: Patch Release

For a patch release (e.g., 1.2.2 → 1.2.3):

1. Update `Cargo.toml` version to `1.2.3`
2. Commit: `git commit -m "Bump version to 1.2.3"`
3. Run: `wst release full`

### Scenario 3: Major Release with Breaking Changes

For a major release with breaking changes:

1. Update `Cargo.toml` version to `2.0.0`
2. Ensure commit messages include `breaking:` prefix for breaking changes
3. Commit: `git commit -m "Bump version to 2.0.0"`
4. Run: `wst release full`

The release notes will highlight breaking changes prominently.

### Scenario 4: Release with Manual Notes

If you want to customize release notes:

1. Run: `wst release create-tag`
2. Run: `wst release generate-notes`
3. Edit `RELEASE_NOTES.md` manually
4. Run: `wst release prepare-binaries`
5. Run: `wst release verify`

### Scenario 5: Dry Run (No Tag Push)

To test the release process without pushing tags:

1. Run: `wst release create-tag` (creates local tag only)
2. Run: `wst release generate-notes`
3. Run: `wst release prepare-binaries`
4. Run: `wst release verify`
5. Review artifacts
6. Delete tag if needed: `git tag -d v1.2.3`

## Error Messages and Troubleshooting

### Error: "Version mismatch"

**Cause**: `Cargo.toml` version doesn't match the tag being created.

**Solution**: Update `Cargo.toml` to the correct version:

```toml
[package]
version = "1.2.3"
```

### Error: "Tag already exists"

**Cause**: A tag with this name already exists.

**Solution**: Delete the existing tag:

```bash
git tag -d v1.2.3
git push origin :refs/tags/v1.2.3
```

Then try again.

### Error: "No commits found"

**Cause**: No commits exist between the previous tag and current commit.

**Solution**: Ensure you have made commits since the last release:

```bash
git log --oneline v1.2.2..HEAD
```

### Error: "Build failed"

**Cause**: Code doesn't compile or dependencies are missing.

**Solution**: 
1. Ensure code compiles: `cargo build --release`
2. Install missing dependencies
3. Fix compilation errors
4. Try again

### Error: "Verification failed"

**Cause**: One or more verification checks failed.

**Solution**: Review `VERIFICATION_REPORT.md` for details:

```bash
cat VERIFICATION_REPORT.md
```

Common issues:
- Binary version output doesn't match release version
- Help text is missing or incomplete
- Tests are failing
- Checksums don't match

## Best Practices

1. **Always test before releasing**
   - Run full test suite: `cargo test`
   - Build locally: `cargo build --release`
   - Test binaries manually

2. **Use semantic versioning**
   - MAJOR.MINOR.PATCH (e.g., 1.2.3)
   - Increment MAJOR for breaking changes
   - Increment MINOR for new features
   - Increment PATCH for bug fixes

3. **Write clear commit messages**
   - Use conventional commit format
   - Include issue references (e.g., `fixes #123`)
   - Keep messages concise and descriptive

4. **Review release notes**
   - Check generated `RELEASE_NOTES.md`
   - Add context or clarifications if needed
   - Ensure all important changes are documented

5. **Verify artifacts**
   - Always run verification before publishing
   - Test binaries on target platforms if possible
   - Verify checksums match

6. **Keep release history**
   - Archive release notes and verification reports
   - Tag releases in Git
   - Document any manual steps taken

## See Also

- [Release Artifacts API Reference](./release-artifacts-api-reference.md)
- [Release Artifacts Troubleshooting](./release-artifacts-troubleshooting.md)
- [Semantic Versioning](https://semver.org/)
- [Conventional Commits](https://www.conventionalcommits.org/)
