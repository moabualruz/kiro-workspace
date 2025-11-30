# Requirements: M9.F32 - Release Artifacts

## Parent Requirements

- **Milestone**: M9 (Open-Source Release Preparation)
- **Feature**: F32 (Release Artifacts)

## Introduction

Feature F32 focuses on preparing release artifacts for public release. This includes creating semantic version tags, generating comprehensive release notes documenting all changes, building platform-specific binaries, and verifying that all public tools function correctly before publication.

## Glossary

- **Release Tag**: A Git tag following semantic versioning (vX.Y.Z) that marks a specific commit as a release
- **Release Notes**: Documentation listing all changes, features, bug fixes, and breaking changes for a release
- **Binary**: Compiled executable artifact for a specific platform (Linux, macOS, Windows)
- **Artifact**: Any deliverable produced for a release (tags, notes, binaries, checksums)
- **Verification**: Process of validating that artifacts meet quality and functional requirements

## Requirements

### Requirement F32-1: Release Tag Creation

**User Story**: As a release engineer, I want release tags created automatically, so that versions are marked consistently and can be referenced for releases.

#### Acceptance Criteria

1. WHEN a release is initiated THEN the system SHALL create a Git tag following semantic versioning format (vX.Y.Z)
2. WHEN a tag is created THEN the system SHALL verify the tag points to the correct commit
3. WHEN a tag is created THEN the system SHALL verify the tag name matches the version in Cargo.toml
4. WHEN tag creation completes THEN the system SHALL push the tag to the remote repository

**Priority**: MUST

### Requirement F32-2: Release Notes Generation

**User Story**: As a release engineer, I want release notes generated automatically from commit history, so that changes are documented comprehensively without manual effort.

#### Acceptance Criteria

1. WHEN release notes are generated THEN the system SHALL extract all commits between the previous tag and current tag
2. WHEN release notes are generated THEN the system SHALL categorize commits by type (features, bug fixes, breaking changes, documentation)
3. WHEN release notes are generated THEN the system SHALL include a summary of all changes with links to related issues
4. WHEN release notes are generated THEN the system SHALL format output as markdown and save to RELEASE_NOTES.md

**Priority**: MUST

### Requirement F32-3: Binary Preparation

**User Story**: As a release engineer, I want platform-specific binaries built and packaged, so that users can download ready-to-use executables.

#### Acceptance Criteria

1. WHEN binaries are prepared THEN the system SHALL build release binaries for Linux (x86_64), macOS (x86_64 and ARM64), and Windows (x86_64)
2. WHEN binaries are built THEN the system SHALL strip debug symbols and optimize for size
3. WHEN binaries are built THEN the system SHALL generate SHA256 checksums for each binary
4. WHEN binaries are prepared THEN the system SHALL package each binary with its checksum and platform information

**Priority**: MUST

### Requirement F32-4: Public Tool Verification

**User Story**: As a release engineer, I want all public tools verified before release, so that users receive a high-quality, tested product.

#### Acceptance Criteria

1. WHEN verification runs THEN the system SHALL execute the compiled binary with `--version` and verify output matches the release version
2. WHEN verification runs THEN the system SHALL execute the compiled binary with `--help` and verify help text is displayed
3. WHEN verification runs THEN the system SHALL run the full test suite and verify all tests pass
4. WHEN verification completes THEN the system SHALL generate a verification report documenting all checks performed and their results

**Priority**: SHOULD

## Exit Criteria

- [ ] Release tags created
- [ ] Release notes generated
- [ ] Binaries prepared
- [ ] Public tools verified
- [ ] All artifacts ready
- [ ] All verification complete
- [ ] Release ready for publication

## Related Context Files

- [.kiro/steering/command-logging.md](.kiro/steering/command-logging.md)
