# Backward Compatibility Module Migration Guide

This document provides specific guidance for migrating away from the `backward_compat` module.

## Overview

The `backward_compat` module was created to support the transition from the legacy `wst` command to the new `autohelper` command. This module is now deprecated and should no longer be used.

## What's Being Deprecated

The following items in `backward_compat` are deprecated:

1. **`CommandName::Wst`** - Legacy command name variant
2. **`CommandName::detect()`** - Detection of legacy command name
3. **`CommandName::is_legacy()`** - Check for legacy command
4. **`DeprecationConfig`** - Configuration for deprecation warnings
5. **`show_deprecation_warning()`** - Function to show deprecation warnings
6. **`check_legacy_flag_requirement()`** - Function to check for legacy flag

## Migration Steps

### Step 1: Update Command Detection

**Before (Deprecated)**:
```rust
use automation::deprecated::modules::backward_compat::CommandName;

let command_name = CommandName::detect();
if command_name.is_legacy() {
    eprintln!("Using legacy wst command");
}
```

**After (Recommended)**:
```rust
// Use the new command structure directly
// The tool now uses autohelper as the canonical name
// No need for legacy command detection
```

### Step 2: Remove Deprecation Warning Calls

**Before (Deprecated)**:
```rust
use automation::deprecated::modules::backward_compat::{DeprecationConfig, show_deprecation_warning};

let config = DeprecationConfig::default();
show_deprecation_warning(&config);
```

**After (Recommended)**:
```rust
// Remove all deprecation warning calls
// The new command structure doesn't require these warnings
```

### Step 3: Remove Legacy Flag Checks

**Before (Deprecated)**:
```rust
use automation::deprecated::modules::backward_compat::{DeprecationConfig, check_legacy_flag_requirement};

let config = DeprecationConfig::default();
check_legacy_flag_requirement(&config)?;
```

**After (Recommended)**:
```rust
// Remove all legacy flag checks
// The new command structure doesn't require these checks
```

### Step 4: Update Command Invocation

**Before (Deprecated)**:
```bash
wst build
wst --allow-deprecated build
```

**After (Recommended)**:
```bash
autohelper build
```

## Complete Example

### Before (Using Deprecated Code)

```rust
use automation::deprecated::modules::backward_compat::{
    CommandName, DeprecationConfig, show_deprecation_warning, check_legacy_flag_requirement
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command_name = CommandName::detect();
    
    if command_name.is_legacy() {
        let config = DeprecationConfig::default();
        show_deprecation_warning(&config);
        check_legacy_flag_requirement(&config)?;
    }
    
    // Rest of application logic
    Ok(())
}
```

### After (Using New Code)

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Use the new command structure directly
    // No need for legacy command detection or deprecation warnings
    
    // Rest of application logic
    Ok(())
}
```

## Testing Your Migration

After migrating away from the deprecated code:

1. **Compile your code**:
   ```bash
   cargo build
   ```

2. **Run your tests**:
   ```bash
   cargo test
   ```

3. **Check for deprecation warnings**:
   ```bash
   cargo build --all-targets 2>&1 | grep -i deprecat
   ```

4. **Test with the new command**:
   ```bash
   autohelper build
   ```

## Troubleshooting

### Issue: "Cannot find backward_compat in this scope"

**Solution**: You've successfully removed the deprecated import. This is expected after migration.

### Issue: "Deprecation warning still appears"

**Solution**: Make sure you've removed all imports and usages of the deprecated module. Search your codebase for:
- `backward_compat`
- `CommandName::Wst`
- `DeprecationConfig`
- `show_deprecation_warning`
- `check_legacy_flag_requirement`

### Issue: "Tests fail after migration"

**Solution**: Update your tests to use the new command structure. Remove any test code that relied on the deprecated module.

## Timeline

- **v0.1.0 - v0.9.x**: Deprecated code available with warnings
- **v1.0.0+**: Deprecated code removed

## Support

If you encounter issues during migration:

1. Check this migration guide
2. Review the main DEPRECATION.md file
3. Check the project documentation
4. Open an issue in the project repository

## Related Documentation

- **Main Deprecation Guide**: See `../DEPRECATION.md`
- **Project README**: See the main project README
- **API Reference**: See the API documentation
