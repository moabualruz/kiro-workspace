# RiceCoder Publishing Setup

Complete setup for automated publishing to crates.io.

## What You Have

### Publishing Scripts

1. **`scripts/publish.ps1`** - Windows PowerShell script
   - Scans crates and dependencies
   - Resolves correct publishing order
   - Tests and publishes crates
   - Handles crates.io indexing delays

2. **`scripts/publish.sh`** - Unix/Linux/macOS script
   - Same functionality as PowerShell version
   - Bash implementation

### Documentation

1. **`PUBLISHING.md`** - Quick reference guide
2. **`scripts/README.md`** - Detailed script documentation
3. **`.kiro/specs/ricecoder-advanced/docs/CARGO_PUBLISHING_GUIDE.md`** - Complete publishing guide

## What You Need to Do

### Step 1: Add README.md to Each Crate

Each crate that will be published needs a `README.md` file with:

```markdown
# crate-name

Brief description of what the crate does.

## Features

- Feature 1
- Feature 2
- Feature 3

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
crate-name = "0.1"
```

## Usage

```rust
use crate_name::*;

// Example code
```

## License

MIT
```

**Location**: `crates/crate-name/README.md`

### Step 2: Add CHANGELOG.md to Each Crate

Each crate that will be published needs a `CHANGELOG.md` file in [Keep a Changelog](https://keepachangelog.com/) format:

```markdown
# Changelog

All notable changes to this project will be documented in this file.

## [0.1.0] - 2025-12-09

### Added

- Initial release
- Feature 1
- Feature 2

### Changed

- N/A

### Fixed

- N/A

### Removed

- N/A

### Deprecated

- N/A

### Security

- N/A
```

**Location**: `crates/crate-name/CHANGELOG.md`

### Step 3: Verify Cargo.toml

Each crate's `Cargo.toml` must have:

```toml
[package]
name = "crate-name"
version = "0.1.0"
edition = "2021"
authors = ["RiceCoder Contributors"]
license = "MIT"
repository = "https://github.com/moabualruz/ricecoder"
homepage = "https://github.com/moabualruz/ricecoder"
documentation = "https://github.com/moabualruz/ricecoder/wiki"
keywords = ["ai", "coding", "assistant"]
categories = ["development-tools"]
description = "Brief description (max 160 chars)"
```

## Publishing Workflow

### 1. Prepare

Ensure all crates have:
- ✅ README.md
- ✅ CHANGELOG.md
- ✅ Valid Cargo.toml

### 2. Update Version

```bash
# Edit workspace Cargo.toml
vim Cargo.toml
# Change [workspace.package] version = "0.1.72"

# Update CHANGELOG.md for each crate
vim crates/*/CHANGELOG.md
```

### 3. Commit

```bash
git add Cargo.toml crates/*/CHANGELOG.md
git commit -m "Bump version to 0.1.72"
```

### 4. Test (Dry Run)

```bash
# Windows
.\scripts\publish.ps1 -DryRun

# Unix
./scripts/publish.sh --dry-run
```

### 5. Publish

```bash
# Windows
.\scripts\publish.ps1

# Unix
./scripts/publish.sh
```

The script will:
1. Scan all crates
2. Analyze dependencies
3. Determine correct publishing order
4. Test each crate
5. Publish in dependency order
6. Wait for crates.io indexing

### 6. Create Release

```bash
git tag -a v0.1.72 -m "Release v0.1.72"
git push origin v0.1.72
```

## Crates Status

### Need README.md and CHANGELOG.md

Check which crates are missing these files:

```bash
# Find crates without README.md
find crates -name "Cargo.toml" -exec dirname {} \; | while read dir; do
  if [ ! -f "$dir/README.md" ]; then
    echo "Missing README.md: $dir"
  fi
done

# Find crates without CHANGELOG.md
find crates -name "Cargo.toml" -exec dirname {} \; | while read dir; do
  if [ ! -f "$dir/CHANGELOG.md" ]; then
    echo "Missing CHANGELOG.md: $dir"
  fi
done
```

## How the Script Works

### Dependency Resolution

The script:
1. Reads all `Cargo.toml` files
2. Extracts ricecoder dependencies
3. Builds dependency graph
4. Performs topological sort
5. Generates correct publishing order

### Publishing Process

For each crate in order:
1. Run `cargo test --release`
2. Run `cargo clippy --release`
3. Run `cargo publish --dry-run` (if dry-run mode)
4. Run `cargo publish` (if not dry-run)
5. Wait for crates.io indexing
6. Continue to next crate

### Error Handling

If a crate fails:
- Testing fails → skip crate, continue with others
- Publishing fails → mark as failed, continue with others
- Summary shows all failures at end

## Examples

### Example 1: Dry Run

```bash
./scripts/publish.sh --dry-run
```

Output shows what would be published without actually publishing.

### Example 2: Full Publish

```bash
./scripts/publish.sh
```

Publishes all crates in correct dependency order.

### Example 3: Custom Wait Time

```bash
./scripts/publish.sh --wait 15
```

Waits 15 seconds between publishes for crates.io indexing.

## Troubleshooting

### "no matching package named `ricecoder-X` found"

The dependency hasn't been published yet. The script handles this automatically by publishing in correct order.

### "Version already exists"

Increment version in Cargo.toml and try again.

### "Unauthorized"

Generate new API token at https://crates.io/me and run:

```bash
cargo login NEW_TOKEN
```

### "Missing README.md or CHANGELOG.md"

Add these files to the crate before publishing.

## Next Steps

1. Add README.md to all crates that need publishing
2. Add CHANGELOG.md to all crates that need publishing
3. Verify Cargo.toml files are complete
4. Run `./scripts/publish.sh --dry-run` to test
5. Run `./scripts/publish.sh` to publish

## See Also

- `PUBLISHING.md` - Quick reference
- `scripts/README.md` - Script documentation
- `.kiro/specs/ricecoder-advanced/docs/CARGO_PUBLISHING_GUIDE.md` - Complete guide
