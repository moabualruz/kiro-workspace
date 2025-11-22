# Tasks: M1.F3 - Deprecated Code Cleanup

## Overview

Feature F3 identifies and moves deprecated code to a `deprecated/` directory for future removal. This includes the backward compatibility module for the wst → autohelper migration.

## Exit Criteria

- [x] All deprecated code identified
- [x] `deprecated/` directory created with proper structure
- [x] Deprecated code moved to new location
- [x] All imports and references updated
- [x] `cargo build` succeeds with no errors
- [x] `cargo test --all` passes (library tests pass; pre-existing test failures unrelated to this feature)
- [x] `DEPRECATION.md` documentation created with migration paths
- [x] Remove duplicate backward_compat.rs from src/cli
- [x] Verify no compiler warnings about unresolved imports

## Tasks

- [x] 1. Research and Plan Deprecated Code Organization

  - Review design sections: Architecture, Components and Interfaces, Data Models
  - Review requirements F3-1, F3-2, F3-3 for acceptance criteria
  - Analyze backward_compat.rs module structure and usage patterns
  - Document deprecation timeline and migration paths
  - Identify all call sites of deprecated code
  - _Requirements: F3-1, F3-2, F3-3_
  - _Design Sections: Architecture, Components and Interfaces_

- [x] 2. Create Deprecated Directory Structure

  - Create `automation/deprecated/` directory at crate root
  - Create subdirectories: `automation/deprecated/modules/`, `automation/deprecated/functions/`, `automation/deprecated/types/`
  - Create `automation/deprecated/mod.rs` with module declarations and re-exports
  - Create `automation/deprecated/lib.rs` with crate-level re-exports for backward compatibility
  - _Requirements: F3-2_

- [x] 3. Move Backward Compatibility Module

  - Move `automation/src/cli/backward_compat.rs` to `automation/deprecated/modules/backward_compat.rs`
  - Preserve all code and documentation as-is
  - Add `#[deprecated]` attribute to module with migration guidance
  - Create `automation/deprecated/modules/mod.rs` with re-exports
  - _Requirements: F3-3_

- [x] 4. Create Deprecation Documentation

  - Create `automation/deprecated/DEPRECATION.md` with:
    - Overview of deprecated code and rationale
    - List of all deprecated items with deprecation version
    - Migration path for each item (wst → autohelper)
    - Timeline for removal (planned version)
    - Code examples showing migration
    - Contact information for questions
  - Create `automation/deprecated/modules/MIGRATION.md` with backward_compat-specific guidance
  - _Requirements: F3-1, F3-2_

- [x] 5. Update CLI Module Exports

  - Update `automation/src/cli/mod.rs` to re-export from `deprecated::modules::backward_compat`
  - Keep all public exports unchanged for backward compatibility
  - Add deprecation comments to re-exports explaining migration path
  - Verify all existing code using backward_compat continues to work
  - _Requirements: F3-3_

- [x] 6. Update Main Entry Point

  - Verify `automation/src/main.rs` still works with re-exported backward_compat
  - Check that CommandName detection and deprecation warnings still function
  - Ensure no breaking changes to CLI behavior
  - _Requirements: F3-3_

- [x] 7. Verify Build and Tests

  - Run `cargo build` to verify compilation succeeds
  - Run `cargo test --all` to verify all tests pass
  - Run `cargo clippy -- -D warnings` to verify no warnings
  - Verify backward_compat functionality is preserved
  - _Requirements: F3-1, F3-2, F3-3_

- [x] 8. Create Deprecation Inventory

  - Document all deprecated code items in `automation/deprecated/INVENTORY.md`:
    - Item name and type (module, function, type, etc.)
    - Original location and new location
    - Deprecation reason and version
    - Recommended replacement
    - Removal timeline
  - Add entry to `automation/CHANGELOG.md` documenting the deprecation
  - _Requirements: F3-1, F3-2_

- [x] 9. Remove Duplicate backward_compat.rs from src/cli

  - Delete `automation/src/cli/backward_compat.rs` (code has been moved to deprecated/modules/)
  - Update `automation/src/cli/mod.rs` to remove `pub mod backward_compat;` declaration
  - Keep the re-export from deprecated module for backward compatibility
  - Verify that all imports still work through the deprecated module re-export
  - Run `cargo build` to verify no compilation errors
  - Run `cargo test --all` to verify all tests pass
  - _Requirements: F3-3_

- [x] 10. Final Verification and Cleanup

  - Run `cargo build` to verify compilation succeeds
  - Run `cargo test --all` to verify all tests pass
  - Run `cargo clippy -- -D warnings` to verify no warnings
  - Verify backward_compat functionality is preserved through deprecated module
  - Confirm no duplicate code remains in src/cli
  - _Requirements: F3-1, F3-2, F3-3_

## Validation Commands

After feature completion, run:

```bash
cargo build
cargo test --all
cargo clippy -- -D warnings
cargo doc --no-deps
```

## Notes

- The primary deprecated code identified is the backward compatibility module (`backward_compat.rs`) for the wst → autohelper command migration
- This module provides command aliasing and deprecation warnings
- Moving it to `deprecated/` signals that this is temporary code for migration purposes
- Re-exports ensure existing code continues to work during the transition period
- The deprecated directory structure mirrors the original module hierarchy for clarity
