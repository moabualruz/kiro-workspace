# Cargo Publishing Checklist

**Quick reference for publishing RiceCoder to crates.io**

---

## Pre-Publication (Do Once)

- [ ] Create crates.io account at https://crates.io
- [ ] Generate API token at https://crates.io/me
- [ ] Run `cargo login YOUR_API_TOKEN`
- [ ] Verify token stored in `~/.cargo/credentials.toml`

---

## Before Each Release

### 1. Version & Metadata

- [ ] Update version in `projects/ricecoder/Cargo.toml`
  ```toml
  [workspace.package]
  version = "0.1.72"
  ```

- [ ] Verify Cargo.toml has all required fields:
  - [ ] `name = "ricecoder"`
  - [ ] `version = "0.1.72"`
  - [ ] `edition = "2021"`
  - [ ] `authors = ["RiceCoder Contributors"]`
  - [ ] `license = "MIT"`
  - [ ] `description = "..."`
  - [ ] `repository = "https://github.com/moabualruz/ricecoder"`
  - [ ] `homepage = "https://github.com/moabualruz/ricecoder"`
  - [ ] `documentation = "https://github.com/moabualruz/ricecoder/wiki"`
  - [ ] `keywords = [...]`
  - [ ] `categories = [...]`
  - [ ] `readme = "README.md"`

### 2. Documentation

- [ ] Update `CHANGELOG.md` with release notes
- [ ] Verify `LICENSE.md` exists
- [ ] Verify `README.md` is complete
- [ ] Check all public items have doc comments

### 3. Testing

- [ ] Build in release mode: `cargo build --release`
- [ ] Run all tests: `cargo test --release`
- [ ] Check for warnings: `cargo clippy --release`
- [ ] Build documentation: `cargo doc --no-deps --release`
- [ ] Verify no warnings in output

### 4. Git

- [ ] Commit version and changelog updates
  ```bash
  git add projects/ricecoder/Cargo.toml CHANGELOG.md
  git commit -m "Bump version to 0.1.72"
  ```
- [ ] Push to main branch
  ```bash
  git push origin main
  ```

---

## Publishing

### Step 1: Dry Run

```bash
cd projects/ricecoder
cargo publish --dry-run
```

- [ ] Verify output shows no errors
- [ ] Check all files are included
- [ ] Confirm package metadata is valid

### Step 2: Publish

```bash
cd projects/ricecoder
cargo publish
```

- [ ] Verify successful upload message
- [ ] Check https://crates.io/crates/ricecoder for new version

### Step 3: Verify Installation

```bash
# Wait 1-2 minutes for crates.io to index
cargo install ricecoder --force
rice --version
```

- [ ] Installation succeeds
- [ ] Version matches published version

---

## Post-Publication

### 1. Git Tag

```bash
git tag -a v0.1.72 -m "Release v0.1.72"
git push origin v0.1.72
```

- [ ] Tag created locally
- [ ] Tag pushed to GitHub

### 2. GitHub Release

1. Go to https://github.com/moabualruz/ricecoder/releases
2. Click "Draft a new release"
3. Select tag: `v0.1.72`
4. Title: `RiceCoder v0.1.72`
5. Description: Copy from CHANGELOG.md
6. Click "Publish release"

- [ ] GitHub release created
- [ ] Release notes are clear
- [ ] Release is published

### 3. Documentation Updates

- [ ] Update README.md with new version
- [ ] Update INSTALLATION.md with new version
- [ ] Update wiki pages if needed
- [ ] Commit and push changes

### 4. Announcement

- [ ] Post to GitHub Discussions
- [ ] Update project website
- [ ] Announce on community channels

---

## Troubleshooting

### "Name already exists"
- [ ] Check if name is taken: https://crates.io/search?q=ricecoder
- [ ] Choose different name if needed
- [ ] Update Cargo.toml

### "Version already exists"
- [ ] Increment version number
- [ ] Update Cargo.toml
- [ ] Commit and try again

### "Unauthorized"
- [ ] Generate new API token
- [ ] Run `cargo login NEW_TOKEN`
- [ ] Try publishing again

### "Documentation build failed"
- [ ] Run `cargo doc --no-deps`
- [ ] Fix documentation errors
- [ ] Add missing doc comments
- [ ] Try publishing again

### "Missing required field"
- [ ] Check error message
- [ ] Add missing field to Cargo.toml
- [ ] Verify format is correct
- [ ] Try publishing again

---

## Quick Commands

```bash
# Update version
vim projects/ricecoder/Cargo.toml

# Update changelog
vim CHANGELOG.md

# Commit changes
git add projects/ricecoder/Cargo.toml CHANGELOG.md
git commit -m "Bump version to 0.1.72"

# Test build
cd projects/ricecoder
cargo build --release
cargo test --release
cargo clippy --release

# Dry run
cargo publish --dry-run

# Publish
cargo publish

# Create tag
git tag -a v0.1.72 -m "Release v0.1.72"
git push origin v0.1.72

# Verify installation
cargo install ricecoder --force
rice --version
```

---

## Version Numbers

Current version: **0.1.71**

Next versions:
- Patch (bug fixes): **0.1.72**
- Minor (new features): **0.2.0**
- Major (breaking changes): **1.0.0**

---

## Resources

- **Crates.io**: https://crates.io
- **Publishing Guide**: https://doc.rust-lang.org/cargo/reference/publishing.html
- **Cargo Book**: https://doc.rust-lang.org/cargo/
- **Semantic Versioning**: https://semver.org/

---

## See Also

- [CARGO_PUBLISHING_GUIDE.md](./CARGO_PUBLISHING_GUIDE.md) - Comprehensive guide
- [CHANGELOG.md](./CHANGELOG.md) - Release history
- [README.md](./README.md) - Project overview

---

**Last Updated**: December 9, 2025

**Status**: Ready to publish ✅
