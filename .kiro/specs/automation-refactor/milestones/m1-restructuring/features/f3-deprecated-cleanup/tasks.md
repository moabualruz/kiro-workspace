# Tasks: M1.F3 - Deprecated Code Cleanup

## Overview

Feature F3 tasks for identifying and moving deprecated code.

## Exit Criteria

- [ ] All deprecated code identified
- [ ] `deprecated/` directory created
- [ ] Deprecated code moved
- [ ] Imports updated
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes

## Tasks

### F3.1: Identify Deprecated Code (3 hours)

- [ ] Scan for `#[deprecated]` attributes
- [ ] Identify deprecated dependencies
- [ ] Document usage patterns
- [ ] Create inventory of deprecated items

### F3.2: Create Deprecated Directory (2 hours)

- [ ] Create `deprecated/` directory
- [ ] Design subdirectory structure
- [ ] Create DEPRECATION.md guide
- [ ] Document migration paths

### F3.3: Move Deprecated Code (3 hours)

- [ ] Move deprecated modules
- [ ] Move deprecated functions
- [ ] Move deprecated types
- [ ] Update imports and references

### F3.4: Verify and Document (2 hours)

- [ ] Run `cargo build`
- [ ] Run `cargo test --all`
- [ ] Verify no functionality lost
- [ ] Create deprecation report

## Validation Commands

After feature completion, run:

```bash
cargo build
cargo test --all
cargo clippy -- -D warnings
```
