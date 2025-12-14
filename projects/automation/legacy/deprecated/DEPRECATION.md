# Deprecation Guide

This document provides a comprehensive guide to all deprecated code in the automation crate. It includes deprecation timelines, migration paths, and recommendations for upgrading your code.

## Overview

The `deprecated/` directory contains code that has been deprecated and is scheduled for removal. This code is isolated from the main codebase to clearly signal its status and provide a clear migration path for users.

### Deprecation Timeline

- **Deprecation Announcement**: Version 0.1.0
- **Migration Period**: 6 months from announcement
- **Planned Removal**: Version 1.0.0 or later

## Deprecated Items

### 1. Command Name Aliasing (wst → autohelper)

**Location**: `deprecated/modules/backward_compat.rs`

**Deprecation Status**: Deprecated since v0.1.0

**Reason for Deprecation**: The `wst` command name has been replaced with `autohelper` to better reflect the tool's purpose and align with naming conventions.

**What's Deprecated**:
- `CommandName::Wst` enum variant
- Legacy command detection based on program name
- Deprecation warning system for legacy commands

**Migration Path**:

1. **Update your command invocation**:
   ```bash
   # Old (deprecated)
   wst build
   
   # New (recommended)
   autohelper build
   ```

2. **Update any code that uses `CommandName::Wst`**:
   ```rust
   // Old (deprecated)
   if command_name == CommandName::Wst {
       show_deprecation_warning(&config);
   }
   
   // New (recommended)
   // Use CommandName::AutoHelper directly
   // The tool now uses autohelper as the canonical name
   ```

3. **Remove deprecation flag usage**:
   ```bash
   # Old (deprecated)
   wst --allow-deprecated build
   
   # New (recommended)
   autohelper build
   ```

**Replacement**: Use `CommandName::AutoHelper` and the new command structure directly.

**Timeline**:
- **v0.1.0 - v0.9.x**: Deprecated, warnings shown
- **v1.0.0+**: Removed entirely

**Contact**: For questions about migration, see the main project documentation.

## Migration Checklist

- [ ] Update all command invocations from `wst` to `autohelper`
- [ ] Remove any code using `CommandName::Wst`
- [ ] Remove `--allow-deprecated` flags from scripts
- [ ] Update documentation and README files
- [ ] Test your application with the new command names
- [ ] Update CI/CD pipelines if applicable

## Accessing Deprecated Code

Deprecated code is still accessible for backward compatibility:

```rust
use automation::deprecated::modules::backward_compat::{CommandName, DeprecationConfig};

// This still works but will show deprecation warnings
let config = DeprecationConfig::default();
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

## Frequently Asked Questions

### Q: When will deprecated code be removed?

**A**: Deprecated code will be removed in version 1.0.0 or later, after a 6-month migration period from the deprecation announcement.

### Q: Can I still use deprecated code?

**A**: Yes, deprecated code is still functional and will continue to work during the migration period. However, you should plan to migrate to the recommended alternatives.

### Q: What happens if I don't migrate?

**A**: Your code will continue to work until the deprecated code is removed. After removal, you will need to update your code to use the new alternatives.

### Q: How do I report issues with deprecated code?

**A**: Please report issues through the main project issue tracker. Include details about which deprecated feature you're using and any problems you encounter.

### Q: Can I request an extension to the deprecation timeline?

**A**: If you have concerns about the deprecation timeline, please open an issue in the project repository with details about your use case.

## Related Documentation

- **Main README**: See the project README for general information
- **Migration Guide**: See the main documentation for detailed migration instructions
- **API Reference**: See the API documentation for information about new alternatives

## Summary

The deprecation of the `wst` command name is part of a larger effort to improve the tool's naming and structure. By migrating to `autohelper`, you'll benefit from:

- Clearer command naming
- Better alignment with project goals
- Improved documentation and support
- Access to new features and improvements

We appreciate your patience during this transition period and welcome any feedback or questions about the migration process.
