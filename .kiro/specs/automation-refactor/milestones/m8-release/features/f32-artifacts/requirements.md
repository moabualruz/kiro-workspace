# Requirements: M8.F32 - Release Artifacts

## Parent Requirements

- **Milestone**: M8 (Open-Source Release Preparation)
- **Feature**: F32 (Release Artifacts)

## Introduction

Feature F32 focuses on preparing release artifacts for public release.

## Requirements

### Requirement F32-1: Release Tag Creation

**User Story**: As a release engineer, I want release tags created, so that versions are marked.

#### Acceptance Criteria

1. WHEN tags are created THEN versions SHALL be correct
2. WHEN tagging is complete THEN all versions exist
3. WHEN verification runs THEN tags are valid
4. WHEN testing runs THEN tags work correctly

**Priority**: MUST

### Requirement F32-2: Release Notes Generation

**User Story**: As a release engineer, I want release notes generated, so that changes are documented.

#### Acceptance Criteria

1. WHEN notes are generated THEN changes SHALL be listed
2. WHEN generation completes THEN all changes exist
3. WHEN verification runs THEN notes are valid
4. WHEN testing runs THEN notes are complete

**Priority**: MUST

### Requirement F32-3: Binary Preparation

**User Story**: As a release engineer, I want binaries prepared, so that artifacts are ready.

#### Acceptance Criteria

1. WHEN binaries are prepared THEN they SHALL be correct
2. WHEN preparation completes THEN all binaries exist
3. WHEN verification runs THEN binaries are valid
4. WHEN testing runs THEN binaries work correctly

**Priority**: MUST

### Requirement F32-4: Public Tool Verification

**User Story**: As a release engineer, I want public tools verified, so that release is ready.

#### Acceptance Criteria

1. WHEN tools are verified THEN they SHALL work
2. WHEN verification completes THEN all tools are ready
3. WHEN testing runs THEN tools function correctly
4. WHEN report is generated THEN results are documented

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
