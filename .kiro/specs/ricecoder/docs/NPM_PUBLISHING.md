# npm Publishing Configuration

This document describes the npm publishing setup for RiceCoder.

## Overview

RiceCoder is published to npm as a binary wrapper package. When users install via npm, the postinstall script automatically downloads and extracts the appropriate pre-compiled binary for their platform.

## Package Configuration

### package.json

The `package.json` file contains all necessary metadata for npm publishing:

- **name**: `ricecoder` - The package name on npm
- **version**: Automatically updated during release (matches Git tag)
- **bin**: Defines CLI commands (`ricecoder` and `rice`)
- **postinstall**: Runs `scripts/install.js` to download the binary
- **files**: Specifies which files are included in the npm package
- **publishConfig**: Set to `public` for public npm registry
- **dependencies**: Includes `adm-zip` for Windows zip extraction

### Supported Platforms

The package supports the following platform/architecture combinations:

- Linux x86_64 (musl, statically linked)
- Linux ARM64 (musl, statically linked)
- macOS x86_64 (Intel)
- macOS ARM64 (Apple Silicon)
- Windows x86_64
- Windows ARM64

## Installation Script

### scripts/install.js

The postinstall script handles:

1. **Platform Detection**: Detects OS and architecture using Node.js APIs
2. **Binary Download**: Downloads the appropriate pre-compiled binary from GitHub Releases
3. **Checksum Verification**: Verifies SHA256 checksums before installation
4. **Extraction**: Extracts tar.gz (Unix) or zip (Windows) archives
5. **Installation**: Copies binary to `bin/` directory and sets permissions
6. **Error Handling**: Provides helpful error messages for common failures

### Development Mode

During development (before release), the script gracefully handles missing binaries:

```
Warning: ricecoder v0.6.0 binary not yet available for win32-x64
This is expected during development. The binary will be available after the release is published.
For development, build from source: cargo build --release
```

## Publishing Workflow

### GitHub Actions Release Pipeline

The `.github/workflows/release.yml` workflow automates the entire release process:

1. **Build Job**: Compiles binaries for all 6 platform/architecture combinations
2. **Create Release Job**: Generates SHA256 checksums and creates GitHub Release
3. **Docker Job**: Builds and pushes Docker image to Docker Hub
4. **npm Publish Job**: Publishes package to npm registry

### npm Publish Job Details

```yaml
npm-publish:
  name: Publish to npm Registry
  needs: create-release
  runs-on: ubuntu-latest
  
  steps:
    - Checkout code
    - Set up Node.js 18
    - Extract version from Git tag
    - Update package.json version
    - Publish to npm registry
```

### Required GitHub Secrets

To enable npm publishing, configure the following GitHub secret:

- **NPM_TOKEN**: npm authentication token for publishing
  - Generate at: https://www.npmjs.com/settings/[username]/tokens
  - Scope: Automation (publish)
  - Add to GitHub repository secrets

### Required npm Account

1. Create npm account at https://www.npmjs.com
2. Generate automation token with publish scope
3. Add token to GitHub repository secrets as `NPM_TOKEN`

## Installation Methods

### From npm Registry

```bash
npm install -g ricecoder
```

The postinstall script will:
1. Detect your platform and architecture
2. Download the appropriate binary from GitHub Releases
3. Verify the checksum
4. Extract and install the binary
5. Make it available as `ricecoder` or `rice` command

### From Source

```bash
git clone https://github.com/moabualruz/ricecoder.git
cd ricecoder
cargo build --release
./target/release/ricecoder --version
```

### From Cargo

```bash
cargo install ricecoder
```

### From Docker

```bash
docker run moabualruz/ricecoder:latest --version
```

## Files Included in npm Package

The `.npmignore` file specifies which files are excluded from the npm package:

**Included**:
- `bin/` - Binary directory (populated during install)
- `scripts/` - Installation scripts
- `README.md` - Project documentation
- `LICENSE.md` - License file

**Excluded**:
- `target/` - Rust build artifacts
- `.git/` - Git repository
- `Cargo.toml`, `*.rs` - Rust source files
- `crates/`, `benches/`, `tests/` - Rust project directories
- `*.log` - Log files
- `node_modules/` - Node dependencies

## Troubleshooting

### Installation Fails with "HTTP 404"

This means the binary for your platform/architecture hasn't been released yet.

**Solution**: Build from source or wait for the release to be published.

### Installation Fails with "Checksum verification failed"

This indicates the downloaded binary is corrupted or doesn't match the published checksum.

**Solution**: 
1. Delete the partially installed package
2. Try installing again
3. If the problem persists, report an issue

### Binary Not Found After Installation

The binary should be available as `ricecoder` or `rice` command.

**Solution**:
1. Verify npm global bin directory is in PATH: `npm config get prefix`
2. Reinstall: `npm install -g ricecoder`
3. Check installation: `which ricecoder` (Unix) or `where ricecoder` (Windows)

## Version Management

### Automatic Version Updates

During the release workflow, the version in `package.json` is automatically updated to match the Git tag:

```bash
npm version v0.6.0 --no-git-tag-version
```

This ensures the npm package version always matches the GitHub release version.

### Manual Version Updates

To manually update the version:

```bash
npm version patch|minor|major
```

This updates `package.json` and creates a Git tag.

## Testing npm Installation Locally

To test the npm package locally before publishing:

```bash
# Build the package
npm pack

# Install from local package
npm install -g ./ricecoder-0.6.0.tgz

# Verify installation
ricecoder --version
```

## Publishing Checklist

Before publishing a new release:

- [ ] All tests pass
- [ ] Version is updated in `package.json`
- [ ] Git tag is created (v0.6.0)
- [ ] GitHub Actions workflow completes successfully
- [ ] Binaries are available on GitHub Releases
- [ ] Checksums are generated and published
- [ ] npm package is published to npm registry
- [ ] Docker image is published to Docker Hub
- [ ] Release notes are complete

## See Also

- [npm Package Documentation](https://docs.npmjs.com/cli/v8/configuring-npm/package-json)
- [npm Publishing Guide](https://docs.npmjs.com/packages-and-modules/contributing-packages-to-the-registry)
- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [RiceCoder Installation Guide](./README.md#installation)
