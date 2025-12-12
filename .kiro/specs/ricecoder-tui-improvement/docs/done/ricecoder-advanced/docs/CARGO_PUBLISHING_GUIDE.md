# Publishing RiceCoder on Cargo

**Date**: December 9, 2025

**Purpose**: Complete guide for publishing RiceCoder crates to crates.io

---

## Overview

RiceCoder is a workspace with multiple crates. Each crate is published independently to crates.io in dependency order. This guide covers all steps from preparation to publication.

**Important**: The root `Cargo.toml` is for integration tests only (`publish = false`). Individual crates in `crates/` are published separately.

---

## Publishing Order

RiceCoder crates must be published in dependency order. Publish self-contained crates first, then crates that depend on them.

### Recommended Publishing Order

1. **Foundation Crates** (no internal dependencies):
   - `ricecoder-storage` - Storage and configuration
   - `ricecoder-specs` - Specification models
   - `ricecoder-research` - Research utilities

2. **Core Crates** (depend on foundation):
   - `ricecoder-providers` - Provider interfaces
   - `ricecoder-permissions` - Permission system
   - `ricecoder-files` - File operations
   - `ricecoder-generation` - Code generation

3. **Feature Crates** (depend on core):
   - `ricecoder-lsp` - LSP support
   - `ricecoder-completion` - Code completion
   - `ricecoder-refactoring` - Refactoring engine
   - `ricecoder-learning` - Learning system

4. **Advanced Crates** (depend on features):
   - `ricecoder-agents` - Agent framework
   - `ricecoder-workflows` - Workflow execution
   - `ricecoder-execution` - Execution engine

5. **UI and Integration**:
   - `ricecoder-tui` - Terminal UI
   - `ricecoder-cli` - CLI interface
   - `ricecoder-ide` - IDE integration

### Checking Dependencies

Before publishing, verify a crate has no unpublished internal dependencies:

```bash
cd crates/ricecoder-storage
cargo tree --depth 1 | grep ricecoder
# Should show no ricecoder dependencies
```

---

## Prerequisites

### 1. Cargo Account

Create a crates.io account:

1. Go to https://crates.io
2. Click "Log in with GitHub"
3. Authorize the application
4. Complete your profile

### 2. API Token

Generate an API token:

1. Go to https://crates.io/me
2. Click "API Tokens"
3. Click "New Token"
4. Copy the token

### 3. Configure Cargo

Store your API token locally:

```bash
cargo login YOUR_API_TOKEN
```

This creates `~/.cargo/credentials.toml` with your token.

**Security**: Never commit this file or share your token.

---

## Pre-Publication Checklist

### 1. Verify Cargo.toml

Check `projects/ricecoder/Cargo.toml`:

```toml
[package]
name = "ricecoder"
version = "0.1.71"
edition = "2021"
authors = ["RiceCoder Contributors"]
license = "MIT"
repository = "https://github.com/moabualruz/ricecoder"
homepage = "https://github.com/moabualruz/ricecoder"
documentation = "https://github.com/moabualruz/ricecoder/wiki"
keywords = ["ai", "coding", "assistant", "cli", "spec-driven"]
categories = ["command-line-utilities", "development-tools"]
description = "Terminal-first, spec-driven coding assistant"
readme = "README.md"
```

**Required Fields**:
- ✅ `name` - Package name (must be unique on crates.io)
- ✅ `version` - Semantic version (must increase with each publish)
- ✅ `edition` - Rust edition (2021 recommended)
- ✅ `authors` - Author information
- ✅ `license` - License identifier (MIT, Apache-2.0, etc.)
- ✅ `description` - Short description (max 160 chars)

**Recommended Fields**:
- ✅ `repository` - GitHub repository URL
- ✅ `homepage` - Project homepage
- ✅ `documentation` - Documentation URL
- ✅ `keywords` - Search keywords (max 5)
- ✅ `categories` - Categories (max 5)
- ✅ `readme` - Path to README

### 2. Update Version

Increment version following semantic versioning:

```toml
# Current
version = "0.1.71"

# Next patch (bug fixes)
version = "0.1.72"

# Next minor (new features)
version = "0.2.0"

# Next major (breaking changes)
version = "1.0.0"
```

Update in `Cargo.toml`:

```toml
[workspace.package]
version = "0.1.72"
```

### 3. Update CHANGELOG

Add entry to `CHANGELOG.md`:

```markdown
## [0.1.72] - 2025-12-09

### Added
- Installation scripts for all platforms
- Curl-based remote installation
- Comprehensive installation documentation

### Fixed
- Removed non-existent domain references
- Updated all installation URLs

### Changed
- Installation now builds from source via curl
```

### 4. Verify License

Ensure `LICENSE.md` exists and matches `license` field in Cargo.toml:

```bash
# Check license file exists
ls -la projects/ricecoder/LICENSE.md

# Verify license type
head -5 projects/ricecoder/LICENSE.md
```

### 5. Test Build

Build in release mode:

```bash
cd projects/ricecoder
cargo build --release
```

Verify no warnings:

```bash
cargo clippy --release
```

### 6. Run Tests

Run all tests:

```bash
cargo test --release
```

Ensure all tests pass.

### 7. Check Documentation

Verify documentation builds:

```bash
cargo doc --no-deps --release
```

### 8. Verify README

Ensure `README.md` exists and is well-formatted:

```bash
ls -la projects/ricecoder/README.md
wc -l projects/ricecoder/README.md
```

---

## Publishing Steps

### Step 1: Verify Dependencies

Check that the crate has no unpublished internal dependencies:

```bash
cd crates/ricecoder-storage
cargo tree --depth 1 | grep ricecoder
```

If it shows ricecoder dependencies, those must be published first.

### Step 2: Dry Run

Test publication without actually publishing:

```bash
cd crates/ricecoder-storage
cargo publish --dry-run
```

This will:
- Verify all files are included
- Check Cargo.toml validity
- Validate package metadata
- Ensure no issues exist

**Expected Output**:

```
Packaging ricecoder-storage v0.1.0 (...)
Verifying ricecoder-storage v0.1.0 (...)
Compiling ricecoder-storage v0.1.0
Finished `dev` profile [unoptimized + debuginfo] target(s) in X.XXs
Uploading ricecoder-storage v0.1.0 to registry `crates-io`
warning: aborting upload due to dry run
```

### Step 3: Publish

Publish to crates.io:

```bash
cd crates/ricecoder-storage
cargo publish
```

**Expected Output**:

```
Packaging ricecoder-storage v0.1.0 (...)
Verifying ricecoder-storage v0.1.0 (...)
Compiling ricecoder-storage v0.1.0
Finished `dev` profile [unoptimized + debuginfo] target(s) in X.XXs
Uploading ricecoder-storage v0.1.0 to registry `crates-io`
Uploaded ricecoder-storage v0.1.0 to registry `crates-io`
```

### Step 4: Wait for Availability

After publishing, wait a few seconds for the crate to be available on crates.io:

```bash
# Check on crates.io (may take a few seconds)
curl https://crates.io/api/v1/crates/ricecoder-storage

# Or visit
https://crates.io/crates/ricecoder-storage
```

### Step 5: Publish Dependent Crates

Once a crate is published, dependent crates can be published:

```bash
# After ricecoder-storage is published, publish ricecoder-generation
cd crates/ricecoder-generation
cargo publish --dry-run
cargo publish
```

### Step 6: Repeat for All Crates

Follow the publishing order and repeat steps 1-5 for each crate.

---

## Post-Publication

### 1. Verify All Crates Published

Verify all crates are available on crates.io:

```bash
# Check each crate
curl https://crates.io/api/v1/crates/ricecoder-storage
curl https://crates.io/api/v1/crates/ricecoder-generation
curl https://crates.io/api/v1/crates/ricecoder-lsp
# ... etc for all crates
```

### 2. Create Git Tag

Tag the release:

```bash
git tag -a v0.1.72 -m "Release v0.1.72 - All crates published"
git push origin v0.1.72
```

### 3. Create GitHub Release

Create release on GitHub:

1. Go to [GitHub Releases](https://github.com/moabualruz/ricecoder/releases)
2. Click "Draft a new release"
3. Select tag: `v0.1.72`
4. Title: `RiceCoder v0.1.72`
5. Description: Include list of published crates and changes
6. Publish release

### 4. Update Documentation

Update installation documentation:

```bash
# Update README.md with new version
# Update INSTALLATION.md with new version
# Update wiki pages with new version
```

### 5. Announce Release

Announce on:
- GitHub Discussions
- Discord (if applicable)
- Twitter/X (if applicable)
- Community forums

---

## Cargo.toml Configuration

### Complete Example (Foundation Crate)

```toml
[package]
name = "ricecoder-storage"
version = "0.1.0"
edition = "2021"
authors = ["RiceCoder Contributors"]
license = "MIT"
repository = "https://github.com/moabualruz/ricecoder"
homepage = "https://github.com/moabualruz/ricecoder"
documentation = "https://github.com/moabualruz/ricecoder/wiki"
keywords = ["ai", "coding", "assistant", "storage"]
categories = ["development-tools"]
description = "Storage and configuration management for RiceCoder"
readme = "README.md"

[lib]
name = "ricecoder_storage"
path = "src/lib.rs"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_yaml = "0.9"
thiserror = "1.0"
tokio = { version = "1.0", features = ["full"] }
```

### Complete Example (Feature Crate with Dependencies)

```toml
[package]
name = "ricecoder-lsp"
version = "0.1.71"
edition = "2021"
authors = ["RiceCoder Contributors"]
license = "MIT"
repository = "https://github.com/moabualruz/ricecoder"
homepage = "https://github.com/moabualruz/ricecoder"
documentation = "https://github.com/moabualruz/ricecoder/wiki"
keywords = ["ai", "coding", "lsp", "language-server"]
categories = ["development-tools"]
description = "LSP (Language Server Protocol) support for RiceCoder"
readme = "README.md"

[lib]
name = "ricecoder_lsp"
path = "src/lib.rs"

[dependencies]
ricecoder-storage = "0.1"
ricecoder-providers = "0.1"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "1.0"
tokio = { version = "1.0", features = ["full"] }
```

### Key Fields Explained

**name**: Package name on crates.io
- Must be unique
- Use lowercase with hyphens
- Example: `ricecoder`

**version**: Semantic version
- Format: `MAJOR.MINOR.PATCH`
- Example: `0.1.72`

**edition**: Rust edition
- `2021` (recommended)
- `2018` (older)

**license**: SPDX license identifier
- `MIT` (recommended for open source)
- `Apache-2.0`
- `GPL-3.0`
- See: https://spdx.org/licenses/

**repository**: GitHub repository URL
- Format: `https://github.com/user/repo`

**keywords**: Search keywords
- Max 5 keywords
- Lowercase, hyphenated
- Example: `["ai", "coding", "assistant", "cli", "spec-driven"]`

**categories**: Package categories
- Max 5 categories
- Must be valid crates.io categories
- See: https://crates.io/category_slugs

**description**: Short description
- Max 160 characters
- No newlines
- Clear and concise

---

## Troubleshooting

### Issue: "no matching package named `ricecoder-X` found"

**Problem**: A crate depends on another ricecoder crate that hasn't been published yet.

**Solution**:
1. Check the publishing order (see Publishing Order section)
2. Publish the dependency first
3. Wait a few seconds for crates.io to index it
4. Then publish the dependent crate

**Example**:
```bash
# ricecoder-lsp depends on ricecoder-completion
# Error: no matching package named `ricecoder-completion` found

# Solution: Publish ricecoder-completion first
cd crates/ricecoder-completion
cargo publish

# Wait 5-10 seconds, then publish ricecoder-lsp
cd ../ricecoder-lsp
cargo publish
```

### Issue: "Name already exists"

**Problem**: Package name is already taken on crates.io.

**Solution**:
1. Choose a different name
2. Check [crates.io search](https://crates.io/search?q=ricecoder)
3. Update `name` in Cargo.toml
4. Update binary name if needed

### Issue: "Version already exists"

**Problem**: Version has already been published.

**Solution**:
1. Increment version number
2. Update `version` in Cargo.toml
3. Update CHANGELOG.md
4. Commit and push changes
5. Try publishing again

### Issue: "Unauthorized"

**Problem**: API token is invalid or expired.

**Solution**:
1. Generate new API token on [crates.io](https://crates.io/me)
2. Run `cargo login NEW_TOKEN`
3. Try publishing again

### Issue: "Documentation build failed"

**Problem**: Documentation doesn't build.

**Solution**:
1. Run `cargo doc --no-deps`
2. Fix any documentation errors
3. Ensure all public items have doc comments
4. Try publishing again

### Issue: "Missing required field"

**Problem**: Cargo.toml is missing required fields.

**Solution**:
1. Check error message for missing field
2. Add field to Cargo.toml
3. Verify format is correct
4. Try publishing again

### Issue: "License file not found"

**Problem**: LICENSE.md doesn't exist.

**Solution**:
1. Create LICENSE.md with license text
2. Ensure filename matches `license` field
3. Verify file is in project root
4. Try publishing again

### Issue: "cannot be published"

**Problem**: Crate has `publish = false` in Cargo.toml.

**Solution**:
1. Check if this is intentional (e.g., integration tests)
2. If should be published, remove or change `publish = false`
3. Set `publish = true` or remove the line entirely
4. Try publishing again

**Example**:
```toml
# Before (cannot publish)
[package]
publish = false

# After (can publish)
[package]
# Remove the line or set to true
```

---

## Best Practices

### 1. Semantic Versioning

Follow semantic versioning:

```
MAJOR.MINOR.PATCH

0.1.72
│ │ └─ Patch: Bug fixes, no new features
│ └─── Minor: New features, backward compatible
└───── Major: Breaking changes
```

### 2. Dependency Management

Keep dependencies synchronized:

- Update all crates to same version in workspace
- Use workspace dependencies for consistency
- Test all crates together before publishing
- Publish in dependency order

### 3. Changelog

Maintain detailed CHANGELOG.md:

```markdown
## [0.1.72] - 2025-12-09

### Added
- New features

### Changed
- Modified features

### Fixed
- Bug fixes

### Removed
- Removed features

### Deprecated
- Deprecated features
```

### 4. Documentation

Ensure comprehensive documentation:

- README.md with examples
- Doc comments on public items
- Examples in documentation
- Link to full documentation

### 5. Testing

Test before publishing:

```bash
# Run all tests
cargo test --release

# Check for warnings
cargo clippy --release

# Build documentation
cargo doc --no-deps --release

# Dry run
cargo publish --dry-run
```

### 6. Publishing Order

Always publish in dependency order:

1. Foundation crates (no internal dependencies)
2. Core crates (depend on foundation)
3. Feature crates (depend on core)
4. Advanced crates (depend on features)
5. UI and integration crates

### 7. Git Tags

Tag releases:

```bash
git tag -a v0.1.72 -m "Release v0.1.72"
git push origin v0.1.72
```

---

## Publishing Workflow

### Complete Workflow for Single Crate

```bash
# 1. Navigate to crate
cd crates/ricecoder-storage

# 2. Verify dependencies
cargo tree --depth 1 | grep ricecoder
# Should show no ricecoder dependencies

# 3. Test build
cargo build --release
cargo test --release
cargo clippy --release

# 4. Dry run
cargo publish --dry-run

# 5. Publish
cargo publish

# 6. Verify on crates.io (wait 5-10 seconds)
curl https://crates.io/api/v1/crates/ricecoder-storage
```

### Complete Workflow for All Crates

```bash
# 1. Update version in workspace Cargo.toml
vim Cargo.toml
# Update [workspace.package] version = "0.1.72"

# 2. Update CHANGELOG.md
vim CHANGELOG.md
# Add release notes

# 3. Commit changes
git add Cargo.toml CHANGELOG.md
git commit -m "Bump version to 0.1.72"

# 4. Publish foundation crates (no internal dependencies)
cd crates/ricecoder-storage
cargo publish --dry-run
cargo publish

# 5. Wait for crates.io to index
sleep 10

# 6. Publish core crates (depend on foundation)
cd ../ricecoder-providers
cargo publish --dry-run
cargo publish

# 7. Continue with remaining crates in order
# (See Publishing Order section)

# 8. Create git tag
git tag -a v0.1.72 -m "Release v0.1.72 - All crates published"
git push origin v0.1.72

# 9. Create GitHub release
# Go to https://github.com/moabualruz/ricecoder/releases
# Create release from tag v0.1.72

# 10. Verify all crates published
curl https://crates.io/api/v1/crates/ricecoder-storage
curl https://crates.io/api/v1/crates/ricecoder-providers
# ... etc for all crates
```

---

## Crates.io Categories

Valid categories for RiceCoder crates:

- `command-line-utilities` - CLI tools
- `development-tools` - Development tools
- `development-tools::cargo-plugins` - Cargo plugins (if applicable)

See full list: [crates.io categories](https://crates.io/category_slugs)

---

## Crates.io Keywords

Recommended keywords:

- `ai` - Artificial Intelligence
- `coding` - Coding/Programming
- `assistant` - Assistant tool
- `cli` - Command-line interface
- `spec-driven` - Specification-driven development

---

## Maintenance

### Regular Updates

After publishing:

1. Monitor issues on crates.io
2. Keep dependencies current
3. Apply security patches immediately
4. Release patches for bugs
5. Release minor versions for features

### Yanking Versions

If a version has critical issues:

```bash
# Yank a version (prevent new installations)
cargo yank --vers 0.1.72

# Unyank a version
cargo yank --vers 0.1.72 --undo
```

---

## Resources

- [Crates.io](https://crates.io)
- [Cargo Publishing Guide](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [Semantic Versioning](https://semver.org/)
- [SPDX Licenses](https://spdx.org/licenses/)

---

## Checklist

Before publishing each crate:

- [ ] No unpublished internal dependencies
- [ ] Version updated in Cargo.toml
- [ ] CHANGELOG.md updated
- [ ] LICENSE.md exists and is correct
- [ ] README.md is complete and well-formatted
- [ ] All tests pass: `cargo test --release`
- [ ] No clippy warnings: `cargo clippy --release`
- [ ] Documentation builds: `cargo doc --no-deps --release`
- [ ] Dry run succeeds: `cargo publish --dry-run`
- [ ] Git changes committed
- [ ] Ready to publish: `cargo publish`

---

## Quick Start

To publish a single crate:

```bash
# 1. Navigate to crate
cd crates/ricecoder-storage

# 2. Verify no internal dependencies
cargo tree --depth 1 | grep ricecoder

# 3. Test
cargo test --release
cargo clippy --release

# 4. Dry run
cargo publish --dry-run

# 5. Publish
cargo publish
```

To publish all crates:

1. Follow the Publishing Order section
2. Publish foundation crates first
3. Wait 5-10 seconds between each crate
4. Publish dependent crates in order
5. Create git tag and GitHub release

---

## Support

For publishing issues:

- [Cargo Documentation](https://doc.rust-lang.org/cargo/)
- [Crates.io Help](https://crates.io/me/settings)
- [Rust Community](https://users.rust-lang.org/)

---

**Created**: December 9, 2025

**Status**: Complete ✅

**Maintained by**: RiceCoder Development Team
