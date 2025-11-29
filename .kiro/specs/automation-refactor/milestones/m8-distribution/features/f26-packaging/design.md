# Design: M8.F26 - Distribution Packaging

## Overview

Feature F26 implements a distribution packaging system that creates platform-specific binary packages, generates integrity checksums, and verifies build reproducibility. The system ensures consistent, verifiable releases across multiple platforms (Linux, macOS, Windows) with cryptographic integrity validation.

## Architecture

### High-Level Design

```
Release Build
    ↓
[Package Generator] → Creates platform-specific archives
    ↓
[Checksum Generator] → Computes SHA256 hashes
    ↓
[Reproducibility Verifier] → Validates consistency
    ↓
[Report Generator] → Documents results
    ↓
Distribution Directory (organized by platform)
```

### Distribution Directory Structure

```
dist/
├── linux/
│   ├── automation-x86_64-linux.tar.gz
│   └── automation-aarch64-linux.tar.gz
├── macos/
│   ├── automation-x86_64-macos.tar.gz
│   └── automation-aarch64-macos.tar.gz
├── windows/
│   ├── automation-x86_64-windows.zip
│   └── automation-aarch64-windows.zip
├── checksums/
│   └── SHA256SUMS
└── metadata/
    ├── release-info.json
    └── build-manifest.json
```

### Directory Initialization Workflow

The distribution directory is initialized before packaging begins:

1. **Create Platform Directories**: Create `linux/`, `macos/`, `windows/` subdirectories
2. **Create Checksums Directory**: Create `checksums/` subdirectory for storing SHA256 hashes
3. **Create Metadata Directory**: Create `metadata/` subdirectory for storing release information
4. **Verify Structure**: Ensure all directories are empty and writable before proceeding

### Package Generation Pipeline

1. **Artifact Collection**: Gather compiled binaries and required assets
2. **Platform-Specific Packaging**: Create archives in platform-appropriate format
   - Linux/macOS: tar.gz with executable permissions preserved
   - Windows: zip with proper line endings
3. **Metadata Recording**: Store package info (size, creation time, platform) in `metadata/` directory
4. **Verification**: Ensure all packages created successfully and are non-empty

### Checksum Generation

1. **Hash Computation**: Calculate SHA256 for each package
2. **Checksum File**: Write in standard format: `<hash> <filename>`
3. **Verification Support**: Enable users to verify with `sha256sum -c SHA256SUMS`

### Reproducibility Verification

1. **Build Repetition**: Rebuild with identical inputs
2. **Hash Comparison**: Compare checksums from multiple builds
3. **Difference Detection**: Log specific differences (size, content, timestamps)
4. **Report Generation**: Document reproducibility status per package

## Components and Interfaces

### PackageManager

**Responsibility**: Create platform-specific distribution packages

**Interface**:

```rust
pub trait PackageManager {
    fn create_package(&self, platform: Platform, artifacts: &[Artifact]) -> Result<Package>;
    fn verify_package(&self, package: &Package) -> Result<PackageVerification>;
}
```

**Key Methods**:

- `create_package()`: Generate archive for target platform
- `verify_package()`: Validate package integrity and contents

### ChecksumGenerator

**Responsibility**: Generate and verify SHA256 checksums

**Interface**:

```rust
pub trait ChecksumGenerator {
    fn generate_checksums(&self, packages: &[Package]) -> Result<ChecksumFile>;
    fn verify_checksums(&self, checksums: &ChecksumFile) -> Result<VerificationReport>;
}
```

**Key Methods**:

- `generate_checksums()`: Compute hashes for all packages
- `verify_checksums()`: Validate packages against checksums

### ReproducibilityVerifier

**Responsibility**: Verify builds are reproducible

**Interface**:

```rust
pub trait ReproducibilityVerifier {
    fn verify_reproducibility(&self, build1: &[Package], build2: &[Package]) -> Result<ReproducibilityReport>;
}
```

**Key Methods**:

- `verify_reproducibility()`: Compare builds and report differences

### ReportGenerator

**Responsibility**: Generate human-readable reports

**Interface**:

```rust
pub trait ReportGenerator {
    fn generate_packaging_report(&self, results: &PackagingResults) -> Result<String>;
    fn generate_reproducibility_report(&self, results: &ReproducibilityResults) -> Result<String>;
}
```

## Data Models

### Package

```rust
pub struct Package {
    pub platform: Platform,
    pub filename: String,
    pub path: PathBuf,
    pub size: u64,
    pub created_at: DateTime<Utc>,
    pub checksum: Option<String>,
}

pub enum Platform {
    LinuxX86_64,
    LinuxAarch64,
    MacosX86_64,
    MacosAarch64,
    WindowsX86_64,
    WindowsAarch64,
}
```

### ChecksumFile

```rust
pub struct ChecksumFile {
    pub entries: Vec<ChecksumEntry>,
    pub created_at: DateTime<Utc>,
}

pub struct ChecksumEntry {
    pub hash: String,
    pub filename: String,
    pub algorithm: String, // "SHA256"
}
```

### ReproducibilityReport

```rust
pub struct ReproducibilityReport {
    pub build1_id: String,
    pub build2_id: String,
    pub results: Vec<PackageReproducibilityResult>,
    pub overall_reproducible: bool,
}

pub struct PackageReproducibilityResult {
    pub package: String,
    pub reproducible: bool,
    pub hash1: String,
    pub hash2: String,
    pub differences: Vec<String>,
}
```

## Error Handling

- **PackageCreationError**: Failed to create package (missing artifacts, compression error)
- **ChecksumError**: Failed to compute or verify checksums
- **ReproducibilityError**: Failed to verify reproducibility
- **IOError**: File system operations failed
- **ValidationError**: Package validation failed

All errors include context (operation, file, reason) for debugging.

## Testing Strategy

### Unit Tests

- Package creation with various artifact combinations
- Checksum generation and verification
- Platform-specific archive format validation
- Error handling for missing files and invalid inputs

### Property-Based Tests

- **Property 1**: Checksum round-trip (generate → verify → match)
- **Property 2**: Reproducibility consistency (same inputs → identical hashes)
- **Property 3**: Package integrity (all artifacts present in archive)

### Integration Tests

- End-to-end packaging workflow
- Multi-platform package generation
- Checksum verification with real packages
- Reproducibility verification across builds

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Checksum Round-Trip Consistency

*For any* set of packages, generating checksums and then verifying them against the same packages SHALL produce a verification report indicating all packages are valid.

Validates: Requirements F26-3

Rationale: This property ensures that the checksum generation and verification process is consistent. If we generate checksums for packages and then immediately verify them, all packages should pass verification.

### Property 2: Reproducible Builds Produce Identical Hashes

*For any* build configuration, running the build process twice with identical inputs SHALL produce packages with identical SHA256 checksums.

Validates: Requirements F26-4

Rationale: This property validates the core reproducibility requirement. Identical inputs must always produce identical outputs, which is verified through checksum comparison.

### Property 3: Package Archive Integrity

*For any* package archive created by the system, extracting the archive and verifying all expected artifacts are present SHALL succeed.

Validates: Requirements F26-2

Rationale: This property ensures that packages contain all required artifacts and can be successfully extracted. It validates that the packaging process preserves all necessary files.

### Property 4: Directory Structure Initialization

*For any* distribution directory initialization, the system SHALL create all required subdirectories (linux, macos, windows, checksums, metadata) and they SHALL be empty and writable.

Validates: Requirements F26-1

Rationale: This property ensures the distribution directory is properly initialized with the correct structure before packaging begins.

## Exit Criteria

- [ ] All components implemented and tested
- [ ] Distribution directory structure created correctly
- [ ] Packages generated for all supported platforms
- [ ] Checksums generated and verified successfully
- [ ] Reproducibility verification working
- [ ] All property-based tests passing (100+ iterations each)
- [ ] Integration tests passing
- [ ] Error handling comprehensive and tested
- [ ] Documentation complete with examples
