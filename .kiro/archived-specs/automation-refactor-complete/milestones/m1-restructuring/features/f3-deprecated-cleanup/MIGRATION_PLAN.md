# Migration Plan: F3 - Deprecated Code Cleanup

## Executive Summary

This document outlines the detailed migration plan for moving the `backward_compat` module to the `deprecated/` directory. The plan ensures backward compatibility while clearly signaling deprecation to users.

## Migration Phases

### Phase 1: Directory Structure Creation

**Objective**: Create the `deprecated/` directory structure that mirrors the original module hierarchy.

**Tasks**:
1. Create `automation/deprecated/` directory
2. Create subdirectories:
   - `automation/deprecated/modules/` - For deprecated modules
   - `automation/deprecated/functions/` - For deprecated functions
   - `automation/deprecated/types/` - For deprecated types
   - `automation/deprecated/macros/` - For deprecated macros
3. Create `automation/deprecated/mod.rs` with module declarations
4. Create `automation/deprecated/lib.rs` with re-exports

**Expected Output**:
```
automation/deprecated/
├── lib.rs                    # Central re-export point
├── mod.rs                    # Module declarations
├── DEPRECATION.md            # Master deprecation guide
├── modules/
│   ├── mod.rs               # Module exports
│   └── backward_compat.rs   # Deprecated backward_compat module
├── functions/
│   └── mod.rs               # Function exports (empty for now)
├── types/
│   └── mod.rs               # Type exports (empty for now)
└── macros/
    └── mod.rs               # Macro exports (empty for now)
```

**Verification**:
- [ ] All directories created
- [ ] All mod.rs files created with proper structure
- [ ] lib.rs created with re-exports

---

### Phase 2: Code Migration

**Objective**: Move the `backward_compat` module to the new location while preserving functionality.

**Tasks**:
1. Move `automation/src/cli/backward_compat.rs` to `automation/deprecated/modules/backward_compat.rs`
2. Preserve all code and documentation as-is
3. Add `#[deprecated]` attributes to all public items
4. Create `automation/deprecated/modules/mod.rs` with re-exports

**Code Changes**:

**File**: `automation/deprecated/modules/backward_compat.rs`
```rust
/// Backward compatibility module for wst → AutoHelper migration
///
/// This module provides command aliasing and deprecation warnings to support
/// the transition from the legacy `wst` command to the new `autohelper` command.
///
/// # Deprecation
///
/// This module is deprecated and will be removed in version 2.0.0.
/// Please migrate to using the `autohelper` command directly.
///
/// See [DEPRECATION.md](../DEPRECATION.md) for migration guidance.
use std::env;

/// Represents the command name used to invoke the tool
///
/// # Deprecation
///
/// This enum is deprecated. The `wst` command is no longer supported.
/// Please use the `autohelper` command instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[deprecated(
    since = "1.0.0",
    note = "use `autohelper` command directly instead of `wst`"
)]
pub enum CommandName {
    /// Legacy command name
    Wst,
    /// New command name
    AutoHelper,
}

// ... rest of the code with #[deprecated] attributes added to functions
```

**File**: `automation/deprecated/modules/mod.rs`
```rust
//! Deprecated modules
//!
//! This module contains modules that have been deprecated and will be removed
//! in a future version. See [DEPRECATION.md](../DEPRECATION.md) for migration guidance.

#[deprecated(
    since = "1.0.0",
    note = "use `autohelper` command directly instead of `wst`"
)]
pub mod backward_compat;

pub use backward_compat::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};
```

**Verification**:
- [ ] Code moved successfully
- [ ] All `#[deprecated]` attributes added
- [ ] Module re-exports created
- [ ] No compilation errors

---

### Phase 3: Import Updates

**Objective**: Update all references to use the new module path while maintaining backward compatibility.

**Tasks**:
1. Update `automation/src/cli/mod.rs` to re-export from deprecated module
2. Update `automation/src/main.rs` imports (optional - can keep for now)
3. Update test imports in `automation/tests/cli/backward_compat.rs`

**Code Changes**:

**File**: `automation/src/cli/mod.rs`
```rust
pub mod backward_compat; // Re-exported from deprecated module for backward compatibility

// ... other modules ...

pub use backward_compat::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};
```

**Updated to**:
```rust
// DEPRECATED: This module is re-exported from the deprecated module for backward compatibility.
// Please migrate to using the `autohelper` command directly.
// See deprecated/DEPRECATION.md for migration guidance.
pub use crate::deprecated::modules::backward_compat;

pub use backward_compat::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};
```

**File**: `automation/src/main.rs` (imports remain the same for now)
```rust
use cli::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};
```

**File**: `automation/tests/cli/backward_compat.rs`
```rust
// Update imports to use new path
use workspace_tools::cli::deprecated::modules::backward_compat::{CommandName, DeprecationConfig};
```

**Verification**:
- [ ] All imports updated
- [ ] Code compiles without errors
- [ ] Backward compatibility maintained
- [ ] Tests pass

---

### Phase 4: Documentation Creation

**Objective**: Create comprehensive migration documentation.

**Tasks**:
1. Create `automation/deprecated/DEPRECATION.md` with master deprecation guide
2. Create `automation/deprecated/modules/MIGRATION.md` with backward_compat-specific guidance
3. Update `automation/CHANGELOG.md` with deprecation notice

**File**: `automation/deprecated/DEPRECATION.md`
```markdown
# Deprecation Guide

This document provides guidance on deprecated code in the automation crate.

## Overview

The following code has been deprecated and will be removed in a future version:

- `backward_compat` module - Provides command aliasing for wst → autohelper migration

## Deprecation Timeline

- **v1.0.0**: Deprecation announced, code moved to `deprecated/` directory
- **v1.1.0**: Require `--allow-deprecated` flag for legacy commands
- **v2.0.0**: Remove deprecated code entirely (breaking change)

## Migration Paths

### CommandName Enum

**Deprecated**: `CommandName::detect()`, `CommandName::is_legacy()`

**Replacement**: Remove entirely; assume `autohelper` command

**Before**:
```rust
let command_name = CommandName::detect();
if command_name.is_legacy() {
    show_deprecation_warning(&config);
}
```

**After**:
```rust
// Remove this logic entirely
```

### show_deprecation_warning() Function

**Deprecated**: `show_deprecation_warning()`

**Replacement**: Remove entirely

**Before**:
```rust
show_deprecation_warning(&deprecation_config);
```

**After**:
```rust
// Remove this call
```

### check_legacy_flag_requirement() Function

**Deprecated**: `check_legacy_flag_requirement()`

**Replacement**: Remove entirely

**Before**:
```rust
check_legacy_flag_requirement(&deprecation_config)?;
```

**After**:
```rust
// Remove this call
```

## Questions?

For questions about migration, please refer to the specific migration guides:
- [backward_compat Migration Guide](./modules/MIGRATION.md)
```

**File**: `automation/deprecated/modules/MIGRATION.md`
```markdown
# Migration Guide: backward_compat Module

## Overview

The `backward_compat` module provided command aliasing for the transition from `wst` to `autohelper`.
This module is now deprecated and will be removed in version 2.0.0.

## What Changed

The `wst` command is no longer supported. All functionality has been moved to the `autohelper` command.

## Migration Steps

### Step 1: Update Command Invocations

Replace all `wst` commands with `autohelper`:

```bash
# Before
wst build --project my-project

# After
autohelper build --project my-project
```

### Step 2: Update Scripts

Update any scripts that use the `wst` command:

```bash
# Before
#!/bin/bash
wst build --project my-project

# After
#!/bin/bash
autohelper build --project my-project
```

### Step 3: Update CI/CD Configuration

Update GitHub Actions, GitLab CI, or other CI/CD systems:

```yaml
# Before
- run: wst build --project my-project

# After
- run: autohelper build --project my-project
```

### Step 4: Update Documentation

Update README files and documentation to reference `autohelper` instead of `wst`.

## Deprecation Timeline

- **v1.0.0**: Deprecation announced
- **v1.1.0**: Require `--allow-deprecated` flag
- **v2.0.0**: Remove entirely

## Questions?

If you have questions about migration, please open an issue or contact the maintainers.
```

**Verification**:
- [ ] DEPRECATION.md created with comprehensive guide
- [ ] MIGRATION.md created with specific guidance
- [ ] CHANGELOG.md updated with deprecation notice

---

### Phase 5: Verification and Testing

**Objective**: Verify that the migration is complete and correct.

**Tasks**:
1. Run `cargo build` to verify compilation
2. Run `cargo test --all` to verify tests pass
3. Run `cargo clippy -- -D warnings` to verify no warnings
4. Verify backward_compat functionality is preserved
5. Verify deprecation warnings are shown

**Commands**:
```bash
# Build
cargo build

# Test
cargo test --all

# Clippy
cargo clippy -- -D warnings

# Check for deprecation warnings
cargo build --all-targets 2>&1 | grep -i deprecated
```

**Expected Results**:
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes
- [ ] `cargo clippy` shows no warnings
- [ ] Deprecation warnings are shown for deprecated items
- [ ] Backward compatibility maintained

---

## Detailed Implementation Steps

### Step 1: Create Directory Structure

```bash
mkdir -p automation/deprecated/modules
mkdir -p automation/deprecated/functions
mkdir -p automation/deprecated/types
mkdir -p automation/deprecated/macros
```

### Step 2: Create Module Files

**File**: `automation/deprecated/mod.rs`
```rust
//! Deprecated code
//!
//! This module contains code that has been deprecated and will be removed
//! in a future version. See [DEPRECATION.md](./DEPRECATION.md) for migration guidance.

pub mod modules;
pub mod functions;
pub mod types;
pub mod macros;

// Re-export commonly used items
pub use modules::backward_compat;
```

**File**: `automation/deprecated/lib.rs`
```rust
//! Deprecated code re-exports
//!
//! This module provides re-exports of deprecated code for backward compatibility.
//! See [DEPRECATION.md](./DEPRECATION.md) for migration guidance.

pub use crate::deprecated::*;
```

### Step 3: Move Code

```bash
mv automation/src/cli/backward_compat.rs automation/deprecated/modules/backward_compat.rs
```

### Step 4: Update Imports

Update `automation/src/cli/mod.rs` to re-export from deprecated module.

### Step 5: Run Tests

```bash
cargo test --all
```

### Step 6: Create Documentation

Create DEPRECATION.md and MIGRATION.md files.

---

## Rollback Plan

If issues arise during migration, follow these steps to rollback:

1. **Restore Original File**:
   ```bash
   git checkout automation/src/cli/backward_compat.rs
   ```

2. **Remove Deprecated Directory**:
   ```bash
   rm -rf automation/deprecated
   ```

3. **Revert Import Changes**:
   ```bash
   git checkout automation/src/cli/mod.rs
   ```

4. **Verify Build**:
   ```bash
   cargo build
   cargo test --all
   ```

---

## Success Criteria

- [x] All deprecated code identified
- [ ] Directory structure created
- [ ] Code moved to new location
- [ ] Imports updated
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes
- [ ] `cargo clippy` shows no warnings
- [ ] Documentation created
- [ ] Backward compatibility verified
- [ ] Deprecation warnings shown

---

## Timeline

| Phase | Duration | Start | End |
|-------|----------|-------|-----|
| Directory Structure | 1 day | Day 1 | Day 1 |
| Code Migration | 1 day | Day 2 | Day 2 |
| Import Updates | 1 day | Day 3 | Day 3 |
| Documentation | 1 day | Day 4 | Day 4 |
| Verification | 1 day | Day 5 | Day 5 |
| **Total** | **5 days** | | |

---

## References

- **Requirements**: `.kiro/specs/automation-refactor/milestones/m1-restructuring/features/f3-deprecated-cleanup/requirements.md`
- **Design**: `.kiro/specs/automation-refactor/milestones/m1-restructuring/features/f3-deprecated-cleanup/design.md`
- **Deprecation Inventory**: `DEPRECATION_INVENTORY.md`
- **Research Summary**: `RESEARCH_SUMMARY.md`
