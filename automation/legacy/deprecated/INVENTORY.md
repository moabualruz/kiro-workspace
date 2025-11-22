# Deprecation Inventory

This document provides a comprehensive inventory of all deprecated code items in the automation crate. Each item includes its location, deprecation reason, recommended replacement, and removal timeline.

## Summary

- **Total Deprecated Items**: 5
- **Deprecation Period**: 6 months (v0.1.0 to v1.0.0)
- **Planned Removal Version**: 1.0.0 or later
- **Last Updated**: 2024-11-22

## Deprecated Items

### 1. CommandName::Wst Enum Variant

| Property | Value |
|----------|-------|
| **Item Type** | Enum Variant |
| **Original Location** | `src/cli/backward_compat.rs` |
| **New Location** | `deprecated/modules/backward_compat.rs` |
| **Deprecation Version** | 0.1.0 |
| **Removal Version** | 1.0.0 |
| **Deprecation Reason** | Command name changed from `wst` to `autohelper` for better clarity and alignment with project goals |
| **Recommended Replacement** | Use `CommandName::AutoHelper` directly |

**Description**: The `CommandName::Wst` enum variant represents the legacy command name. This has been replaced with `CommandName::AutoHelper` as the canonical command name.

**Migration Path**:
```rust
// Before (deprecated)
match CommandName::detect() {
    CommandName::Wst => {
        show_deprecation_warning(&config);
        // Handle legacy command
    }
    CommandName::AutoHelper => {
        // Handle new command
    }
}

// After (recommended)
match CommandName::detect() {
    CommandName::AutoHelper => {
        // Handle command (both legacy and new use this)
    }
    _ => unreachable!(),
}
```

**Usage Count**: 1 (in `CommandName::detect()` method)

---

### 2. CommandName::detect() Method

| Property | Value |
|----------|-------|
| **Item Type** | Method |
| **Original Location** | `src/cli/backward_compat.rs` |
| **New Location** | `deprecated/modules/backward_compat.rs` |
| **Deprecation Version** | 0.1.0 |
| **Removal Version** | 1.0.0 |
| **Deprecation Reason** | Legacy command detection is no longer needed; use `CommandName::AutoHelper` directly |
| **Recommended Replacement** | Use `CommandName::AutoHelper` directly without detection |

**Description**: The `detect()` method automatically detects whether the tool was invoked as `wst` or `autohelper`. This is no longer needed since `autohelper` is the canonical name.

**Migration Path**:
```rust
// Before (deprecated)
let command_name = CommandName::detect();

// After (recommended)
let command_name = CommandName::AutoHelper;
```

**Usage Count**: 1 (in main entry point)

---

### 3. CommandName::is_legacy() Method

| Property | Value |
|----------|-------|
| **Item Type** | Method |
| **Original Location** | `src/cli/backward_compat.rs` |
| **New Location** | `deprecated/modules/backward_compat.rs` |
| **Deprecation Version** | 0.1.0 |
| **Removal Version** | 1.0.0 |
| **Deprecation Reason** | Legacy command detection is no longer needed |
| **Recommended Replacement** | Remove calls to this method; assume `AutoHelper` |

**Description**: The `is_legacy()` method checks if the command name is the legacy `wst` variant. This is no longer needed.

**Migration Path**:
```rust
// Before (deprecated)
if command_name.is_legacy() {
    show_deprecation_warning(&config);
}

// After (recommended)
// Remove this check entirely; legacy support is being phased out
```

**Usage Count**: 0 (not currently used)

---

### 4. show_deprecation_warning() Function

| Property | Value |
|----------|-------|
| **Item Type** | Function |
| **Original Location** | `src/cli/backward_compat.rs` |
| **New Location** | `deprecated/modules/backward_compat.rs` |
| **Deprecation Version** | 0.1.0 |
| **Removal Version** | 1.0.0 |
| **Deprecation Reason** | Legacy command support is being phased out |
| **Recommended Replacement** | Remove deprecation warning calls; use standard logging instead |

**Description**: The `show_deprecation_warning()` function displays a warning when the legacy `wst` command is used. This function will be removed when legacy support ends.

**Migration Path**:
```rust
// Before (deprecated)
show_deprecation_warning(&config);

// After (recommended)
// Remove this call; users should migrate to autohelper
// If you need to log something, use standard logging:
// log::warn!("Using legacy command; please migrate to autohelper");
```

**Usage Count**: 1 (in main entry point)

---

### 5. check_legacy_flag_requirement() Function

| Property | Value |
|----------|-------|
| **Item Type** | Function |
| **Original Location** | `src/cli/backward_compat.rs` |
| **New Location** | `deprecated/modules/backward_compat.rs` |
| **Deprecation Version** | 0.1.0 |
| **Removal Version** | 1.0.0 |
| **Deprecation Reason** | Legacy command support is being phased out; `--allow-deprecated` flag will be removed |
| **Recommended Replacement** | Remove flag checking; use standard argument parsing |

**Description**: The `check_legacy_flag_requirement()` function checks if the `--allow-deprecated` flag is present when using the legacy `wst` command. This flag will be removed when legacy support ends.

**Migration Path**:
```rust
// Before (deprecated)
check_legacy_flag_requirement(&config)?;

// After (recommended)
// Remove this check entirely; the --allow-deprecated flag will be removed
// Use standard argument parsing for any new flags
```

**Usage Count**: 1 (in main entry point)

---

### 6. DeprecationConfig Struct

| Property | Value |
|----------|-------|
| **Item Type** | Struct |
| **Original Location** | `src/cli/backward_compat.rs` |
| **New Location** | `deprecated/modules/backward_compat.rs` |
| **Deprecation Version** | 0.1.0 |
| **Removal Version** | 1.0.0 |
| **Deprecation Reason** | Legacy command support is being phased out |
| **Recommended Replacement** | Use standard configuration management |

**Description**: The `DeprecationConfig` struct manages deprecation warning settings. This will be removed when legacy support ends.

**Migration Path**:
```rust
// Before (deprecated)
let config = DeprecationConfig::default();
show_deprecation_warning(&config);

// After (recommended)
// Remove deprecation configuration entirely
// Use standard application configuration instead
```

**Usage Count**: 1 (in main entry point)

---

## Deprecation Timeline

### Version 0.1.0 - 0.9.x (Current)
- **Status**: Deprecated, warnings shown
- **Action**: Users should migrate to `autohelper`
- **Support**: Full backward compatibility maintained

### Version 1.0.0 (Planned)
- **Status**: Removed
- **Action**: All deprecated items will be removed
- **Support**: No backward compatibility

## Migration Checklist

- [ ] Update all command invocations from `wst` to `autohelper`
- [ ] Remove all calls to `CommandName::detect()`
- [ ] Remove all calls to `CommandName::is_legacy()`
- [ ] Remove all calls to `show_deprecation_warning()`
- [ ] Remove all calls to `check_legacy_flag_requirement()`
- [ ] Remove all `DeprecationConfig` usage
- [ ] Remove `--allow-deprecated` flag from scripts
- [ ] Update documentation and README files
- [ ] Test application with new command names
- [ ] Update CI/CD pipelines if applicable

## Accessing Deprecated Code

Deprecated code is still accessible for backward compatibility:

```rust
use automation::deprecated::modules::backward_compat::{
    CommandName, DeprecationConfig, show_deprecation_warning,
    check_legacy_flag_requirement,
};

// This still works but will show deprecation warnings
let config = DeprecationConfig::default();
show_deprecation_warning(&config);
```

However, you should migrate to the recommended alternatives as soon as possible.

## Deprecation Warnings

When using deprecated code, you may see compiler warnings:

```
warning: use of deprecated item 'backward_compat'
  --> src/main.rs:5:5
   |
5  | use automation::deprecated::modules::backward_compat;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: The wst command is deprecated. Please migrate to autohelper. See DEPRECATION.md for details.
```

These warnings are intentional and help guide you toward the recommended alternatives.

## Related Documentation

- **DEPRECATION.md**: Comprehensive deprecation guide with migration paths
- **Main README**: General information about the project
- **API Reference**: Information about new alternatives

## Summary

All deprecated items are related to the migration from the `wst` command name to `autohelper`. The deprecation period runs from v0.1.0 to v1.0.0, providing users with 6 months to migrate their code.

The primary deprecated module is `backward_compat.rs`, which contains:
- Command name detection and aliasing
- Deprecation warning system
- Legacy flag checking

Users should migrate to using `CommandName::AutoHelper` directly and remove all deprecation-related code from their applications.

