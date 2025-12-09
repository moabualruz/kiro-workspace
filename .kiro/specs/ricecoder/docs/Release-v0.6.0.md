# RiceCoder v0.6.0 Release - Installation Methods

**Release Date**: December 9, 2025

**Status**: ✅ RELEASED

---

## Overview

RiceCoder v0.6.0 introduces comprehensive installation methods, making it easy to get started with RiceCoder on any platform. This release focuses on distribution, accessibility, and ease of installation.

## What's New in v0.6.0

### 🚀 Multiple Installation Methods

RiceCoder can now be installed via multiple methods:

#### 1. **Cargo (crates.io)**
The easiest and most portable installation method:

```bash
cargo install ricecoder
```

- ✅ Works on all platforms (Linux, macOS, Windows)
- ✅ Easy to update
- ✅ No system dependencies

#### 2. **npm (npm registry)**
For Node.js developers:

```bash
npm install -g ricecoder
```

- ✅ Familiar to JavaScript developers
- ✅ Automatic binary download
- ✅ Easy to update

#### 3. **Docker**
For containerized environments:

```bash
docker pull moabualruz/ricecoder:latest
docker run moabualruz/ricecoder:latest --version
```

- ✅ Consistent environment across systems
- ✅ No local dependencies
- ✅ Easy to integrate into CI/CD

#### 4. **Curl Script**
Quick installation from GitHub:

```bash
curl -fsSL https://raw.githubusercontent.com/moabualruz/ricecoder/main/scripts/install.sh | bash
```

- ✅ Fast and simple
- ✅ Automatic platform detection
- ✅ SHA256 checksum verification

#### 5. **Binary Releases**
Download pre-compiled binaries from GitHub Releases:

- Linux x86_64 (statically linked)
- Linux ARM64 (statically linked)
- macOS x86_64 (Intel)
- macOS ARM64 (Apple Silicon)
- Windows x86_64
- Windows ARM64

### 🔧 Automated Release Pipeline

- **GitHub Actions**: Automated multi-platform builds
- **Cross-compilation**: Builds for 6 platform/architecture combinations
- **SHA256 Checksums**: Automatic checksum generation and verification
- **Release Artifacts**: Automatic upload to GitHub Releases
- **Docker Hub**: Automatic Docker image publishing
- **npm Registry**: Automatic npm package publishing

### ✅ Installation Verification

All installation methods include verification:

```bash
# Verify installation
rice --version
rice --help
rice init
```

### 📚 Documentation

Complete installation guides for all methods:

- [Installation & Setup Guide](./Installation-Setup.md)
- [Docker Setup Guide](./Docker-Setup.md)
- [Troubleshooting Guide](./Troubleshooting.md)

## Platform Support

| Platform | Architecture | Status | Method |
|----------|--------------|--------|--------|
| Linux | x86_64 | ✅ | Cargo, npm, Docker, Binary, Curl |
| Linux | ARM64 | ✅ | Cargo, npm, Docker, Binary, Curl |
| macOS | x86_64 | ✅ | Cargo, npm, Docker, Binary, Curl |
| macOS | ARM64 | ✅ | Cargo, npm, Docker, Binary, Curl |
| Windows | x86_64 | ✅ | Cargo, npm, Binary, Curl |
| Windows | ARM64 | ✅ | Cargo, npm, Binary, Curl |

## Installation Verification Tests

All installation methods are verified with comprehensive tests:

- ✅ Installation completeness (binary available after installation)
- ✅ Verification accuracy (--version, --help, init commands work)
- ✅ Update safety (existing configuration preserved)
- ✅ Cross-platform execution (binaries work on all platforms)
- ✅ Static linking verification (Linux binaries work on any distribution)
- ✅ Checksum verification (SHA256 checksums match)
- ✅ Release pipeline completeness (all artifacts built and published)

## Getting Started

### Quick Start

```bash
# Install using your preferred method
cargo install ricecoder

# Initialize a project
rice init

# Start interactive chat
rice chat
```

### First Steps

1. **Install RiceCoder** using one of the methods above
2. **Initialize a project**: `rice init`
3. **Configure AI provider**: `rice config set provider openai`
4. **Start chatting**: `rice chat`

## Breaking Changes

None. This release is fully backward compatible with v0.5.0.

## Known Issues

None reported. Please report any issues on [GitHub Issues](https://github.com/moabualruz/ricecoder/issues).

## Performance

- Installation time: < 5 minutes (depending on method)
- Binary startup: < 2 seconds
- Version check: < 1 second

## Security

- ✅ SHA256 checksum verification for all downloads
- ✅ Static linking for Linux binaries (no external dependencies)
- ✅ Minimal Docker image (Alpine-based, ~50-100MB)
- ✅ Non-root user in Docker containers

## What's Next

Phase 7 (v0.7.0) will focus on integration features:

- GitHub integration
- IDE integration
- Team collaboration
- Advanced workflows

## Upgrade Guide

### From v0.5.0

```bash
# Using cargo
cargo install --force ricecoder

# Using npm
npm install -g ricecoder@latest

# Using Docker
docker pull moabualruz/ricecoder:latest
```

No configuration changes needed. Your existing configuration will work with v0.6.0.

## Acknowledgments

Thanks to all contributors and beta testers who helped make this release possible!

## Support

- 📖 [Documentation](./Home.md)
- 🐛 [Report Issues](https://github.com/moabualruz/ricecoder/issues)
- 💬 [Discussions](https://github.com/moabualruz/ricecoder/discussions)
- 📧 [Contact](https://github.com/moabualruz)

---

**Release Notes**: [v0.6.0 Release Notes](./Release-v0.6.0.md)

**Previous Releases**: [v0.5.0](./Release-v0.5.0.md) | [v0.4.0](./Release-v0.4.0.md) | [v0.3.0](./Release-v0.3.0.md)

---

*Last updated: December 9, 2025*
