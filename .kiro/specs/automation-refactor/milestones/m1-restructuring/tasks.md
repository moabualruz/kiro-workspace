# Tasks: Milestone 1 - Project Restructuring

## Overview

Milestone 1 tasks extracted from project tasks.md with M1-specific focus.

## Exit Criteria

- [ ] `cargo check --all-targets` returns exit code 0
- [ ] `cargo build --release` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] All 398 files have test code extracted
- [ ] Binary size reduced by 5-10%
- [ ] Updated directory tree documented
- [ ] Summary of changes provided

## Tasks

### 1.1: Analyze Current Structure (8 hours)

- [ ] **Adheres to**: [filesystem-structure/rust/cli-project-layout.md](../../../../filesystem-structure/rust/cli-project-layout.md)
- [ ] Document current directory structure and module organization
- [ ] Identify binary entry points in `src/main.rs` and potential `src/bin/` candidates
- [ ] Catalog configuration files (TOML, YAML, JSON) for relocation
- [ ] Identify build scripts and automation files
- [ ] Map all module dependencies and import relationships
- [ ] Create restructuring plan with file movement mapping
- [ ] Measure baseline binary size for comparison

### 1.2: Create New Directory Structure (8 hours)

- [ ] **Adheres to**: [filesystem-structure/rust/large-project-layout.md](../../../../filesystem-structure/rust/large-project-layout.md)
- [ ] Create `config/` directory for configuration files
- [ ] Create `scripts/` directory for build and automation scripts
- [ ] Create `legacy/` directory for obsolete code preservation
- [ ] Create `src/bin/` directory if multiple binaries identified
- [ ] Ensure `tests/` directory structure follows [testing/rust/test-organization.md](../../../../testing/rust/test-organization.md)
- [ ] Update `.gitignore` for new directory structure
- [ ] Create directory tree documentation

### 1.3: Extract Test Code from 398 Files (16 hours)

- [ ] **Adheres to**: [automation/TEST_EXTRACTION_SPEC.md](../../../../automation/TEST_EXTRACTION_SPEC.md)
- [ ] Extract `#[cfg(test)]` modules from all 398 files (~27,000+ lines)
- [ ] Create corresponding test files in `tests/` directory
- [ ] Mirror `src/` structure in `tests/` for organization
- [ ] Update test discovery and execution configuration
- [ ] Verify all tests still pass after extraction
- [ ] Measure binary size reduction (target: 5-10%)
- [ ] Document extraction process and any manual fixes required

### 1.4: Move Configuration and Scripts (4 hours)

- [ ] **Adheres to**: [filesystem-structure/rust/cli-project-layout.md](../../../../filesystem-structure/rust/cli-project-layout.md)
- [ ] Move `clippy.toml`, `rust-toolchain.toml` to `config/`
- [ ] Move PowerShell scripts from `legacy-powershell/` to `scripts/legacy/`
- [ ] Move any build scripts to `scripts/build/`
- [ ] Update Cargo.toml to reference new configuration paths
- [ ] Verify configuration files are still loaded correctly

### 1.5: Update Import Paths and Validate (4 hours)

- [ ] **Adheres to**: [rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)
- [ ] Update all `use` statements to reflect new module structure
- [ ] Update `mod` declarations in parent modules
- [ ] Update Cargo.toml workspace and binary configurations
- [ ] Run `cargo check --all-targets` and fix any import errors
- [ ] Run `cargo test --all` and ensure all tests pass
- [ ] Verify no test files remain in `src/` directory
- [ ] Create final directory tree documentation

## Validation Commands

After milestone completion, run:

```bash
cargo check --all-targets
cargo build --release
cargo test --all
```
