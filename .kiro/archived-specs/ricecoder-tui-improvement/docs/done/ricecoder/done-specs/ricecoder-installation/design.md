# Installation Methods - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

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

Installation Methods provides multiple installation options including curl, package managers, Docker, and binaries.

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

```
Release Trigger (Git Tag)
    ↓
GitHub Actions CI/CD
    ├─ Build x86_64-linux-musl
    ├─ Build aarch64-linux-musl
    ├─ Build x86_64-darwin
    ├─ Build aarch64-darwin
    ├─ Build x86_64-windows
    └─ Build aarch64-windows
    ↓
Generate Checksums & Release Notes
    ↓
Publish Artifacts
    ├─ GitHub Releases (binaries + checksums)
    ├─ Docker Hub (container image)
    ├─ npm Registry (npm package)
    └─ crates.io (Cargo crate)
    ↓
User Installation
    ├─ Curl Script → Download & Verify
    ├─ Cargo Install → Compile from source
    ├─ Package Manager → System integration
    ├─ Docker → Container runtime
    └─ Binary → Direct execution
```

---

## Components

### Binary Release Pipeline

**GitHub Actions Workflow**:

- Triggered on version tags (v0.6.0)
- Builds for 5 targets using `cross-rs`
- Generates SHA256 checksums
- Uploads to GitHub Releases
- Publishes Docker image to Docker Hub
- Publishes npm package to npm registry
- Sends notifications on build failure

**Build Targets** (with static linking for Linux):

- `x86_64-unknown-linux-musl` - Linux x86_64 (statically linked, works on any Linux distribution)
- `aarch64-unknown-linux-musl` - Linux ARM64 (statically linked, works on any Linux distribution)
- `x86_64-apple-darwin` - macOS Intel
- `aarch64-apple-darwin` - macOS Apple Silicon
- `x86_64-pc-windows-msvc` - Windows x86_64
- `aarch64-pc-windows-msvc` - Windows ARM64

**Build Performance**:

- All builds run in parallel (matrix strategy)
- Estimated total time: 15-20 minutes
- Caching enabled for dependencies
- Incremental compilation where possible

### Curl Installation Script

**Features**:

- Detects OS and architecture
- Downloads appropriate binary
- Verifies SHA256 checksum
- Extracts and installs to PATH
- Verifies installation
- Provides helpful error messages

**Flags Used**:

- `-f` - Treat HTTP errors as failures
- `-s` - Silent mode (no progress meter)
- `-S` - Show errors even in silent mode
- `-L` - Follow HTTP redirects

### Package Managers

**Cargo (crates.io)**:

- Publish to crates.io
- Users: `cargo install ricecoder`
- Target: Rust developers

**npm (npm registry)**:

- Publish npm package with pre-built binaries
- Post-install script downloads binary
- Users: `npm install -g ricecoder`
- Target: Node.js developers

**Homebrew (macOS)**:

- Submit formula to Homebrew
- Users: `brew install ricecoder`
- Target: macOS users

**Linux Distributions**:

- Debian/Ubuntu: PPA or deb package
- Fedora/RHEL: COPR or rpm package
- Arch: AUR package
- Target: Linux users

### Docker Support

**Multi-Stage Build**:

- Stage 1: Build with Rust toolchain
- Stage 2: Runtime with Alpine base
- Result: ~50-100 MB image

**Features**:

- Minimal image size
- Static binary (MUSL)
- Alpine base (5 MB)
- Published to Docker Hub

**Usage**:

```bash
docker run moabualruz/ricecoder:latest --version
docker run -v $(pwd):/workspace moabualruz/ricecoder:latest chat
```

### Verification

**Installation Verification**:

- `ricecoder --version` - Display version
- `ricecoder --help` - Display help
- `ricecoder init` - Test initialization
- `ricecoder chat` - Test basic functionality

**Checksum Verification**:

- SHA256 checksums published with releases
- Curl script verifies before installation
- Users can manually verify: `sha256sum -c rice.tar.gz.sha256`

---

## Acceptance Criteria Testing Prework

### Requirement 1: Curl Script Installation

1.1 WHEN curl script is executed THEN installation begins
  Thoughts: This is testing that the script starts execution. We can test by running the script and checking for initial output/logging.
  Testable: yes - example

1.2 WHEN installation completes THEN ricecoder is available
  Thoughts: This is a general property - after any successful installation, ricecoder should be available in PATH. We can test by running `which ricecoder` or `ricecoder --version`.
  Testable: yes - property

1.3 WHEN installation fails THEN error is reported
  Thoughts: This is testing error handling. We can test by simulating failures (network error, permission denied) and checking for error messages.
  Testable: yes - property

1.4 WHEN installation succeeds THEN binary is in PATH
  Thoughts: This is testing that the binary is accessible from PATH. We can verify by checking PATH environment variable and file existence.
  Testable: yes - property

1.5 WHEN script is run again THEN it updates or reinstalls
  Thoughts: This is testing idempotence - running the script twice should result in the same state. This is a round-trip property.
  Testable: yes - property

### Requirement 2: Package Manager Support

2.1 WHEN npm install is executed THEN ricecoder is installed
  Thoughts: This is testing npm package installation. We can test by running `npm install -g ricecoder` and checking for success.
  Testable: yes - example

2.2 WHEN cargo install is executed THEN ricecoder is installed
  Thoughts: This is testing cargo package installation. We can test by running `cargo install ricecoder` and checking for success.
  Testable: yes - example

2.3 WHEN homebrew install is executed THEN ricecoder is installed
  Thoughts: This is testing homebrew installation. We can test by running `brew install ricecoder` and checking for success.
  Testable: yes - example

2.4 WHEN installation completes THEN ricecoder is available
  Thoughts: Same as 1.2 - general property that ricecoder is available after installation.
  Testable: yes - property

2.5 WHEN installation fails THEN error is reported
  Thoughts: Same as 1.3 - testing error handling across package managers.
  Testable: yes - property

### Requirement 3: Docker Support

3.1 WHEN docker image is pulled THEN image is available
  Thoughts: This is testing Docker image availability. We can test by running `docker pull` and checking for success.
  Testable: yes - example

3.2 WHEN docker container is run THEN ricecoder starts
  Thoughts: This is testing that the container starts successfully. We can test by running `docker run` and checking for startup.
  Testable: yes - property

3.3 WHEN container runs THEN ricecoder is functional
  Thoughts: This is testing that ricecoder works inside the container. We can test by running commands inside the container.
  Testable: yes - property

3.4 WHEN container exits THEN state is preserved
  Thoughts: This is testing that configuration/state persists across container runs. This is a round-trip property.
  Testable: yes - property

3.5 WHEN image is updated THEN new version is available
  Thoughts: This is testing that new versions are available. We can test by checking Docker Hub for new tags.
  Testable: yes - example

### Requirement 4: Binary Releases

4.1 WHEN binary is downloaded THEN it's executable
  Thoughts: This is testing that downloaded binaries have execute permissions. We can test by checking file permissions.
  Testable: yes - property

4.2 WHEN binary is run THEN ricecoder starts
  Thoughts: This is testing that the binary executes successfully. We can test by running the binary and checking for startup.
  Testable: yes - property

4.3 WHEN binary is updated THEN new version is available
  Thoughts: This is testing that new versions are available. We can test by checking GitHub Releases for new versions.
  Testable: yes - example

4.4 WHEN binary is installed THEN it's in PATH
  Thoughts: Same as 1.4 - testing that binary is accessible from PATH.
  Testable: yes - property

4.5 WHEN binary fails THEN error is reported
  Thoughts: This is testing error handling when binary execution fails.
  Testable: yes - property

### Requirement 5: Installation Verification

5.1 WHEN ricecoder --version is run THEN version is displayed
  Thoughts: This is testing the version command. We can test by running the command and checking output format.
  Testable: yes - property

5.2 WHEN ricecoder --help is run THEN help is displayed
  Thoughts: This is testing the help command. We can test by running the command and checking for help content.
  Testable: yes - property

5.3 WHEN ricecoder init is run THEN initialization works
  Thoughts: This is testing initialization. We can test by running init and checking for configuration creation.
  Testable: yes - property

5.4 WHEN ricecoder is used THEN it functions correctly
  Thoughts: This is a general property that ricecoder works correctly. We can test by running basic commands.
  Testable: yes - property

5.5 WHEN installation is broken THEN error is reported
  Thoughts: This is testing error reporting for broken installations.
  Testable: yes - property

### Requirement 6: Cross-Platform Binary Compilation

6.1 WHEN binary release is published THEN binaries are available for x86_64 architecture
  Thoughts: This is testing that x86_64 binaries are published. We can test by checking GitHub Releases.
  Testable: yes - example

6.2 WHEN binary release is published THEN binaries are available for ARM64 architecture
  Thoughts: This is testing that ARM64 binaries are published. We can test by checking GitHub Releases.
  Testable: yes - example

6.3 WHEN binary release is published THEN Linux binary is statically linked and works on any Linux distribution
  Thoughts: This is testing that Linux binaries are statically linked. We can test by checking binary dependencies with `ldd` or `file`.
  Testable: yes - property

6.4 WHEN binary release is published THEN binaries are available for macOS
  Thoughts: This is testing that macOS binaries are published. We can test by checking GitHub Releases.
  Testable: yes - example

6.5 WHEN binary release is published THEN binaries are available for Windows
  Thoughts: This is testing that Windows binaries are published. We can test by checking GitHub Releases.
  Testable: yes - example

6.6 WHEN binary is downloaded for a platform THEN it executes correctly on that platform
  Thoughts: This is testing cross-platform execution. We can test by downloading and running binaries on each platform.
  Testable: yes - property

6.7 WHEN binary is downloaded for an architecture THEN it executes correctly on that architecture
  Thoughts: This is testing cross-architecture execution. We can test by downloading and running binaries on each architecture.
  Testable: yes - property

6.8 WHEN binary is released THEN SHA256 checksums are published for verification
  Thoughts: This is testing that checksums are published. We can test by checking GitHub Releases for checksum files.
  Testable: yes - property

6.9 WHEN binary is released THEN release notes document supported platforms and architectures
  Thoughts: This is testing that release notes are complete. We can test by checking release notes content.
  Testable: yes - property

### Requirement 7: Automated Release Pipeline

7.1 WHEN code is tagged with version THEN GitHub Actions builds all platform binaries
  Thoughts: This is testing that GitHub Actions is triggered on version tags. We can test by checking workflow runs.
  Testable: yes - example

7.2 WHEN build completes THEN binaries are uploaded to GitHub Releases
  Thoughts: This is testing that binaries are uploaded. We can test by checking GitHub Releases for artifacts.
  Testable: yes - property

7.3 WHEN build completes THEN checksums are generated and published
  Thoughts: This is testing that checksums are generated. We can test by checking for checksum files in releases.
  Testable: yes - property

7.4 WHEN build fails THEN maintainer is notified with error details
  Thoughts: This is testing error notification. We can test by checking GitHub Actions notifications.
  Testable: yes - example

7.5 WHEN release is published THEN Docker image is built and pushed to Docker Hub
  Thoughts: This is testing Docker image publishing. We can test by checking Docker Hub for new images.
  Testable: yes - property

7.6 WHEN release is published THEN npm package is published to npm registry
  Thoughts: This is testing npm package publishing. We can test by checking npm registry for new versions.
  Testable: yes - property

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Installation Completeness

*For any* installation method (curl, npm, cargo, homebrew, docker, binary), after successful installation, ricecoder SHALL be available and executable.

**Validates: Requirements 1.2, 2.4, 3.3, 4.2**

### Property 2: Verification Accuracy

*For any* installed ricecoder, verification commands (--version, --help, init) SHALL report correct status and output.

**Validates: Requirements 5.1, 5.2, 5.3**

### Property 3: Update Safety

*For any* update operation, existing configuration and state SHALL be preserved.

**Validates: Requirements 1.5, 3.4, 4.3**

### Property 4: Cross-Platform Execution

*For any* binary downloaded for a specific platform and architecture, it SHALL execute correctly on that platform/architecture.

**Validates: Requirements 6.6, 6.7**

### Property 5: Static Linking Verification

*For any* Linux binary release, the binary SHALL be statically linked and execute on any Linux distribution without external dependencies.

**Validates: Requirements 6.3**

### Property 6: Checksum Verification

*For any* binary release, SHA256 checksums SHALL be published and match the actual binary content.

**Validates: Requirements 6.8, 7.3**

### Property 7: Release Pipeline Completeness

*For any* version tag, GitHub Actions SHALL build binaries for all supported platforms/architectures, generate checksums, and publish to all configured registries.

**Validates: Requirements 7.1, 7.2, 7.5, 7.6**

---

## Non-Functional Requirements

### Performance

- Installation SHALL complete in less than 5 minutes
  - Curl script: <2 minutes (download + extract + verify)
  - Cargo install: <5 minutes (compile from source)
  - npm install: <3 minutes (download binary + extract)
  - Docker pull: <2 minutes (download image)

- Binary startup SHALL complete in less than 2 seconds
  - Measured from process start to ready state
  - Includes initialization and configuration loading

- Version check SHALL complete in less than 1 second
  - `ricecoder --version` response time
  - Minimal overhead for quick verification

### Reliability

- Installation process SHALL be reliable across supported platforms
  - Success rate >99% for all installation methods
  - Graceful handling of network failures with retry logic
  - Clear error messages for troubleshooting

- Binary execution SHALL be stable and consistent
  - No crashes or undefined behavior
  - Consistent output across runs
  - Proper error handling for edge cases

- Update operations SHALL preserve existing configuration
  - Configuration files not overwritten
  - User settings retained after update
  - Rollback capability if update fails

### Security

- Installation scripts SHALL validate checksums before execution
  - SHA256 verification before binary installation
  - Reject binaries with mismatched checksums
  - Clear error messages for verification failures

- Binaries SHALL be cryptographically signed (future enhancement)
  - GPG signatures for release artifacts
  - Signature verification in installation scripts

- Downloads SHALL be verified against published checksums
  - Checksum files published alongside binaries
  - Installation scripts verify before use
  - Support for manual verification by users

### Usability

- Installation process SHALL provide clear progress feedback
  - Progress indicators for long operations
  - Clear status messages at each step
  - Estimated time remaining for downloads

- Error messages SHALL include actionable remediation steps
  - Specific error descriptions
  - Suggested fixes or next steps
  - Links to documentation for common issues

- Verification commands SHALL provide clear success/failure status
  - Exit codes: 0 for success, non-zero for failure
  - Clear output messages
  - Helpful suggestions on failure

---

## Error Handling

### Installation Errors

**Network Failures**:

- Retry with exponential backoff (3 attempts)
- Clear error message with retry count
- Fallback to alternative download source if available

**Permission Errors**:

- Check write permissions before installation
- Suggest using `sudo` or alternative installation method
- Provide instructions for fixing permissions

**Checksum Verification Failures**:

- Reject binary and report mismatch
- Suggest re-downloading
- Provide manual verification instructions

**Disk Space Errors**:

- Check available disk space before installation
- Report required vs available space
- Suggest cleanup steps

### Runtime Errors

**Missing Dependencies**:

- Check for required system libraries
- Provide installation instructions for missing dependencies
- Suggest alternative installation methods

**Configuration Errors**:

- Validate configuration on startup
- Report specific configuration issues
- Provide example configurations

**Execution Failures**:

- Capture and report error details
- Suggest troubleshooting steps
- Provide links to documentation

---

## Testing Strategy

### Unit Testing

- Test installation scripts (bash/shell)
- Test package configurations (npm, cargo, homebrew)
- Test Docker setup and image building
- Test verification commands
- Test error handling and edge cases

### Property-Based Testing

- **Property 1**: Installation completeness - For any installation method, ricecoder SHALL be available after installation
- **Property 2**: Verification accuracy - For any installed ricecoder, verification commands SHALL report correct status
- **Property 3**: Update safety - For any update, existing configuration SHALL be preserved
- **Property 4**: Cross-platform execution - For any binary on any platform, it SHALL execute correctly
- **Property 5**: Static linking verification - For any Linux binary, it SHALL be statically linked
- **Property 6**: Checksum verification - For any binary, checksums SHALL match
- **Property 7**: Release pipeline completeness - For any version tag, all artifacts SHALL be built and published

### Integration Testing

- Test curl script with real downloads
- Test package manager installations
- Test Docker image building and execution
- Test binary execution on multiple platforms
- Test update scenarios
- Test error recovery

### Cross-Platform Testing

- Test on Linux (x86_64, ARM64)
- Test on macOS (Intel, Apple Silicon)
- Test on Windows (x86_64)
- Test on different Linux distributions (Ubuntu, Fedora, Alpine, etc.)

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-installation/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
