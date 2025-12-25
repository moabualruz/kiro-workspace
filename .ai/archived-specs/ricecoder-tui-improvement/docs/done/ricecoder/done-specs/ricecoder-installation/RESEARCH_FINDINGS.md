# Installation Methods - Research Findings

**Date**: December 9, 2025

**Purpose**: Document research findings on Rust CLI installation best practices and approaches

---

## Executive Summary

RiceCoder is a Rust CLI tool (v0.6.0 Beta) with a workspace of 30+ crates. Research identified four primary installation methods with specific best practices for each:

1. **Cargo Install** - Best for Rust developers
2. **Curl Script** - Best for quick onboarding
3. **Package Managers** - Best for system integration
4. **Docker** - Best for containerized environments
5. **Binary Releases** - Best for all users

---

## Project Context

### RiceCoder Overview

- **Language**: Rust (1.75+)
- **Current Version**: 0.6.0 Beta
- **Architecture**: Workspace with 30+ crates
- **Key Dependencies**: tokio, clap, ratatui, serde, tree-sitter, git2, octocrab
- **Build Time**: ~2-3 minutes (release build)
- **Binary Size**: ~50-100 MB (release build, uncompressed)

### Current Installation Methods

From README.md:

```bash
# Install from crates.io (Beta v0.6.0)
cargo install ricecoder

# Or build from source
git clone https://github.com/moabualruz/ricecoder.git
cd ricecoder
cargo build --release
./target/release/rice --version
```

---

## Installation Method 1: Cargo Install

### Best Practices

✅ **Advantages**:

- Simplest for Rust developers
- Automatic compilation for target platform
- Easy updates: `cargo install --force ricecoder`
- No pre-built binaries needed
- Works on any platform with Rust installed

❌ **Disadvantages**:

- Requires Rust toolchain (1.75+)
- Compilation takes 2-3 minutes
- Not suitable for non-developers
- Requires system dependencies (build tools, OpenSSL dev headers)

### Implementation

```bash
# Publish to crates.io
cargo publish

# Users install with:
cargo install ricecoder

# Users update with:
cargo install --force ricecoder
```

### When to Use

- Target audience: Rust developers
- Development environments
- CI/CD pipelines with Rust

---

## Installation Method 2: Curl Script

### Best Practices (from research)

**Key Flags for Shell Scripts**:

- `-f` - Treat non-2xx/3xx responses as errors
- `-s` - Disable progress meter
- `-S` - Re-enable error messages
- `-L` - Follow HTTP redirects
- **Combined**: `-fsSL` (recommended)

**Script Structure**:

```bash
#!/bin/bash
set -e  # Exit on error

# Detect OS and architecture
OS=$(uname -s)
ARCH=$(uname -m)

# Map to release naming
case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64) TARGET="x86_64-unknown-linux-musl" ;;
      aarch64) TARGET="aarch64-unknown-linux-musl" ;;
      *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      x86_64) TARGET="x86_64-apple-darwin" ;;
      arm64) TARGET="aarch64-apple-darwin" ;;
      *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  MINGW*|MSYS*|CYGWIN*)
    TARGET="x86_64-pc-windows-msvc"
    ;;
  *)
    echo "Unsupported OS: $OS"
    exit 1
    ;;
esac

# Download binary
VERSION="0.6.0"
URL="https://github.com/moabualruz/ricecoder/releases/download/v${VERSION}/rice-${TARGET}.tar.gz"
TEMP_DIR=$(mktemp -d)

echo "Downloading ricecoder for $TARGET..."
curl -fsSL "$URL" -o "$TEMP_DIR/rice.tar.gz"

# Verify checksum
echo "Verifying checksum..."
curl -fsSL "${URL}.sha256" -o "$TEMP_DIR/rice.tar.gz.sha256"
cd "$TEMP_DIR"
sha256sum -c rice.tar.gz.sha256

# Extract and install
tar -xzf rice.tar.gz
sudo mv rice /usr/local/bin/

# Verify installation
rice --version

echo "Installation complete!"
```

### Key Considerations

1. **Checksum Verification**: Always verify downloads
2. **Error Handling**: Use `set -e` and proper error messages
3. **Platform Detection**: Detect OS and architecture
4. **Fallback**: Provide helpful error messages
5. **Security**: Use HTTPS only, verify signatures

### When to Use

- Quick onboarding for new users
- Non-technical users
- CI/CD pipelines
- Installation documentation

---

## Installation Method 3: Cross-Platform Binary Compilation

### Research Findings

**Key Tool**: `cross-rs` (GitHub: cross-rs/cross)

- "Zero setup" cross-compilation
- Uses Docker/Podman for isolated build environments
- Supports 30+ target platforms
- Maintained by Rust community

**Supported Targets**:

- `x86_64-unknown-linux-musl` - Linux x86_64 (static)
- `aarch64-unknown-linux-musl` - Linux ARM64 (static)
- `x86_64-apple-darwin` - macOS Intel
- `aarch64-apple-darwin` - macOS Apple Silicon
- `x86_64-pc-windows-msvc` - Windows x86_64

### Static Linking Strategy

**Linux (MUSL)**:

- Use `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` targets
- MUSL libc provides static linking
- Works on any Linux distribution
- No glibc dependency issues

**macOS**:

- Use `x86_64-apple-darwin` and `aarch64-apple-darwin`
- Requires macOS SDK (Xcode)
- Can cross-compile from Linux to macOS (limited)

**Windows**:

- Use `x86_64-pc-windows-msvc`
- Requires MSVC toolchain
- Best compiled on Windows

### GitHub Actions Workflow

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  build:
    name: Build ${{ matrix.target }}
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - os: ubuntu-latest
            target: x86_64-unknown-linux-musl
          - os: ubuntu-latest
            target: aarch64-unknown-linux-musl
          - os: macos-latest
            target: x86_64-apple-darwin
          - os: macos-latest
            target: aarch64-apple-darwin
          - os: windows-latest
            target: x86_64-pc-windows-msvc

    steps:
      - uses: actions/checkout@v4
      
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}
      
      - uses: houseabsolute/actions-rust-cross@v0
        with:
          command: build
          args: --release --target ${{ matrix.target }}
      
      - name: Create release archive
        run: |
          mkdir -p release
          cp target/${{ matrix.target }}/release/rice release/
          tar -czf rice-${{ matrix.target }}.tar.gz -C release rice
      
      - name: Generate checksum
        run: sha256sum rice-${{ matrix.target }}.tar.gz > rice-${{ matrix.target }}.tar.gz.sha256
      
      - name: Upload to release
        uses: softprops/action-gh-release@v1
        with:
          files: |
            rice-${{ matrix.target }}.tar.gz
            rice-${{ matrix.target }}.tar.gz.sha256
```

### Build Configuration

**Cargo.toml**:

```toml
[package]
name = "ricecoder"
version = "0.6.0"
edition = "2021"

[[bin]]
name = "rice"
path = "src/main.rs"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
```

### When to Use

- Production releases
- All users (not just developers)
- CI/CD automation
- Consistent builds across platforms

---

## Installation Method 4: Package Managers

### NPM (Node Package Manager)

**Approach**: Publish as npm package with pre-built binaries

```json
{
  "name": "ricecoder",
  "version": "0.6.0",
  "description": "Terminal-first, spec-driven coding assistant",
  "bin": {
    "rice": "./bin/rice"
  },
  "scripts": {
    "postinstall": "node scripts/install.js"
  }
}
```

**Install Script** (`scripts/install.js`):

- Detect platform and architecture
- Download appropriate binary
- Extract to `./bin/rice`
- Set executable permissions

**Users Install With**:

```bash
npm install -g ricecoder
```

### Cargo (Rust Package Manager)

Already covered above - publish to crates.io

### Homebrew (macOS)

**Formula** (`ricecoder.rb`):

```ruby
class Ricecoder < Formula
  desc "Terminal-first, spec-driven coding assistant"
  homepage "https://github.com/moabualruz/ricecoder"
  url "https://github.com/moabualruz/ricecoder/releases/download/v0.6.0/rice-x86_64-apple-darwin.tar.gz"
  sha256 "abc123..."
  
  def install
    bin.install "rice"
  end
  
  test do
    system "#{bin}/rice", "--version"
  end
end
```

**Users Install With**:

```bash
brew install ricecoder
```

### When to Use

- Reach different user communities
- System-level integration
- Package manager users
- Language-specific ecosystems

---

## Installation Method 5: Docker

### Multi-Stage Build Best Practices

**Dockerfile**:

```dockerfile
# Stage 1: Builder
FROM rust:1.75 as builder

WORKDIR /build

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source
COPY src ./src
COPY crates ./crates

# Build release binary
RUN cargo build --release --target x86_64-unknown-linux-musl

# Stage 2: Runtime
FROM alpine:latest

# Install runtime dependencies
RUN apk add --no-cache ca-certificates

# Copy binary from builder
COPY --from=builder /build/target/x86_64-unknown-linux-musl/release/rice /usr/local/bin/

# Set entrypoint
ENTRYPOINT ["rice"]
```

### Image Size Optimization

**Techniques**:

1. **Multi-stage builds**: Separate build and runtime stages
2. **Minimal base images**: Use `alpine:latest` (5 MB) instead of `ubuntu:latest` (77 MB)
3. **Static linking**: Use MUSL for Linux binaries
4. **Strip binaries**: Remove debug symbols (`strip = true` in Cargo.toml)
5. **Distroless images**: Use `distroless/base-debian12` for even smaller images

**Expected Sizes**:

- Builder stage: ~2 GB (Rust toolchain)
- Runtime stage: ~50-100 MB (binary + alpine)

### Docker Hub Publishing

```bash
# Build image
docker build -t moabualruz/ricecoder:0.6.0 .
docker tag moabualruz/ricecoder:0.6.0 moabualruz/ricecoder:latest

# Push to Docker Hub
docker push moabualruz/ricecoder:0.6.0
docker push moabualruz/ricecoder:latest
```

### Users Run With

```bash
docker run --rm moabualruz/ricecoder:latest --version
docker run --rm -v $(pwd):/workspace moabualruz/ricecoder:latest chat
```

### When to Use

- Containerized environments
- Kubernetes deployments
- CI/CD pipelines
- Consistent environments
- Isolation from host system

---

## Installation Method 6: System Package Managers

### Linux Distributions

**Debian/Ubuntu**:

```bash
# Add PPA
sudo add-apt-repository ppa:moabualruz/ricecoder
sudo apt update
sudo apt install ricecoder
```

**Fedora/RHEL**:

```bash
# Add repository
sudo dnf copr enable moabualruz/ricecoder
sudo dnf install ricecoder
```

**Arch Linux**:

```bash
# Install from AUR
yay -S ricecoder
```

### When to Use

- Linux users
- System-level integration
- Package manager users
- Distribution-specific optimization

---

## Recommended Implementation Strategy

### Phase 1: Foundation (MVP)

1. ✅ **Cargo Install** - Already working
2. ✅ **Build from Source** - Already working
3. 🔄 **Binary Releases** - Add GitHub Actions CI/CD
4. 🔄 **Curl Script** - Create installation script

### Phase 2: Expansion

5. 🔄 **Docker** - Create Dockerfile and publish to Docker Hub
6. 🔄 **NPM Package** - Publish to npm registry
7. 🔄 **Homebrew** - Submit formula to Homebrew

### Phase 3: Distribution

8. 🔄 **Linux Packages** - Create Debian/Fedora/AUR packages
9. 🔄 **Windows Installer** - Create MSI installer
10. 🔄 **Package Managers** - Integrate with system package managers

---

## Key Decisions

### 1. Linux Binary Strategy

**Decision**: Use MUSL static linking for Linux binaries

**Rationale**:

- Single binary works on all Linux distributions
- No glibc version conflicts
- Simpler distribution
- Aligns with requirement for "generic Linux approach"

**Implementation**:

- Use `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` targets
- Use `cross-rs` tool for cross-compilation
- GitHub Actions for automated builds

### 2. Checksum Verification

**Decision**: Generate and publish SHA256 checksums

**Rationale**:

- Security best practice
- Verify download integrity
- Detect corruption or tampering
- Required for curl script

**Implementation**:

- Generate checksums in GitHub Actions
- Publish alongside binaries
- Include in curl script

### 3. Release Artifacts

**Decision**: Publish multiple formats

**Rationale**:

- Support different user preferences
- Reach different communities
- Provide options for different use cases

**Formats**:

- Compressed binaries (tar.gz for Linux/macOS, zip for Windows)
- Docker images
- npm package
- Homebrew formula

### 4. Documentation

**Decision**: Provide clear installation instructions for each method

**Rationale**:

- Different users prefer different methods
- Reduce support burden
- Improve user experience

**Location**: `projects/ricecoder/wiki/Installation-Setup.md`

---

## Risk Mitigation

### Build Consistency

**Risk**: Different builds produce different binaries

**Mitigation**:

- Use GitHub Actions for all builds
- Pin Rust version in rust-toolchain.toml
- Use reproducible build settings
- Verify checksums

### Security

**Risk**: Compromised binaries or installation scripts

**Mitigation**:

- Sign binaries with GPG key
- Verify checksums before installation
- Use HTTPS for all downloads
- Audit installation scripts
- Publish security policy

### Compatibility

**Risk**: Binaries don't work on target platforms

**Mitigation**:

- Test on multiple platforms
- Use static linking for Linux
- Test with different glibc versions
- Provide fallback to source build

### Maintenance

**Risk**: Installation methods become outdated

**Mitigation**:

- Automate release process
- Document each method
- Regular testing
- Community feedback

---

## Tools and Resources

### Build Tools

- **cross-rs**: Cross-compilation tool (GitHub: cross-rs/cross)
- **cargo**: Rust package manager
- **GitHub Actions**: CI/CD automation

### Distribution

- **crates.io**: Rust package registry
- **npm**: Node package registry
- **Docker Hub**: Container registry
- **GitHub Releases**: Binary distribution
- **Homebrew**: macOS package manager

### Documentation

- **Rust CLI Book**: <https://rust-cli.github.io/book/>
- **Docker Docs**: <https://docs.docker.com/>
- **GitHub Actions**: <https://docs.github.com/en/actions>

---

## Conclusion

RiceCoder should implement a multi-method installation strategy:

1. **Cargo Install** - For Rust developers (already working)
2. **Binary Releases** - For all users (recommended next)
3. **Curl Script** - For quick onboarding (recommended next)
4. **Docker** - For containerized environments (Phase 2)
5. **Package Managers** - For system integration (Phase 2+)

This approach maximizes reach, supports different user preferences, and aligns with Rust ecosystem best practices.

---

## References

- Rust CLI Book: <https://rust-cli.github.io/book/tutorial/packaging.html>
- cross-rs: <https://github.com/cross-rs/cross>
- Docker Multi-Stage Builds: <https://docs.docker.com/get-started/docker-concepts/building-images/multi-stage-builds/>
- Curl Best Practices: <https://www.joyfulbikeshedding.com/blog/2020-05-11-best-practices-when-using-curl-in-shell-scripts.html>
- GitHub Actions: <https://docs.github.com/en/actions>

---

**Document Status**: Complete

**Last Updated**: December 9, 2025

**Next Steps**: Update requirements, design, and tasks based on research findings
