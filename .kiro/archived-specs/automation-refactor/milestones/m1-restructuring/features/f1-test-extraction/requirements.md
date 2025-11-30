# Requirements: M1.F1 - Test Code Extraction

## Parent Requirements

- **Milestone**: M1 (Project Restructuring & Test Extraction)
- **Feature**: F1 (Test Code Extraction)

## Introduction

Feature F1 focuses on extracting 27,000+ lines of test code from 398 source files into a proper test directory structure.

## Requirements

### Requirement F1-1: Test File Identification

**User Story**: As a refactoring engineer, I want all test code identified, so that extraction can be planned systematically.

#### Acceptance Criteria

1. WHEN source files are scanned THEN all test modules SHALL be identified
2. WHEN test code is analyzed THEN inline tests SHALL be catalogued
3. WHEN test patterns are reviewed THEN test types SHALL be classified
4. WHEN dependencies are analyzed THEN test-only dependencies SHALL be identified

**Priority**: MUST

### Requirement F1-2: Test Directory Structure

**User Story**: As a maintainer, I want organized test directories, so that tests are easy to locate and maintain.

#### Acceptance Criteria

1. WHEN test structure is designed THEN `tests/` directory SHALL be created
2. WHEN test organization is planned THEN subdirectories SHALL mirror source structure
3. WHEN test files are organized THEN naming conventions SHALL be applied
4. WHEN integration tests are organized THEN they SHALL be in `tests/integration/`

**Priority**: MUST

### Requirement F1-3: Test Code Migration

**User Story**: As a developer, I want test code moved to proper locations, so that source files are clean.

#### Acceptance Criteria

1. WHEN tests are extracted THEN they SHALL be moved to `tests/` directory
2. WHEN inline tests are extracted THEN they SHALL become separate files
3. WHEN test modules are moved THEN imports SHALL be updated
4. WHEN test code is migrated THEN no tests SHALL be lost

**Priority**: MUST

### Requirement F1-4: Validation and Verification

**User Story**: As a QA engineer, I want extracted tests verified, so that no functionality is lost.

#### Acceptance Criteria

1. WHEN tests are extracted THEN `cargo test --all` SHALL pass
2. WHEN test count is verified THEN all tests SHALL be accounted for
3. WHEN test output is compared THEN results SHALL match original
4. WHEN coverage is analyzed THEN coverage SHALL not decrease

**Priority**: MUST

## Exit Criteria

- [ ] All 27,000+ lines of test code extracted
- [ ] Test directory structure created
- [ ] All tests passing (`cargo test --all` exit code 0)
- [ ] Test count verified and documented
- [ ] No functionality lost
- [ ] Extraction report provided

## Related Context Files

- [testing-strategies.md](../../../../../../.kiro/steering/testing-strategies.md)
- [testing/rust/](../../../../../../testing/rust/)
