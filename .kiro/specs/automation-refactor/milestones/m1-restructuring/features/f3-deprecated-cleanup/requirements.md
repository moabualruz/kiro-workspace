# Requirements: M1.F3 - Deprecated Code Cleanup

## Parent Requirements

- **Milestone**: M1 (Project Restructuring & Test Extraction)
- **Feature**: F3 (Deprecated Code Cleanup)

## Introduction

Feature F3 focuses on identifying and moving deprecated code to a `deprecated/` directory for future removal.

## Requirements

### Requirement F3-1: Deprecated Code Identification

**User Story**: As a maintainer, I want deprecated code identified, so that it can be managed separately.

#### Acceptance Criteria

1. WHEN code is scanned THEN deprecated items SHALL be identified
2. WHEN deprecation markers are reviewed THEN `#[deprecated]` attributes SHALL be found
3. WHEN usage is analyzed THEN deprecated code usage SHALL be documented
4. WHEN dependencies are analyzed THEN deprecated dependencies SHALL be identified

**Priority**: MUST

### Requirement F3-2: Deprecated Directory Structure

**User Story**: As a developer, I want deprecated code organized, so that it's separate from active code.

#### Acceptance Criteria

1. WHEN deprecated structure is created THEN `deprecated/` directory SHALL be created
2. WHEN deprecated code is organized THEN it SHALL mirror original structure
3. WHEN deprecation notices are added THEN they SHALL explain alternatives
4. WHEN documentation is created THEN migration paths SHALL be documented

**Priority**: MUST

### Requirement F3-3: Code Migration

**User Story**: As a refactoring engineer, I want deprecated code moved, so that it's isolated.

#### Acceptance Criteria

1. WHEN deprecated code is moved THEN it SHALL be in `deprecated/` directory
2. WHEN imports are updated THEN they SHALL reference new locations
3. WHEN deprecation warnings are added THEN they SHALL guide users
4. WHEN migration is complete THEN no deprecated code SHALL remain in active code

**Priority**: MUST

## Exit Criteria

- [ ] All deprecated code identified
- [ ] `deprecated/` directory created
- [ ] Deprecated code moved
- [ ] Imports updated
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes
- [ ] Deprecation documentation provided

## Related Context Files

- [rust-code-quality.md](../../../../../../.kiro/steering/rust-code-quality.md)
