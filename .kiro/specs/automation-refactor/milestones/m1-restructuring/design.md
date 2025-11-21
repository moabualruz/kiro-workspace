# Design: Milestone 1 - Project Restructuring

## Parent Design

- **Project Design**: [design.md](../../design.md) - Milestone 1 section
- **Milestone**: M1 (Project Restructuring)

## Overview

Milestone 1 focuses on reorganizing the automation project filesystem and extracting embedded test code without modifying production logic. This is the foundation for all subsequent milestones.

## Architecture

### Current State

```
src/
├── main.rs (with embedded tests)
├── lib.rs (with embedded tests)
├── module1.rs (with embedded tests)
└── ... (398 files with embedded tests)
```

### Target State

```
src/
├── main.rs (production only)
├── lib.rs (production only)
├── module1.rs (production only)
└── ... (398 files, production only)

config/
├── clippy.toml
├── rust-toolchain.toml
└── ...

scripts/
├── build/
└── legacy/

legacy/
└── (obsolete code preserved)

tests/
├── module1_tests.rs
├── module2_tests.rs
└── ... (mirroring src/ structure)
```

## Components

### 1. Filesystem Reorganization

- Move binaries to `src/bin/`
- Move configuration to `config/`
- Move scripts to `scripts/`
- Move obsolete code to `legacy/`

### 2. Test Code Extraction

- Extract `#[cfg(test)]` modules from 398 files
- Create corresponding test files in `tests/`
- Mirror `src/` structure in `tests/`
- Update test discovery

### 3. Import Path Updates

- Update all `use` statements
- Update `mod` declarations
- Update Cargo.toml
- Verify compilation

## Data Models

### File Movement Mapping

```rust
struct FileMovement {
    source_path: String,
    target_path: String,
    file_type: FileType,  // Binary, Config, Script, Test, Legacy
    test_lines: usize,
    production_lines: usize,
}

enum FileType {
    Binary,
    Configuration,
    BuildScript,
    ObsoleteCode,
    TestCode,
}
```

### Test Extraction Metadata

```rust
struct TestExtraction {
    source_file: String,
    test_file: String,
    test_modules: Vec<String>,
    test_lines_extracted: usize,
    binary_size_reduction: f32,  // percentage
}
```

## Error Handling

### Extraction Errors

- **Missing test modules**: Log and continue
- **Import resolution failures**: Fix and retry
- **Compilation errors**: Collect and report
- **Test failures**: Investigate and fix

### Validation Errors

- **Broken imports**: Fix before proceeding
- **Missing files**: Verify structure
- **Compilation failures**: Resolve all
- **Test failures**: Ensure all pass

## Testing Strategy

### Unit Tests

- Test file movement logic
- Test import path updates
- Test test extraction

### Integration Tests

- Verify compilation after restructuring
- Verify all tests pass
- Verify binary size reduction

### Validation

- `cargo check --all-targets` returns 0
- `cargo build --release` returns 0
- `cargo test --all` returns 0
- Binary size reduced 5-10%

## Exit Criteria

- [ ] `cargo check --all-targets` returns exit code 0
- [ ] `cargo build --release` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] All 398 files have test code extracted
- [ ] Binary size reduced by 5-10%
- [ ] Updated directory tree documented
- [ ] Summary of changes provided

## Related Context Files

- [automation/TEST_EXTRACTION_SPEC.md](../../../../automation/TEST_EXTRACTION_SPEC.md)
- [filesystem-structure/rust/cli-project-layout.md](../../../../filesystem-structure/rust/cli-project-layout.md)
- [testing/rust/test-organization.md](../../../../testing/rust/test-organization.md)
