# Release Artifacts API Reference

## Overview

This document provides comprehensive API documentation for the Release Artifacts feature, including all public types, methods, and error handling.

## Table of Contents

- [ReleaseManager](#releasemanager)
- [TagCreator](#tagcreator)
- [NotesGenerator](#notesgenerator)
- [BinaryBuilder](#binarybuilder)
- [ArtifactVerifier](#artifactverifier)
- [Data Models](#data-models)
- [Error Types](#error-types)
- [Examples](#examples)

## ReleaseManager

The main orchestrator for the release process. Coordinates all release operations.

### Constructor

```rust
pub fn new(repo_path: PathBuf) -> Result<Self>
```

Creates a new ReleaseManager for the specified repository.

**Parameters:**
- `repo_path`: Path to the Git repository root

**Returns:** `Result<ReleaseManager, ReleaseError>`

**Example:**
```rust
use std::path::PathBuf;
use automation::infrastructure::release::ReleaseManager;

let manager = ReleaseManager::new(PathBuf::from("."))?;
```

### Methods

#### version()

```rust
pub fn version(&self) -> &str
```

Returns the version from Cargo.toml.

**Returns:** Version string (e.g., "1.2.3")

**Example:**
```rust
println!("Release version: {}", manager.version());
```

#### validate_preconditions()

```rust
pub fn validate_preconditions(&self) -> Result<()>
```

Validates that the repository is ready for release.

**Checks:**
- Repository is clean (no uncommitted changes)
- Cargo.toml exists and is valid
- Version follows semantic versioning
- Remote repository is configured

**Returns:** `Result<(), ReleaseError>`

**Example:**
```rust
manager.validate_preconditions()?;
println!("Repository is ready for release");
```

#### create_release_tag()

```rust
pub fn create_release_tag(&self) -> Result<String>
```

Creates a semantic version tag and pushes it to remote.

**Returns:** Tag name (e.g., "v1.2.3")

**Errors:**
- `VersionMismatch`: Version in Cargo.toml doesn't match expected format
- `TagAlreadyExists`: Tag already exists in repository
- `GitOperationFailed`: Git command failed

**Example:**
```rust
let tag_name = manager.create_release_tag()?;
println!("Created tag: {}", tag_name);
```

#### generate_release_notes()

```rust
pub fn generate_release_notes(&self) -> Result<ReleaseNotes>
```

Generates release notes from commit history.

**Returns:** `ReleaseNotes` struct with categorized commits

**Errors:**
- `CommitNotFound`: Previous tag not found
- `GitOperationFailed`: Git command failed

**Example:**
```rust
let notes = manager.generate_release_notes()?;
println!("Generated {} features", notes.categories.features.len());
```

#### prepare_binaries()

```rust
pub fn prepare_binaries(&self) -> Result<Vec<Binary>>
```

Builds platform-specific binaries.

**Returns:** Vector of `Binary` structs for each platform

**Errors:**
- `BinaryBuildFailed`: Build failed for one or more platforms
- `IoError`: File system error

**Example:**
```rust
let binaries = manager.prepare_binaries()?;
for binary in binaries {
    println!("{} {}: {} bytes", binary.platform, binary.arch, binary.size_bytes);
}
```

#### verify_artifacts()

```rust
pub fn verify_artifacts(&self) -> Result<VerificationReport>
```

Verifies all artifacts meet quality requirements.

**Returns:** `VerificationReport` with check results

**Errors:**
- `VerificationFailed`: One or more checks failed
- `IoError`: File system error

**Example:**
```rust
let report = manager.verify_artifacts()?;
if report.passed {
    println!("All checks passed!");
} else {
    println!("Verification failed: {}", report.summary);
}
```

#### run_full_pipeline()

```rust
pub fn run_full_pipeline(&self) -> Result<ReleaseInfo>
```

Runs the complete release pipeline.

**Returns:** `ReleaseInfo` with summary of all operations

**Errors:** Any error from individual operations

**Example:**
```rust
let info = manager.run_full_pipeline()?;
println!("Release {} completed", info.version);
println!("Created {} binaries", info.binaries.len());
```

#### log_operation()

```rust
pub fn log_operation(&self, operation: &str, status: &str, message: &str) -> Result<()>
```

Logs a release operation for audit trail.

**Parameters:**
- `operation`: Operation name (e.g., "create_tag")
- `status`: Status (e.g., "success", "failed")
- `message`: Detailed message

**Returns:** `Result<(), ReleaseError>`

**Example:**
```rust
manager.log_operation("create_tag", "success", "Created tag v1.2.3")?;
```

## TagCreator

Handles Git tag creation and verification.

### Constructor

```rust
pub fn new(repo_path: PathBuf) -> Result<Self>
```

Creates a new TagCreator.

**Parameters:**
- `repo_path`: Path to Git repository

**Returns:** `Result<TagCreator, ReleaseError>`

### Methods

#### create_tag()

```rust
pub fn create_tag(&self, version: &str) -> Result<ReleaseTag>
```

Creates an annotated Git tag.

**Parameters:**
- `version`: Version string (e.g., "1.2.3")

**Returns:** `ReleaseTag` struct

**Errors:**
- `VersionMismatch`: Invalid version format
- `TagAlreadyExists`: Tag already exists
- `GitOperationFailed`: Git command failed

**Example:**
```rust
let tag = creator.create_tag("1.2.3")?;
println!("Created tag: {}", tag.name);
```

#### verify_tag()

```rust
pub fn verify_tag(&self, tag: &ReleaseTag) -> Result<()>
```

Verifies tag points to correct commit.

**Parameters:**
- `tag`: ReleaseTag to verify

**Returns:** `Result<(), ReleaseError>`

**Example:**
```rust
creator.verify_tag(&tag)?;
println!("Tag verified");
```

#### push_tag()

```rust
pub fn push_tag(&self, tag: &ReleaseTag) -> Result<()>
```

Pushes tag to remote repository.

**Parameters:**
- `tag`: ReleaseTag to push

**Returns:** `Result<(), ReleaseError>`

**Example:**
```rust
creator.push_tag(&tag)?;
println!("Tag pushed to remote");
```

## NotesGenerator

Generates release notes from commit history.

### Constructor

```rust
pub fn new(repo_path: PathBuf) -> Result<Self>
```

Creates a new NotesGenerator.

**Parameters:**
- `repo_path`: Path to Git repository

**Returns:** `Result<NotesGenerator, ReleaseError>`

### Methods

#### generate()

```rust
pub fn generate(&self, from_tag: &str, to_tag: &str) -> Result<ReleaseNotes>
```

Generates release notes between two tags.

**Parameters:**
- `from_tag`: Starting tag (e.g., "v1.2.2")
- `to_tag`: Ending tag (e.g., "v1.2.3")

**Returns:** `ReleaseNotes` struct

**Errors:**
- `CommitNotFound`: Tag not found
- `GitOperationFailed`: Git command failed

**Example:**
```rust
let notes = generator.generate("v1.2.2", "v1.2.3")?;
println!("Generated {} features", notes.categories.features.len());
```

#### categorize_commits()

```rust
pub fn categorize_commits(&self, commits: Vec<Commit>) -> CommitCategories
```

Categorizes commits by type.

**Parameters:**
- `commits`: Vector of commits to categorize

**Returns:** `CommitCategories` struct

**Example:**
```rust
let categories = generator.categorize_commits(commits);
println!("Features: {}", categories.features.len());
println!("Bug fixes: {}", categories.bug_fixes.len());
```

#### format_markdown()

```rust
pub fn format_markdown(&self, categories: CommitCategories) -> String
```

Formats categorized commits as markdown.

**Parameters:**
- `categories`: CommitCategories to format

**Returns:** Markdown string

**Example:**
```rust
let markdown = generator.format_markdown(categories);
println!("{}", markdown);
```

## BinaryBuilder

Builds platform-specific binaries.

### Constructor

```rust
pub fn new(repo_path: PathBuf) -> Result<Self>
```

Creates a new BinaryBuilder.

**Parameters:**
- `repo_path`: Path to project root

**Returns:** `Result<BinaryBuilder, ReleaseError>`

### Methods

#### build_all()

```rust
pub fn build_all(&self) -> Result<Vec<Binary>>
```

Builds binaries for all platforms.

**Returns:** Vector of `Binary` structs

**Errors:**
- `BinaryBuildFailed`: Build failed for one or more platforms
- `IoError`: File system error

**Example:**
```rust
let binaries = builder.build_all()?;
for binary in binaries {
    println!("{}: {} bytes", binary.platform, binary.size_bytes);
}
```

#### build_target()

```rust
pub fn build_target(&self, target: BuildTarget) -> Result<Binary>
```

Builds binary for specific platform.

**Parameters:**
- `target`: BuildTarget enum (Linux, macOS, Windows)

**Returns:** `Binary` struct

**Errors:**
- `BinaryBuildFailed`: Build failed
- `IoError`: File system error

**Example:**
```rust
let binary = builder.build_target(BuildTarget::Linux)?;
println!("Built Linux binary: {} bytes", binary.size_bytes);
```

#### generate_checksums()

```rust
pub fn generate_checksums(&self, binaries: &[Binary]) -> Result<ChecksumFile>
```

Generates SHA256 checksums for binaries.

**Parameters:**
- `binaries`: Slice of Binary structs

**Returns:** `ChecksumFile` struct

**Errors:**
- `IoError`: File system error

**Example:**
```rust
let checksums = builder.generate_checksums(&binaries)?;
println!("Generated {} checksums", checksums.entries.len());
```

## ArtifactVerifier

Verifies artifacts meet quality requirements.

### Constructor

```rust
pub fn new(artifacts_dir: PathBuf) -> Result<Self>
```

Creates a new ArtifactVerifier.

**Parameters:**
- `artifacts_dir`: Directory containing artifacts

**Returns:** `Result<ArtifactVerifier, ReleaseError>`

### Methods

#### verify_all()

```rust
pub fn verify_all(&self) -> Result<VerificationReport>
```

Runs all verification checks.

**Returns:** `VerificationReport` struct

**Errors:**
- `VerificationFailed`: One or more checks failed
- `IoError`: File system error

**Example:**
```rust
let report = verifier.verify_all()?;
println!("Checks passed: {}", report.checks.iter().filter(|c| c.status == CheckStatus::Passed).count());
```

#### verify_binary()

```rust
pub fn verify_binary(&self, binary: &Binary) -> Result<BinaryVerification>
```

Verifies a single binary.

**Parameters:**
- `binary`: Binary to verify

**Returns:** `BinaryVerification` struct

**Errors:**
- `VerificationFailed`: Verification failed
- `IoError`: File system error

**Example:**
```rust
let verification = verifier.verify_binary(&binary)?;
println!("Binary verified: {}", verification.passed);
```

#### verify_checksums()

```rust
pub fn verify_checksums(&self, checksums: &ChecksumFile) -> Result<()>
```

Verifies SHA256 checksums.

**Parameters:**
- `checksums`: ChecksumFile to verify

**Returns:** `Result<(), ReleaseError>`

**Example:**
```rust
verifier.verify_checksums(&checksums)?;
println!("All checksums verified");
```

## Data Models

### ReleaseTag

Represents a Git release tag.

```rust
pub struct ReleaseTag {
    pub name: String,           // e.g., "v1.2.3"
    pub commit_hash: String,    // Full commit SHA
    pub created_at: DateTime,
    pub pushed: bool,
}
```

### ReleaseNotes

Represents generated release notes.

```rust
pub struct ReleaseNotes {
    pub version: String,                    // e.g., "1.2.3"
    pub date: DateTime,
    pub categories: CommitCategories,
    pub markdown: String,                   // Valid markdown
}

pub struct CommitCategories {
    pub breaking_changes: Vec<Change>,
    pub features: Vec<Change>,
    pub bug_fixes: Vec<Change>,
    pub documentation: Vec<Change>,
}

pub struct Change {
    pub title: String,                      // Commit message title
    pub description: String,                // Full commit message
    pub commit_hash: String,                // Full commit SHA
    pub issue_link: Option<String>,         // Link to issue/PR
}
```

### Binary

Represents a compiled binary artifact.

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

Represents verification results.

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

### ReleaseInfo

Summary of completed release.

```rust
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub binaries: Vec<Binary>,
    pub verification_report: VerificationReport,
}
```

## Error Types

### ReleaseError

All release operations return `Result<T, ReleaseError>`.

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

### Error Handling

All errors implement `std::error::Error` and can be converted to strings:

```rust
match manager.create_release_tag() {
    Ok(tag) => println!("Created tag: {}", tag),
    Err(e) => eprintln!("Error: {}", e),
}
```

## Examples

### Example 1: Complete Release Pipeline

```rust
use std::path::PathBuf;
use automation::infrastructure::release::ReleaseManager;

#[tokio::main]
async fn main() -> Result<()> {
    let manager = ReleaseManager::new(PathBuf::from("."))?;
    
    // Validate repository
    manager.validate_preconditions()?;
    
    // Run complete pipeline
    let info = manager.run_full_pipeline()?;
    
    println!("Release {} completed successfully", info.version);
    println!("Created {} binaries", info.binaries.len());
    
    Ok(())
}
```

### Example 2: Individual Operations

```rust
use std::path::PathBuf;
use automation::infrastructure::release::ReleaseManager;

#[tokio::main]
async fn main() -> Result<()> {
    let manager = ReleaseManager::new(PathBuf::from("."))?;
    
    // Step 1: Create tag
    let tag = manager.create_release_tag()?;
    println!("Created tag: {}", tag);
    
    // Step 2: Generate notes
    let notes = manager.generate_release_notes()?;
    println!("Generated {} features", notes.categories.features.len());
    
    // Step 3: Build binaries
    let binaries = manager.prepare_binaries()?;
    println!("Built {} binaries", binaries.len());
    
    // Step 4: Verify
    let report = manager.verify_artifacts()?;
    println!("Verification: {}", if report.passed { "PASSED" } else { "FAILED" });
    
    Ok(())
}
```

### Example 3: Error Handling

```rust
use std::path::PathBuf;
use automation::infrastructure::release::{ReleaseManager, ReleaseError};

#[tokio::main]
async fn main() {
    let manager = match ReleaseManager::new(PathBuf::from(".")) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to create manager: {}", e);
            return;
        }
    };
    
    match manager.create_release_tag() {
        Ok(tag) => println!("Created tag: {}", tag),
        Err(ReleaseError::TagAlreadyExists(tag)) => {
            eprintln!("Tag {} already exists", tag);
        }
        Err(ReleaseError::VersionMismatch { expected, found }) => {
            eprintln!("Version mismatch: expected {}, found {}", expected, found);
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

## See Also

- [Release Artifacts User Guide](./release-artifacts-user-guide.md)
- [Release Artifacts Troubleshooting](./release-artifacts-troubleshooting.md)
- [Semantic Versioning](https://semver.org/)
- [Conventional Commits](https://www.conventionalcommits.org/)
