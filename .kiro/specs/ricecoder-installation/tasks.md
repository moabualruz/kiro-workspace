# Installation Methods - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 9, 2025

**Current Version**: v0.6.0

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement multiple installation methods for RiceCoder including curl script, package managers (npm, cargo, homebrew), Docker, and binary releases with automated CI/CD pipeline.

**Current Status**:

- ✅ Cargo.toml configured with v0.6.0
- ✅ Installation-Setup.md exists (documents from-source and cargo install)
- ❌ GitHub Actions workflows not yet created
- ❌ Curl installation script not yet created
- ❌ Docker support not yet configured
- ❌ npm package publishing not yet configured
- ❌ Binary releases not yet automated

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-installation/requirements.md`
- Design: `.kiro/specs/ricecoder-installation/design.md`

---

## Implementation Plan

- [x] 1. GitHub Actions Release Pipeline

  - [x] 1.1 Create GitHub Actions workflow for multi-platform builds

    - Create `projects/ricecoder/.github/workflows/release.yml`
    - Configure trigger on version tags (v*.*.*)
    - Set up matrix strategy for 6 build targets: x86_64-linux-musl, aarch64-linux-musl, x86_64-darwin, aarch64-darwin, x86_64-pc-windows-msvc, aarch64-pc-windows-msvc
    - Configure build environment variables and cross-rs
    - Configure MUSL for static linking on Linux binaries
    - *Requirements: 7.1, 6.1, 6.2, 6.3*

  - [x] 1.2 Implement SHA256 checksum generation in workflow

    - Add checksum generation step to release workflow
    - Generate SHA256 checksums for each binary
    - Create checksum files (ricecoder-{target}.sha256)
    - Upload checksums alongside binaries to GitHub Releases
    - *Requirements: 6.8, 7.3*

  - [x] 1.3 Create Dockerfile for multi-stage build

    - Create `projects/ricecoder/Dockerfile` with multi-stage build
    - Stage 1: Build with Rust toolchain (debian-based)
    - Stage 2: Runtime with Alpine Linux base
    - Copy binary from builder to runtime
    - Set entrypoint to ricecoder
    - Optimize for minimal image size (<100MB)
    - *Requirements: 3.1, 3.2*

  - [x] 1.4 Configure Docker Hub publishing in GitHub Actions

    - Add Docker build and push step to release workflow
    - Configure Docker Hub credentials in GitHub Actions secrets
    - Build and push image on release with version tags (latest, v0.6.0)
    - Test Docker image locally before publishing
    - *Requirements: 3.3, 3.4, 7.5*

  - [x] 1.5 Configure npm package publishing

    - Create `projects/ricecoder/package.json` with metadata
    - Create post-install script for binary download
    - Set up npm registry credentials in GitHub Actions secrets
    - Add npm publish step to release workflow
    - Test npm installation locally
    - *Requirements: 2.1, 2.2, 7.6*

- [x] 2. Curl Installation Script

  - [x] 2.1 Create shell installation script for cross-platform installation

    - Create `projects/ricecoder/scripts/install.sh`
    - Detect OS: Linux, macOS, Windows (via uname)
    - Detect architecture: x86_64, ARM64 (via uname -m)
    - Map OS/arch to correct release binary name
    - Handle unsupported platform/architecture combinations
    - *Requirements: 1.1, 1.2*

  - [x] 2.2 Implement binary download with SHA256 verification
    - Use curl with -fsSL flags for reliable downloads
    - Download binary from GitHub Releases API
    - Download corresponding SHA256 checksum file
    - Verify checksum before installation
    - Implement retry logic with exponential backoff (3 attempts)
    - *Requirements: 1.2, 6.8*

  - [x] 2.3 Implement extraction and PATH installation
    - Extract tar.gz (Linux/macOS) or zip (Windows) archives
    - Install binary to /usr/local/bin (Linux/macOS) or Program Files (Windows)
    - Set executable permissions (chmod +x)
    - Handle existing installations (update or reinstall)
    - *Requirements: 1.2, 1.4, 1.5*

  - [x] 2.4 Implement error handling and post-installation verification
    - Verify installation with `ricecoder --version`

    - Provide helpful error messages for common failures
    - Handle network failures gracefully with clear messages
    - Suggest remediation steps for each error type
    - *Requirements: 1.3, 5.1*

  - [x] 2.5 Write unit tests for installation script

    - Test platform detection logic
    - Test architecture detection logic
    - Test binary name mapping
    - Test error handling for unsupported platforms
    - *Requirements: 1.1, 1.2*

- [x] 3. Cargo Package Support

  - [x] 3.1 Prepare Cargo.toml for crates.io publishing

    - Ensure all required metadata is complete (name, version, description, license, authors, repository)
    - Configure binary target correctly
    - Set appropriate keywords and categories
    - *Requirements: 2.2, 2.4*

  - [x] 3.2 Publish to crates.io registry

    - Create crates.io account if needed
    - Run `cargo publish` with dry-run first
    - Verify package appears on crates.io
    - Test installation with `cargo install ricecoder`
    - *Requirements: 2.2, 2.4*

  - [x] 3.3 Document cargo install method

    - Add installation section to README.md
    - Include in wiki documentation (Installation-Setup.md)
    - Provide update instructions (`cargo install --force ricecoder`)
    - *Requirements: 2.2*

- [x] 4. Docker Support

  - [x] 4.1 Build and test Docker image locally

    - Build image with `docker build`
    - Test basic commands inside container
    - Verify image size
    - Test volume mounting for workspace access
    - *Requirements: 3.2, 3.3*

  - [x] 4.2 Document Docker usage

    - Add Docker section to README.md
    - Include in wiki documentation
    - Provide usage examples (docker run, volume mounting)
    - Document environment variables and configuration
    - *Requirements: 3.3*

- [x] 5. Binary Release Artifacts

  - [x] 5.1 Create release archives for distribution

    - Package Linux binaries in tar.gz format
    - Package macOS binaries in tar.gz format
    - Package Windows binaries in zip format
    - Include README and LICENSE in each archive
    - *Requirements: 4.1, 4.2*

  - [x] 5.2 Create comprehensive release notes

    - Document new features and improvements
    - List all supported platforms and architectures
    - Include download links for each platform
    - Document breaking changes if any
    - *Requirements: 6.9*

  - [x] 5.3 Test binary execution on all platforms

    - Test x86_64 Linux binary
    - Test ARM64 Linux binary
    - Test x86_64 macOS binary
    - Test ARM64 macOS binary (Apple Silicon)
    - Test x86_64 Windows binary
    - Test ARM64 Windows binary
    - Verify each binary executes correctly
    - *Requirements: 6.6, 6.7*

- [x] 6. Installation Verification Commands

  - [x] 6.1 Verify --version command works correctly

    - Test `ricecoder --version` output format
    - Verify version matches release tag
    - Test on all platforms
    - *Requirements: 5.1*

  - [x] 6.2 Verify --help command works correctly
    - Test `ricecoder --help` output
    - Verify help content is complete
    - Test on all platforms
    - *Requirements: 5.2*

  - [x] 6.3 Verify init command works correctly
    - Test `ricecoder init` command
    - Verify configuration files are created
    - Verify configuration is valid
    - Test on all platforms
    - *Requirements: 5.3*

  - [x] 6.4 Verify basic functionality works correctly

    - Test basic chat command
    - Verify output format
    - Test error handling
    - Test on all platforms
    - *Requirements: 5.4*

- [x] 7. Property-Based Testing

  - [x] 7.1 Write property test for installation completeness

    - **Feature: ricecoder-installation, Property 1: Installation Completeness**
    - For any installation method, ricecoder SHALL be available after installation
    - Test all installation methods (curl, npm, cargo, docker, binary)
    - Verify `ricecoder --version` succeeds
    - **Validates: Requirements 1.2, 2.4, 3.3, 4.2**

  - [x] 7.2 Write property test for verification accuracy

    - **Feature: ricecoder-installation, Property 2: Verification Accuracy**
    - For any installed ricecoder, verification commands SHALL report correct status
    - Test --version, --help, init commands
    - Verify output format and content
    - **Validates: Requirements 5.1, 5.2, 5.3**

  - [x] 7.3 Write property test for update safety

    - **Feature: ricecoder-installation, Property 3: Update Safety**
    - For any update operation, existing configuration SHALL be preserved
    - Create configuration before update
    - Perform update
    - Verify configuration still exists and is unchanged
    - **Validates: Requirements 1.5, 3.4, 4.3**

  - [x] 7.4 Write property test for cross-platform execution

    - **Feature: ricecoder-installation, Property 4: Cross-Platform Execution**
    - For any binary on any platform, it SHALL execute correctly
    - Test each platform/architecture combination (6 targets: Linux x86_64/ARM64, macOS x86_64/ARM64, Windows x86_64/ARM64)
    - Verify binary executes without errors
    - **Validates: Requirements 6.6, 6.7**

  - [x] 7.5 Write property test for static linking verification

    - **Feature: ricecoder-installation, Property 5: Static Linking Verification**
    - For any Linux binary, it SHALL be statically linked
    - Check binary dependencies with `ldd` or `file`
    - Verify no external dependencies

    - **Validates: Requirements 6.3**

  - [x] 7.6 Write property test for checksum verification

    - **Feature: ricecoder-installation, Property 6: Checksum Verification**
    - For any binary release, SHA256 checksums SHALL match
    - Download binary and checksum

    - Verify checksum matches binary
    - **Validates: Requirements 6.8, 7.3**

  - [x] 7.7 Write property test for release pipeline completeness

    - **Feature: ricecoder-installation, Property 7: Release Pipeline Completeness**
    - For any version tag, all artifacts SHALL be built and published
    - Verify all 6 platform binaries exist (Linux x86_64/ARM64, macOS x86_64/ARM64, Windows x86_64/ARM64)
    - Verify checksums exist for all binaries
    - Verify Docker image exists
    - Verify npm package exists
    - **Validates: Requirements 7.1, 7.2, 7.5, 7.6**

- [x] 8. Integration Testing

  - [x] 8.1 Write integration tests for curl script installation

    - Test curl script with real GitHub Releases
    - Test on Linux, macOS, Windows
    - Test error scenarios (network failure, invalid checksum)
    - *Requirements: 1.1, 1.2*

  - [x] 8.2 Write integration tests for package manager installations
    - Test cargo install from crates.io
    - Test npm install from npm registry
    - Test Docker pull from Docker Hub
    - *Requirements: 2.2, 2.1, 3.3*

  - [x] 8.3 Write integration tests for binary execution
    - Test downloaded binaries on each platform
    - Test all verification commands
    - Test error handling
    - *Requirements: 4.2, 5.1, 5.2, 5.3*

- [x] 9. Documentation

  - [x] 9.1 Update README.md with installation methods

    - Add installation methods section
    - Include quick start for each method (curl, cargo, npm, docker, binary)
    - Add troubleshooting section
    - Include platform support matrix
    - *Requirements: 1.1, 2.1, 3.1, 4.1*

  - [x] 9.2 Update wiki documentation for installation

    - Update Installation-Setup.md page in projects/ricecoder.wiki
    - Document each installation method in detail
    - Include platform-specific instructions
    - Provide examples for each method
    - *Requirements: 1.1, 2.1, 3.1, 4.1*

  - [x] 9.3 Create troubleshooting guide

    - Document common installation issues
    - Provide solutions for each issue
    - Include error messages and remediation steps
    - Link to relevant documentation
    - *Requirements: 1.3, 5.4*

- [x] 10. Checkpoint - Ensure all tests pass


  - Ensure all tests pass, ask the user if questions arise.


- [-] 11. Release and Publish



  - [ ] 11.1 Create version tag and trigger release workflow
    - Tag commit with version (v0.6.0)
    - Push tag to GitHub
    - Verify GitHub Actions workflow triggers
    - Monitor workflow execution
    - *Requirements: 7.1*

  - [ ] 11.2 Verify release artifacts on GitHub Releases
    - Check GitHub Releases page
    - Verify all 5 platform binaries present
    - Verify checksums present and correct
    - Verify release notes are complete
    - *Requirements: 6.8, 6.9*

  - [ ] 11.3 Verify package availability on all registries
    - Test `cargo install ricecoder` from crates.io
    - Test `npm install -g ricecoder` from npm registry
    - Test `docker pull moabualruz/ricecoder:latest` from Docker Hub

    - Verify all installations work correctly
    - *Requirements: 2.2, 2.1, 3.3*

  - [ ] 11.4 Update project documentation and status
    - Update project status in wiki
    - Update Development Roadmap
    - Update Project Status dashboard
    - Announce release completion
    - *Requirements: 6.9*

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **Design Document**: `.kiro/specs/ricecoder-installation/design.md`
