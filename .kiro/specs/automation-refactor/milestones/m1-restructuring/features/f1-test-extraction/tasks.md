# Tasks: M1.F1 - Test Code Extraction

## Overview

Feature F1 tasks for extracting test code from source files.

## Exit Criteria

- [ ] All 27,000+ lines of test code extracted
- [ ] Test directory structure created
- [ ] All tests passing (`cargo test --all` exit code 0)
- [ ] Test count verified and documented

## Tasks

### F1.1: Scan and Identify Test Code (5 hours)

- [ ] Scan all 398 source files for test modules
- [ ] Identify inline tests with `#[cfg(test)]`
- [ ] Classify test types (unit, integration, property-based)
- [ ] Map test dependencies
- [ ] Create inventory of test code

### F1.2: Design Test Directory Structure (5 hours)

- [ ] Create `tests/` directory
- [ ] Design subdirectory hierarchy
- [ ] Plan test file organization
- [ ] Define naming conventions
- [ ] Document structure rationale

### F1.3: Extract and Migrate Test Code (15 hours)

- [ ] Create target directory structure
- [ ] Extract test modules from source files
- [ ] Create standalone test files
- [ ] Update imports and dependencies
- [ ] Verify file organization

### F1.4: Validate and Verify Extraction (5 hours)

- [ ] Run full test suite (`cargo test --all`)
- [ ] Compare test counts before/after
- [ ] Verify test output matches
- [ ] Analyze code coverage
- [ ] Create extraction report

## Validation Commands

After feature completion, run:

```bash
cargo test --all
cargo test --all -- --nocapture
cargo test --all -- --test-threads=1
```
