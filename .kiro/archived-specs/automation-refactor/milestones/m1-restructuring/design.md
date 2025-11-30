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

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Directory Structure Compliance
*For any* restructured project, the directory layout SHALL match the structure defined in the Rust CLI project layout guidelines.
**Validates: Requirements M1-1.1**

### Property 2: Binary File Relocation
*For any* binary source file, after restructuring, it SHALL be located in `src/bin/` directory with corresponding module declarations updated in parent modules.
**Validates: Requirements M1-1.2**

### Property 3: Configuration File Relocation
*For any* configuration file, after restructuring, it SHALL be located in `config/` directory and all references in source code SHALL be updated to reflect the new location.
**Validates: Requirements M1-1.3**

### Property 4: Build Script Relocation
*For any* build script, after restructuring, it SHALL be located in `scripts/` directory and Cargo.toml build configuration SHALL reference the new location.
**Validates: Requirements M1-1.4**

### Property 5: Obsolete Code Preservation
*For any* obsolete code file, after moving to `legacy/` directory, the file content SHALL remain unchanged and unmodified.
**Validates: Requirements M1-1.5**

### Property 6: Test Code Extraction Completeness
*For any* production source file, after test extraction, no `#[cfg(test)]` modules SHALL remain in the file.
**Validates: Requirements M1-2.1**

### Property 7: Test Directory Structure Mirroring
*For any* extracted test file, the path in `tests/` directory SHALL mirror the corresponding source file path in `src/` directory.
**Validates: Requirements M1-2.2**

### Property 8: Test Execution Success
*For any* restructured project, executing `cargo test --all` SHALL return exit code 0 with all tests passing.
**Validates: Requirements M1-2.4**

### Property 9: Import Path Correctness
*For any* relocated file, all `use` statements SHALL be updated to reflect the new module structure and resolve correctly.
**Validates: Requirements M1-3.1**

### Property 10: Module Declaration Updates
*For any* moved module, the `mod` declaration in parent modules SHALL be updated to reference the new location.
**Validates: Requirements M1-3.2**

### Property 11: Cargo Configuration Correctness
*For any* restructured project, all workspace and binary configurations in Cargo.toml SHALL reference correct paths.
**Validates: Requirements M1-3.3**

### Property 12: Compilation Success (Check)
*For any* restructured project, executing `cargo check --all-targets` SHALL return exit code 0.
**Validates: Requirements M1-3.4**

### Property 13: Build Success (Release)
*For any* restructured project, executing `cargo build --release` SHALL return exit code 0.
**Validates: Requirements M1-3.5**

## Testing Strategy

### Unit Tests

- Test file movement logic for each file type
- Test import path update algorithms
- Test test extraction and module reorganization
- Test Cargo.toml configuration updates

### Integration Tests

- Verify compilation after restructuring with `cargo check --all-targets`
- Verify all tests pass with `cargo test --all`
- Verify binary size reduction (5-10% target)
- Verify directory structure matches guidelines

### Property-Based Tests

- Property 1: Directory structure compliance across all projects
- Property 2-5: File relocation correctness for all file types
- Property 6-7: Test extraction completeness and structure mirroring
- Property 8: Test execution success
- Property 9-11: Import and configuration correctness
- Property 12-13: Compilation and build success

### Validation

- `cargo check --all-targets` returns 0
- `cargo build --release` returns 0
- `cargo test --all` returns 0
- Binary size reduced by 5-10%
- Directory structure documented in `automation/DIRECTORY_STRUCTURE.md`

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
