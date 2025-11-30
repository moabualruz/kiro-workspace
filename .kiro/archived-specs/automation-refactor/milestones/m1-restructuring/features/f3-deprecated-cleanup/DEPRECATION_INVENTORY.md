# Deprecation Inventory: F3 - Deprecated Code Cleanup

## Overview

This document provides a comprehensive inventory of all deprecated code identified in the automation crate, including their locations, usage patterns, and migration paths.

## Deprecated Items Summary

| Item | Type | Location | Call Sites | Status |
|------|------|----------|-----------|--------|
| backward_compat module | Module | `src/cli/backward_compat.rs` | 2 | Active |
| CommandName enum | Type | `src/cli/backward_compat.rs` | 2 | Active |
| DeprecationConfig struct | Type | `src/cli/backward_compat.rs` | 1 | Active |
| show_deprecation_warning() | Function | `src/cli/backward_compat.rs` | 1 | Active |
| check_legacy_flag_requirement() | Function | `src/cli/backward_compat.rs` | 1 | Active |

## Detailed Deprecation Items

### 1. backward_compat Module

**Item Name**: `backward_compat`
**Type**: Module
**Original Location**: `automation/src/cli/backward_compat.rs`
**New Location**: `automation/deprecated/modules/backward_compat.rs`
**Deprecation Reason**: Temporary module for wst → autohelper command migration
**Deprecation Version**: 1.0.0
**Planned Removal Version**: 2.0.0
**Removal Timeline**: 6 months after deprecation announcement

**Current Usage**:
- Declared in `src/cli/mod.rs` line 1
- Re-exported in `src/cli/mod.rs` lines 29-32
- Used in `src/main.rs` line 18

**Migration Path**:
1. Update imports from `cli::backward_compat::*` to `cli::deprecated::backward_compat::*`
2. Replace `wst` command invocations with `autohelper`
3. Remove `--allow-deprecated` flag usage if present

**Recommended Replacement**: Use `autohelper` command directly

**Code Example**:
```bash
# Before (deprecated)
wst build --project my-project

# After (recommended)
autohelper build --project my-project
```

---

### 2. CommandName Enum

**Item Name**: `CommandName`
**Type**: Enum
**Original Location**: `automation/src/cli/backward_compat.rs` (lines 8-40)
**New Location**: `automation/deprecated/modules/backward_compat.rs`
**Deprecation Reason**: Used only for legacy command detection
**Deprecation Version**: 1.0.0
**Planned Removal Version**: 2.0.0

**Variants**:
- `Wst` - Legacy command name
- `AutoHelper` - New command name

**Current Usage**:
- `CommandName::detect()` in `src/main.rs` line 586
- `command_name.is_legacy()` in `src/main.rs` line 591

**Migration Path**:
1. Remove `CommandName::detect()` call
2. Assume `autohelper` command name
3. Remove legacy command detection logic

**Recommended Replacement**: Remove entirely; assume autohelper command

**Code Example**:
```rust
// Before (deprecated)
let command_name = CommandName::detect();
if command_name.is_legacy() {
    show_deprecation_warning(&deprecation_config);
}

// After (recommended)
// Remove this logic entirely
```

---

### 3. DeprecationConfig Struct

**Item Name**: `DeprecationConfig`
**Type**: Struct
**Original Location**: `automation/src/cli/backward_compat.rs` (lines 42-60)
**New Location**: `automation/deprecated/modules/backward_compat.rs`
**Deprecation Reason**: Configuration for deprecated wst command
**Deprecation Version**: 1.0.0
**Planned Removal Version**: 2.0.0

**Fields**:
- `show_warnings: bool` - Whether to show deprecation warnings
- `require_flag: bool` - Whether to require explicit flag for legacy commands
- `migration_url: String` - Migration guide URL

**Current Usage**:
- `DeprecationConfig::default()` in `src/main.rs` line 588

**Migration Path**:
1. Remove `DeprecationConfig` instantiation
2. Remove deprecation warning logic
3. Remove flag requirement checks

**Recommended Replacement**: Remove entirely

**Code Example**:
```rust
// Before (deprecated)
let deprecation_config = DeprecationConfig::default();

// After (recommended)
// Remove this line entirely
```

---

### 4. show_deprecation_warning() Function

**Item Name**: `show_deprecation_warning`
**Type**: Function
**Original Location**: `automation/src/cli/backward_compat.rs` (lines 62-72)
**New Location**: `automation/deprecated/modules/backward_compat.rs`
**Deprecation Reason**: Shows warnings for deprecated wst command
**Deprecation Version**: 1.0.0
**Planned Removal Version**: 2.0.0

**Signature**:
```rust
pub fn show_deprecation_warning(config: &DeprecationConfig)
```

**Current Usage**:
- Called in `src/main.rs` line 591

**Migration Path**:
1. Remove function call
2. Remove deprecation warning output
3. Assume users have migrated to autohelper

**Recommended Replacement**: Remove entirely

**Code Example**:
```rust
// Before (deprecated)
if command_name.is_legacy() {
    show_deprecation_warning(&deprecation_config);
}

// After (recommended)
// Remove this block entirely
```

---

### 5. check_legacy_flag_requirement() Function

**Item Name**: `check_legacy_flag_requirement`
**Type**: Function
**Original Location**: `automation/src/cli/backward_compat.rs` (lines 74-88)
**New Location**: `automation/deprecated/modules/backward_compat.rs`
**Deprecation Reason**: Enforces flag requirement for deprecated wst command
**Deprecation Version**: 1.0.0
**Planned Removal Version**: 2.0.0

**Signature**:
```rust
pub fn check_legacy_flag_requirement(config: &DeprecationConfig) -> Result<(), String>
```

**Current Usage**:
- Called in `src/main.rs` line 592

**Migration Path**:
1. Remove function call
2. Remove flag requirement checks
3. Assume users have migrated to autohelper

**Recommended Replacement**: Remove entirely

**Code Example**:
```rust
// Before (deprecated)
check_legacy_flag_requirement(&deprecation_config)
    .map_err(|e| anyhow::anyhow!(e))?;

// After (recommended)
// Remove this line entirely
```

---

## Call Sites Analysis

### Call Site 1: automation/src/cli/mod.rs

**Type**: Module Declaration and Re-export
**Lines**: 1, 29-32

**Current Code**:
```rust
pub mod backward_compat;
// ...
pub use backward_compat::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};
```

**Migration Action**:
1. Keep module declaration during deprecation period
2. Update to re-export from `deprecated::modules::backward_compat`
3. Add deprecation comments explaining migration path

**Updated Code**:
```rust
pub mod backward_compat; // Re-exported from deprecated module for backward compatibility

// ...

// DEPRECATED: Use autohelper command directly instead of wst
// Migration: Replace wst command with autohelper
pub use backward_compat::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};
```

---

### Call Site 2: automation/src/main.rs

**Type**: Function Usage
**Lines**: 18, 586-594

**Current Code**:
```rust
use cli::{
    check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
};

// ...

async fn main() -> Result<()> {
    // Detect command name and handle backward compatibility
    let command_name = CommandName::detect();

    let deprecation_config = DeprecationConfig::default();

    // Show deprecation warning if using legacy command
    if command_name.is_legacy() {
        show_deprecation_warning(&deprecation_config);
        check_legacy_flag_requirement(&deprecation_config).map_err(|e| anyhow::anyhow!(e))?;
    }
    // ...
}
```

**Migration Action**:
1. Remove imports of deprecated items
2. Remove command name detection logic
3. Remove deprecation warning logic
4. Remove flag requirement checks

**Updated Code**:
```rust
// Remove deprecated imports
// use cli::{
//     check_legacy_flag_requirement, show_deprecation_warning, CommandName, DeprecationConfig,
// };

// ...

async fn main() -> Result<()> {
    // Removed: Legacy command detection and deprecation warnings
    // Users should use 'autohelper' command directly
    
    // ... rest of main function
}
```

---

## Test Coverage Analysis

### Test File: automation/tests/cli/backward_compat.rs

**Current Tests**:
1. `test_command_name_detection()` - Tests CommandName enum
2. `test_deprecation_config_default()` - Tests DeprecationConfig defaults

**Migration Action**:
1. Move test file to `automation/tests/deprecated/backward_compat.rs`
2. Keep tests for backward compatibility verification
3. Add tests to verify deprecation attributes

**New Test Location**: `automation/tests/deprecated/backward_compat.rs`

---

## Deprecation Timeline

### Phase 1: Announcement (v1.0.0 - Current)
- **Action**: Announce deprecation of wst command
- **Timeline**: Immediate
- **User Impact**: Minimal (warnings only)

### Phase 2: Deprecation Period (v1.0.0 - v1.1.0)
- **Duration**: 6 months
- **Action**: 
  - Code moved to `deprecated/` directory
  - `#[deprecated]` attributes added
  - Compiler warnings shown to users
  - Migration guides provided
- **User Impact**: Warnings encourage migration

### Phase 3: Enforcement (v1.1.0 - v2.0.0)
- **Duration**: 3 months
- **Action**:
  - Require `--allow-deprecated` flag for wst command
  - Provide clear migration instructions
  - Prepare for removal
- **User Impact**: Users must explicitly opt-in to use deprecated code

### Phase 4: Removal (v2.0.0)
- **Action**: Remove deprecated code entirely
- **Breaking Change**: Yes (major version bump)
- **User Impact**: Users must have migrated to autohelper

---

## Migration Guide for Users

### For End Users

**Step 1: Identify Usage**
```bash
# Find all uses of wst command
grep -r "wst " scripts/
grep -r "wst " Makefile
grep -r "wst " .github/workflows/
```

**Step 2: Replace Commands**
```bash
# Before
wst build --project my-project

# After
autohelper build --project my-project
```

**Step 3: Update Documentation**
- Update README files
- Update CI/CD configuration
- Update deployment scripts
- Update team documentation

**Step 4: Test Migration**
```bash
# Verify autohelper works
autohelper --help
autohelper build --project my-project
```

### For Developers

**Step 1: Update Imports**
```rust
// Before
use cli::backward_compat::{CommandName, DeprecationConfig};

// After
use cli::deprecated::backward_compat::{CommandName, DeprecationConfig};
```

**Step 2: Remove Deprecated Code**
```rust
// Before
let command_name = CommandName::detect();
if command_name.is_legacy() {
    show_deprecation_warning(&config);
}

// After
// Remove this logic entirely
```

**Step 3: Update Tests**
```rust
// Before
use cli::backward_compat::CommandName;

// After
use cli::deprecated::backward_compat::CommandName;
```

---

## Verification Checklist

- [ ] All deprecated items identified and catalogued
- [ ] Call sites documented and analyzed
- [ ] Test coverage assessed
- [ ] Migration paths documented
- [ ] Deprecation timeline established
- [ ] User migration guide created
- [ ] Developer migration guide created
- [ ] Backward compatibility plan confirmed
- [ ] Removal timeline scheduled

---

## References

- **Requirements**: `.kiro/specs/automation-refactor/milestones/m1-restructuring/features/f3-deprecated-cleanup/requirements.md`
- **Design**: `.kiro/specs/automation-refactor/milestones/m1-restructuring/features/f3-deprecated-cleanup/design.md`
- **Rust Deprecation**: https://doc.rust-lang.org/reference/attributes/lang.html#the-deprecated-attribute
- **Code Quality Standards**: `.kiro/steering/rust-code-quality.md`
