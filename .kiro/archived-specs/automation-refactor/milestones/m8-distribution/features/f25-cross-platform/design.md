# Design: M8.F25 - Cross-Platform Builds

## Overview

Feature F25 implements a cross-platform build system that compiles the automation project for Linux, macOS, and Windows. The design leverages Rust's built-in cross-compilation capabilities through rustup targets and provides a unified build pipeline that handles target configuration, compilation, and verification.

**Key Design Decisions:**

- Use Rust's native cross-compilation via rustup targets (no external cross-compilation tools required)
- Sequential build execution for simplicity and clear error reporting
- Platform-specific binary naming for easy identification
- Lightweight verification through binary execution tests

## Architecture

### High-Level Build Flow

```text
Build Trigger
    ↓
Load Target Configuration
    ↓
Verify Toolchains Available
    ↓
For Each Target:
  - Compile with cargo build --target
  - Verify binary exists
  - Run basic functionality tests
    ↓
Generate Verification Report
    ↓
Build Complete
```

### Core Components

1. **Build Configuration Manager**
   - Loads and validates build target definitions
   - Manages platform-specific compiler flags
   - Tracks toolchain availability
   - Provides configuration validation

2. **Cross-Compilation Coordinator**
   - Orchestrates build execution for each target
   - Manages cargo invocations with target-specific flags
   - Handles build output collection
   - Reports compilation errors with context

3. **Binary Verifier**
   - Validates binary file integrity (size, readability)
   - Executes basic functionality tests (--version, --help)
   - Collects verification results
   - Generates verification report

4. **Artifact Manager**
   - Organizes compiled binaries by platform
   - Applies platform-specific naming conventions
   - Manages output directory structure
   - Tracks artifact metadata

## Data Models

### BuildTarget

```rust
pub struct BuildTarget {
    pub name: String,                    // e.g., "linux-x86_64"
    pub rustup_target: String,           // e.g., "x86_64-unknown-linux-gnu"
    pub os: OperatingSystem,             // Linux, macOS, Windows
    pub arch: Architecture,              // x86_64, ARM64
    pub binary_suffix: String,           // "", ".exe" for Windows
    pub compiler_flags: Vec<String>,     // Platform-specific flags
}

pub enum OperatingSystem {
    Linux,
    MacOS,
    Windows,
}

pub enum Architecture {
    X86_64,
    ARM64,
}
```

### BuildResult

```rust
pub struct BuildResult {
    pub target: BuildTarget,
    pub status: BuildStatus,
    pub binary_path: Option<PathBuf>,
    pub error_message: Option<String>,
    pub duration_ms: u64,
}

pub enum BuildStatus {
    Success,
    CompilationFailed,
    VerificationFailed,
}
```

### VerificationReport

```rust
pub struct VerificationReport {
    pub timestamp: DateTime<Utc>,
    pub total_targets: usize,
    pub successful_builds: usize,
    pub failed_builds: usize,
    pub build_results: Vec<BuildResult>,
    pub verification_results: Vec<VerificationResult>,
}

pub struct VerificationResult {
    pub target: String,
    pub binary_exists: bool,
    pub binary_size: u64,
    pub version_test_passed: bool,
    pub help_test_passed: bool,
    pub errors: Vec<String>,
}
```

## Components and Interfaces

### BuildConfigLoader

**Responsibility**: Load and validate build target configuration

**Interface**:
```rust
pub trait BuildConfigLoader {
    fn load_targets(&self) -> Result<Vec<BuildTarget>, ConfigError>;
    fn validate_targets(&self, targets: &[BuildTarget]) -> Result<(), ValidationError>;
    fn get_target(&self, name: &str) -> Result<BuildTarget, NotFoundError>;
}
```

### CrossCompilationCoordinator

**Responsibility**: Orchestrate compilation for all targets

**Interface**:
```rust
pub trait CrossCompilationCoordinator {
    fn check_toolchains(&self, targets: &[BuildTarget]) -> Result<ToolchainStatus, ToolchainError>;
    fn build_all(&self, targets: &[BuildTarget]) -> Result<Vec<BuildResult>, BuildError>;
    fn build_target(&self, target: &BuildTarget) -> Result<BuildResult, BuildError>;
}
```

### BinaryVerifier

**Responsibility**: Verify compiled binaries are functional

**Interface**:
```rust
pub trait BinaryVerifier {
    fn verify_binary(&self, path: &Path, target: &BuildTarget) -> Result<VerificationResult, VerificationError>;
    fn run_version_test(&self, path: &Path) -> Result<bool, ExecutionError>;
    fn run_help_test(&self, path: &Path) -> Result<bool, ExecutionError>;
}
```

### ArtifactManager

**Responsibility**: Organize and track build artifacts

**Interface**:
```rust
pub trait ArtifactManager {
    fn organize_artifacts(&self, results: &[BuildResult]) -> Result<(), OrganizationError>;
    fn get_artifact_path(&self, target: &BuildTarget) -> PathBuf;
    fn generate_manifest(&self, results: &[BuildResult]) -> Result<String, ManifestError>;
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Configuration Completeness


*For any* build configuration, loading the configuration SHALL result in all three required platforms (Linux x86_64, macOS x86_64/ARM64, Windows x86_64) being present in the loaded targets.
**Validates: Requirements F25-1.1**

### Property 2: Target Validation Correctness


*For any* build target identifier, the validation function SHALL accept valid Rust toolchain identifiers (e.g., x86_64-unknown-linux-gnu) and reject invalid identifiers with a clear error message.
**Validates: Requirements F25-1.2**

### Property 3: Toolchain Availability Reporting

*For any* set of configured targets, the toolchain verification report SHALL accurately identify which targets have available toolchains and which are missing, with no false positives or false negatives.
**Validates: Requirements F25-1.3, F25-1.4**

### Property 4: Toolchain Check on Initialization

*For any* build system initialization, the system SHALL check for required toolchains for each configured target and report the status before proceeding with compilation.
**Validates: Requirements F25-2.1**

### Property 5: Missing Toolchain Error Messages

*For any* missing toolchain, the error message SHALL include specific installation instructions (e.g., "rustup target add x86_64-apple-darwin") that can be executed to resolve the issue.
**Validates: Requirements F25-2.2**

### Property 6: Build Environment Configuration

*For any* set of available toolchains, the build environment SHALL be configured with appropriate compiler flags and linker settings specific to each target platform.
**Validates: Requirements F25-2.3**

### Property 7: Configuration Verification Compilation

*For any* configured cross-compilation setup, the system SHALL successfully compile a minimal test binary for each target to verify the configuration is correct.
**Validates: Requirements F25-2.4**

### Property 8: Sequential Build Execution

*For any* build trigger, the system SHALL compile the project for each configured target platform sequentially, completing one target before starting the next.
**Validates: Requirements F25-3.1**

### Property 9: Platform-Specific Binary Naming

*For any* successful compilation, the resulting binary file SHALL have a platform-specific name following the convention: `automation-{platform}-{arch}{suffix}` (e.g., automation-linux-x86_64, automation-macos-arm64, automation-windows-x86_64.exe).
**Validates: Requirements F25-3.2**

### Property 10: Build Failure Halting

*For any* compilation failure, the build process SHALL immediately halt and report which target failed and the specific compilation error, preventing further targets from being built.
**Validates: Requirements F25-3.3**

### Property 11: Binary Existence After Success

*For any* successful build completion, all expected binary files SHALL exist in the output directory with correct platform-specific names for each configured target.
**Validates: Requirements F25-3.4**

### Property 12: Binary File Integrity

*For any* produced binary file, the file SHALL have size > 0 bytes and SHALL be readable by the system, indicating the binary was successfully written to disk.
**Validates: Requirements F25-4.1**

### Property 13: Binary Functionality Verification

*For any* binary file, executing the binary with `--version` and `--help` flags SHALL succeed and produce output, confirming the binary is functional on its target platform.
**Validates: Requirements F25-4.2**

### Property 14: Verification Report Generation

*For any* set of verified binaries, the system SHALL generate a verification report documenting each binary tested, its verification status, and any errors encountered.
**Validates: Requirements F25-4.3**

### Property 15: Failed Verification Status


*For any* binary that fails verification, the system SHALL report the specific failure reason and mark the overall build status as unsuccessful, preventing the build from being marked as complete.
**Validates: Requirements F25-4.4**

## Error Handling

**Compilation Errors**: Captured from cargo output, reported with target context
**Toolchain Errors**: Clear instructions for missing toolchains (e.g., "rustup target add x86_64-apple-darwin")
**Verification Errors**: Specific failure reason (binary missing, test failed, etc.)
**Configuration Errors**: Validation errors with suggestions for correction

## Testing Strategy

### Unit Tests

- Target configuration validation
- Binary naming convention generation
- Verification result parsing
- Error message formatting

### Integration Tests

- End-to-end build for each target (if toolchains available)
- Artifact organization and naming
- Verification report generation
- Error handling for missing toolchains

### Property-Based Tests

- Build results are consistent across runs (determinism)
- All configured targets produce binaries or clear errors
- Verification reports accurately reflect build status

## Exit Criteria

- [ ] Build target configuration system implemented and tested
- [ ] Cross-compilation coordinator handles all target platforms
- [ ] Binary verification validates artifacts correctly
- [ ] Artifact manager organizes binaries with platform-specific naming
- [ ] Build pipeline executes successfully for all targets
- [ ] Verification report generated with complete status information
- [ ] Error handling provides clear, actionable messages
- [ ] All tests pass (unit, integration, property-based)
