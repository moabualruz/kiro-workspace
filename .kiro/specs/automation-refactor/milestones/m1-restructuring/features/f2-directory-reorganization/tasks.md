# Tasks: M1.F2 - Directory Reorganization

## Overview

Feature F2 tasks for reorganizing the project directory structure.

## Exit Criteria

- [ ] Directory structure reorganized
- [ ] All modules properly organized
- [ ] Source files in correct locations
- [ ] Configuration and resources organized
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes

## Tasks

### F2.1: Plan Directory Structure (5 hours)

- [ ] Analyze current directory structure
- [ ] Design target structure following Rust conventions
- [ ] Identify files to move
- [ ] Plan module reorganization
- [ ] Document migration plan

### F2.2: Reorganize Source Files (10 hours)

- [ ] Create new directory structure
- [ ] Move source files to appropriate locations
- [ ] Update module declarations
- [ ] Update imports and paths
- [ ] Verify compilation

### F2.3: Organize Configuration and Resources (5 hours)

- [ ] Create `config/` directory
- [ ] Move configuration files
- [ ] Create `resources/` directory
- [ ] Move resource files
- [ ] Update file references

### F2.4: Verify and Validate (5 hours)

- [ ] Run `cargo build`
- [ ] Run `cargo test --all`
- [ ] Verify no functionality lost
- [ ] Check import paths
- [ ] Document final structure

## Validation Commands

After feature completion, run:

```bash
cargo build
cargo test --all
cargo clippy -- -D warnings
cargo fmt --check
```
