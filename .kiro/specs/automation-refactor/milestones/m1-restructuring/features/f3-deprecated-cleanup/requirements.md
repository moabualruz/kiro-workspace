# Requirements: M1.F3 - Deprecated Code Cleanup

## Parent Requirements

- **Milestone**: M1 (Project Restructuring & Test Extraction)
- **Feature**: F3 (Deprecated Code Cleanup)

## Introduction

Feature F3 focuses on identifying and moving deprecated code to a `deprecated/` directory for future removal. This ensures that deprecated code is isolated from active code, making it easier to track what needs to be removed and providing clear migration paths for users.

## Glossary

- **Deprecated Code**: Code marked with `#[deprecated]` attribute or identified as no longer recommended for use
- **Deprecation Marker**: Rust `#[deprecated]` attribute with optional message and since version
- **Active Code**: Code in the main source tree that is actively maintained and used
- **Migration Path**: Documentation explaining how to replace deprecated code with alternatives
- **Deprecated Directory**: Isolated `deprecated/` directory containing all deprecated code

## Requirements

### Requirement F3-1: Deprecated Code Identification

**User Story**: As a maintainer, I want deprecated code identified, so that it can be managed separately.

#### Acceptance Criteria

1. WHEN code is scanned THEN all items marked with `#[deprecated]` attribute SHALL be identified
2. WHEN deprecation markers are reviewed THEN each marker SHALL include a message explaining the alternative
3. WHEN usage is analyzed THEN all call sites of deprecated code SHALL be documented
4. WHEN dependencies are analyzed THEN deprecated crate versions SHALL be identified

**Priority**: MUST

### Requirement F3-2: Deprecated Directory Structure

**User Story**: As a developer, I want deprecated code organized, so that it's separate from active code.

#### Acceptance Criteria

1. WHEN deprecated structure is created THEN a `deprecated/` directory SHALL be created at the crate root
2. WHEN deprecated code is organized THEN the directory structure SHALL mirror the original module hierarchy
3. WHEN deprecation notices are added THEN each deprecated module SHALL include a `lib.rs` with migration guidance
4. WHEN documentation is created THEN a `DEPRECATION.md` file SHALL document all deprecated items and their replacements

**Priority**: MUST

### Requirement F3-3: Code Migration

**User Story**: As a refactoring engineer, I want deprecated code moved, so that it's isolated.

#### Acceptance Criteria

1. WHEN deprecated code is moved THEN all deprecated items SHALL be relocated to the `deprecated/` directory
2. WHEN imports are updated THEN all references SHALL be updated to use `deprecated::` module prefix
3. WHEN deprecation warnings are added THEN each deprecated item SHALL include a `#[deprecated]` attribute with migration guidance
4. WHEN migration is complete THEN no deprecated code SHALL remain in active source files

**Priority**: MUST

## Exit Criteria

- [ ] All deprecated code identified and catalogued
- [ ] `deprecated/` directory structure created
- [ ] All deprecated code moved to new location
- [ ] All imports updated to reference new locations
- [ ] `cargo build` succeeds with no errors
- [ ] `cargo test --all` passes
- [ ] `DEPRECATION.md` documentation provided with migration paths
- [ ] No compiler warnings about unresolved imports

## Related Context Files

- [rust-code-quality.md](../../../../../../.kiro/steering/rust-code-quality.md)
- [Rust Deprecation Best Practices](https://doc.rust-lang.org/reference/attributes/lang.html#the-deprecated-attribute)
