# Design: M9.F32 - Release Artifacts

## Overview

Feature F32 implements an automated release artifact preparation system that creates semantic version tags, generates comprehensive release notes from commit history, builds platform-specific binaries, and verifies all artifacts before publication. The system is designed to be deterministic, auditable, and require minimal manual intervention.

## Architecture

The release artifact system follows a pipeline architecture with four sequential stages:

```
Release Initiation
    ↓
Tag Creation (semantic versioning)
    ↓
Release Notes Generation (from commit history)
    ↓
Binary Preparation (multi-platform builds)
    ↓
Verification (functional and structural checks)
    ↓
Artifact Publication
```

### Release Tag Creation

**Purpose**: Create semantic version tags that mark release commits in Git.

**Process**:
1. Extract version from Cargo.toml
2. Validate version follows semantic versioning (X.Y.Z)
3. Create annotated Git tag with format `vX.Y.Z`
4. Verify tag points to current commit
5. Push tag to remote repository

**Inputs**: Current commit, Cargo.toml version
**Outputs**: Git tag, tag verification report

### Release Notes Generation

**Purpose**: Generate comprehensive release notes from commit history between releases.

**Process**:
1. Find previous release tag (or use first commit if no previous tag exists)
2. Extract all commits between previous tag and current tag
3. Parse commit messages to extract type (feat, fix, docs, breaking) using conventional commit format
4. Group commits by type (Breaking Changes, Features, Bug Fixes, Documentation)
5. Generate markdown with categorized changes and summaries
6. Include links to related issues/PRs (e.g., #123, fixes #456)
7. Format as valid markdown and save to RELEASE_NOTES.md

**Inputs**: Previous tag, current tag, commit history
**Outputs**: RELEASE_NOTES.md (markdown format), generation report

### Binary Preparation

**Purpose**: Build and package platform-specific binaries with checksums.

**Process**:
1. Build release binaries for each target platform:
   - Linux x86_64 (musl for portability)
   - macOS x86_64
   - macOS ARM64 (Apple Silicon)
   - Windows x86_64
2. Strip debug symbols and optimize for size
3. Generate SHA256 checksums for each binary
4. Create platform-specific archives (tar.gz for Unix, zip for Windows)
5. Generate checksums file (SHA256SUMS)
6. Organize artifacts in release directory

**Inputs**: Source code, Cargo.toml
**Outputs**: Platform-specific binaries, checksums, archives

### Public Tool Verification

**Purpose**: Verify all artifacts meet quality and functional requirements before publication.

**Process**:
1. Execute binary with `--version` and verify output matches release version (e.g., "1.2.3" from tag "v1.2.3")
2. Execute binary with `--help` and verify help text is displayed with usage information
3. Run full test suite and verify all tests pass (exit code 0)
4. Verify binary size is reasonable (no bloat)
5. Verify checksums are valid (SHA256 round-trip verification)
6. Generate verification report documenting all checks performed and their results

**Inputs**: Binaries, checksums, test suite
**Outputs**: Verification report (markdown format), pass/fail status

## Components and Interfaces

### ReleaseManager

Orchestrates the entire release process.

```rust
pub struct ReleaseManager {
    repo_path: PathBuf,
    version: String,
    artifacts_dir: PathBuf,
}

impl ReleaseManager {
    pub fn new(repo_path: PathBuf) -> Result<Self>;
    pub fn create_release_tag(&self) -> Result<ReleaseTag>;
    pub fn generate_release_notes(&self) -> Result<ReleaseNotes>;
    pub fn prepare_binaries(&self) -> Result<Vec<Binary>>;
    pub fn verify_artifacts(&self) -> Result<VerificationReport>;
}
```

### TagCreator

Handles Git tag creation and verification.

```rust
pub struct TagCreator {
    repo_path: PathBuf,
}

impl TagCreator {
    pub fn create_tag(&self, version: &str) -> Result<ReleaseTag>;
    pub fn verify_tag(&self, tag: &ReleaseTag) -> Result<()>;
    pub fn push_tag(&self, tag: &ReleaseTag) -> Result<()>;
}
```

### NotesGenerator

Generates release notes from commit history.

```rust
pub struct NotesGenerator {
    repo_path: PathBuf,
}

impl NotesGenerator {
    pub fn generate(&self, from_tag: &str, to_tag: &str) -> Result<ReleaseNotes>;
    pub fn categorize_commits(&self, commits: Vec<Commit>) -> CommitCategories;
    pub fn format_markdown(&self, categories: CommitCategories) -> String;
}
```

### BinaryBuilder

Builds platform-specific binaries.

```rust
pub struct BinaryBuilder {
    repo_path: PathBuf,
    targets: Vec<BuildTarget>,
}

impl BinaryBuilder {
    pub fn build_all(&self) -> Result<Vec<Binary>>;
    pub fn build_target(&self, target: BuildTarget) -> Result<Binary>;
    pub fn generate_checksums(&self, binaries: &[Binary]) -> Result<ChecksumFile>;
}
```

### ArtifactVerifier

Verifies artifacts meet quality requirements.

```rust
pub struct ArtifactVerifier {
    artifacts_dir: PathBuf,
}

impl ArtifactVerifier {
    pub fn verify_all(&self) -> Result<VerificationReport>;
    pub fn verify_binary(&self, binary: &Binary) -> Result<BinaryVerification>;
    pub fn verify_checksums(&self, checksums: &ChecksumFile) -> Result<()>;
}
```

## Data Models

### ReleaseTag

```rust
pub struct ReleaseTag {
    pub name: String,           // e.g., "v1.2.3"
    pub commit_hash: String,    // Full commit SHA
    pub created_at: DateTime,
    pub pushed: bool,
}
```

### ReleaseNotes

```rust
pub struct ReleaseNotes {
    pub version: String,                    // e.g., "1.2.3"
    pub date: DateTime,
    pub breaking_changes: Vec<Change>,
    pub features: Vec<Change>,
    pub bug_fixes: Vec<Change>,
    pub documentation: Vec<Change>,
    pub markdown: String,                   // Valid markdown formatted for RELEASE_NOTES.md
}

pub struct Change {
    pub title: String,                      // Commit message title
    pub description: String,                // Full commit message
    pub commit_hash: String,                // Full commit SHA
    pub issue_link: Option<String>,         // Link to issue/PR (e.g., #123)
}
```

### Binary

```rust
pub struct Binary {
    pub platform: Platform,     // Linux, macOS, Windows
    pub arch: Architecture,     // x86_64, ARM64
    pub path: PathBuf,
    pub size_bytes: u64,
    pub checksum_sha256: String,
}

pub enum Platform {
    Linux,
    MacOS,
    Windows,
}

pub enum Architecture {
    X86_64,
    ARM64,
}
```

### VerificationReport

```rust
pub struct VerificationReport {
    pub timestamp: DateTime,
    pub version: String,
    pub checks: Vec<VerificationCheck>,
    pub passed: bool,
    pub summary: String,
}

pub struct VerificationCheck {
    pub name: String,
    pub status: CheckStatus,
    pub details: String,
}

pub enum CheckStatus {
    Passed,
    Failed,
    Skipped,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Semantic Version Tag Format

*For any* release version, when a release tag is created, the tag name SHALL follow the semantic versioning format `vX.Y.Z` where X, Y, and Z are non-negative integers.

**Validates: Requirements F32-1.1**

### Property 2: Tag Commit Consistency

*For any* release tag, the tag SHALL point to the current commit at the time of tag creation, and this relationship SHALL be verifiable through Git.

**Validates: Requirements F32-1.2**

### Property 3: Tag Version Synchronization

*For any* release, the tag name version (extracted from `vX.Y.Z`) SHALL exactly match the version specified in Cargo.toml.

**Validates: Requirements F32-1.3**

### Property 4: Tag Remote Propagation

*For any* release tag created locally, after tag creation completes, the tag SHALL exist on the remote repository and be retrievable by other clients.

**Validates: Requirements F32-1.4**

### Property 5: Commit Range Extraction

*For any* two release tags (previous and current), when release notes are generated, all commits between the two tags SHALL be included in the extracted commit list, and no commits outside this range SHALL be included.

**Validates: Requirements F32-2.1**

### Property 6: Commit Categorization Correctness

*For any* set of commits with conventional commit messages, when release notes are generated, each commit SHALL be categorized according to its type prefix (feat, fix, docs, breaking), and commits with the same type SHALL be grouped together.

**Validates: Requirements F32-2.2**

### Property 7: Issue Link Inclusion

*For any* commit message containing issue references (e.g., `#123`, `fixes #456`), when release notes are generated, the generated notes SHALL include clickable links to those issues.

**Validates: Requirements F32-2.3**

### Property 8: Release Notes Format and Persistence

*For any* generated release notes, the output SHALL be valid markdown that can be parsed and re-serialized without loss of information, and the file SHALL be saved to `RELEASE_NOTES.md` in the repository root.

**Validates: Requirements F32-2.4**

### Property 9: Multi-Platform Binary Completeness

*For any* release, when binaries are prepared, the system SHALL produce executable binaries for all required platforms (Linux x86_64, macOS x86_64, macOS ARM64, Windows x86_64), and each binary SHALL be present and executable.

**Validates: Requirements F32-3.1**

### Property 10: Binary Optimization

*For any* compiled binary, the binary SHALL not contain debug symbols (verified by absence of `.debug_*` sections), and the binary size SHALL be within expected bounds for the platform.

**Validates: Requirements F32-3.2**

### Property 11: Checksum Generation and Verification

*For any* binary, when checksums are generated, a SHA256 checksum SHALL be computed, and re-computing the checksum for the same binary SHALL produce an identical result (round-trip property).

**Validates: Requirements F32-3.3**

### Property 12: Binary Package Completeness

*For any* prepared binary package, the package SHALL contain the executable binary, its corresponding SHA256 checksum, and metadata identifying the platform and architecture.

**Validates: Requirements F32-3.4**

### Property 13: Binary Version Consistency

*For any* compiled binary, when executed with `--version`, the output SHALL contain the release version string that matches the tag version (e.g., `1.2.3` from tag `v1.2.3`).

**Validates: Requirements F32-4.1**

### Property 14: Help Text Availability

*For any* compiled binary, when executed with `--help`, the output SHALL be non-empty and SHALL contain usage information and available command options.

**Validates: Requirements F32-4.2**

### Property 15: Test Suite Pass-Through

*For any* release, when the full test suite is executed, all tests SHALL pass (exit code 0), and no test failures SHALL be present in the output.

**Validates: Requirements F32-4.3**

### Property 16: Verification Report Completeness

*For any* verification run, a verification report SHALL be generated that documents all checks performed, their status (passed/failed/skipped), and relevant details for each check.

**Validates: Requirements F32-4.4**

## Error Handling

All operations return `Result<T, ReleaseError>` with explicit error types:

```rust
pub enum ReleaseError {
    VersionMismatch { expected: String, found: String },
    TagAlreadyExists(String),
    CommitNotFound(String),
    BinaryBuildFailed { target: String, reason: String },
    VerificationFailed { check: String, reason: String },
    GitOperationFailed(String),
    IoError(String),
}
```

## Testing Strategy

### Unit Tests

- Version parsing and validation
- Commit message categorization
- Checksum generation and verification
- Error handling for edge cases

### Integration Tests

- Full release pipeline with test repository
- Tag creation and verification
- Release notes generation from real commits
- Binary building for all platforms
- Artifact verification

### Property-Based Tests

- Version format consistency (round-trip)
- Checksum verification (round-trip)
- Artifact completeness (all platforms present)

## Exit Criteria

- [ ] Release tags created with semantic versioning
- [ ] Release notes generated from commit history
- [ ] Binaries built for all platforms (Linux, macOS, Windows)
- [ ] Checksums generated and verified
- [ ] All verification checks pass
- [ ] Artifacts organized and ready for publication
- [ ] Release ready for publication
