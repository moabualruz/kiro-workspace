# Requirements: Milestone 1 - Project Restructuring

## Parent Requirements

- **Project Requirement**: P-1.1 (Project Restructuring)
- **Milestone**: M1 (Project Restructuring)

## Introduction

Milestone 1 focuses on reorganizing the automation project filesystem and extracting embedded test code without modifying production logic. This is the foundation for all subsequent milestones.

## Requirements

### Requirement M1-1: Filesystem Reorganization

**User Story**: As a developer, I want the project organized according to Rust filesystem conventions, so that the codebase is easier to navigate.

#### Acceptance Criteria

1. WHEN the project is restructured THEN the directory layout SHALL follow [filesystem-structure/rust/cli-project-layout.md](../../../../filesystem-structure/rust/cli-project-layout.md)
2. WHEN binaries are identified THEN they SHALL be moved to `src/bin/` directory
3. WHEN configuration files are present THEN they SHALL be relocated to `config/` directory
4. WHEN build scripts exist THEN they SHALL be moved to `scripts/` directory
5. WHEN obsolete code is identified THEN it SHALL be preserved in `legacy/` directory without deletion
6. WHEN directory tree is complete THEN an updated directory tree SHALL be documented

**Priority**: MUST

**Related Context Files**:

- [filesystem-structure/rust/cli-project-layout.md](../../../../filesystem-structure/rust/cli-project-layout.md)
- [filesystem-structure/rust/large-project-layout.md](../../../../filesystem-structure/rust/large-project-layout.md)

---

### Requirement M1-2: Test Code Extraction

**User Story**: As a maintainer, I want embedded test code extracted from production files, so that the codebase is cleaner and binary size is reduced.

#### Acceptance Criteria

1. WHEN embedded test code is identified THEN all `#[cfg(test)]` modules SHALL be extracted from production files
2. WHEN test code is extracted THEN test files SHALL be created in `tests/` directory mirroring `src/` structure
3. WHEN test extraction is complete THEN approximately 27,000+ lines of test code SHALL be moved from 398 files
4. WHEN all tests are executed THEN `cargo test --all` SHALL return exit code 0 with no test modifications
5. WHEN binary size is measured THEN binary size SHALL be reduced by 5-10% due to test code extraction

**Priority**: MUST

**Related Context Files**:

- [automation/TEST_EXTRACTION_SPEC.md](../../../../automation/TEST_EXTRACTION_SPEC.md)
- [automation/TEST_EXTRACTION_ANALYSIS.md](../../../../automation/TEST_EXTRACTION_ANALYSIS.md)
- [testing/rust/test-organization.md](../../../../testing/rust/test-organization.md)

---

### Requirement M1-3: Import Path Updates

**User Story**: As a developer, I want all import paths updated after restructuring, so that the project compiles without errors.

#### Acceptance Criteria

1. WHEN files are relocated THEN all `use` statements SHALL be updated to reflect new module structure
2. WHEN modules are moved THEN `mod` declarations SHALL be updated in parent modules
3. WHEN Cargo.toml is updated THEN workspace and binary configurations SHALL reference correct paths
4. WHEN all imports are updated THEN `cargo check --all-targets` SHALL return exit code 0
5. WHEN all imports are updated THEN `cargo build --release` SHALL return exit code 0

**Priority**: MUST

**Related Context Files**:

- [rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)
- [style-guides/rust.md](../../../../style-guides/rust.md)

---

## Exit Criteria

- [ ] `cargo check --all-targets` returns exit code 0
- [ ] `cargo build --release` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] All 398 files have test code extracted
- [ ] Binary size reduced by 5-10%
- [ ] Updated directory tree documented
- [ ] Summary of changes provided

## Success Metrics

| Metric | Target | Verification |
|--------|--------|--------------|
| Files restructured | 100% | Directory tree matches guidelines |
| Test code extracted | 27,000+ lines | Test files created in `tests/` |
| Binary size reduction | 5-10% | Measured before/after |
| Compilation success | 100% | `cargo check` returns 0 |
| Test pass rate | 100% | `cargo test --all` returns 0 |
| Import correctness | 100% | No broken imports |

## Dependencies

**Upstream**: None (M1 is first milestone)

**Downstream**:

- M2 (Code Modernization) - depends on M1 completion
- All subsequent milestones - depend on M1 completion

## Related Documentation

- [automation/TEST_EXTRACTION_SPEC.md](../../../../automation/TEST_EXTRACTION_SPEC.md)
- [automation/TEST_EXTRACTION_ANALYSIS.md](../../../../automation/TEST_EXTRACTION_ANALYSIS.md)
- [automation/TEST_REORGANIZATION_PLAN.md](../../../../automation/TEST_REORGANIZATION_PLAN.md)
- [filesystem-structure/rust/](../../../../filesystem-structure/rust/)
- [testing/rust/test-organization.md](../../../../testing/rust/test-organization.md)
