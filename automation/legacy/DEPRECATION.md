# Obsolete Code Documentation

This document provides a comprehensive guide to all obsolete code preserved in the `legacy/` directory. This code is no longer actively maintained and should not be used in new development.

## Overview

The `legacy/` directory contains code that has been deprecated and is scheduled for removal. This code is isolated from the main codebase to clearly signal its status and provide a clear migration path for users.

### Deprecation Timeline

- **Deprecation Announcement**: Version 0.1.0
- **Migration Period**: 6 months from announcement
- **Planned Removal**: Version 1.0.0 or later

## Preserved Code

### 1. Backward Compatibility Module

**Location**: `legacy/deprecated/modules/backward_compat.rs`

**Deprecation Status**: Deprecated since v0.1.0

**Reason for Deprecation**: The `wst` command name has been replaced with `autohelper` to better reflect the tool's purpose and align with naming conventions.

**What's Preserved**:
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

## Accessing Obsolete Code

Obsolete code is preserved for historical reference:

```rust
use automation::legacy::deprecated::modules::backward_compat::{CommandName, DeprecationConfig};

// This code is preserved but should not be used in new development
let config = DeprecationConfig::default();
```

However, you should migrate to the recommended alternatives as soon as possible.

## Deprecation Warnings

When using deprecated code, you may see compiler warnings:

```
warning: use of deprecated item 'backward_compat'
  --> src/main.rs:5:5
   |
5  | use automation::legacy::deprecated::modules::backward_compat;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: The wst command is deprecated. Please migrate to autohelper. See DEPRECATION.md for details.
```

These warnings are intentional and help guide you toward the recommended alternatives.

## Migration Checklist

- [ ] Update all command invocations from `wst` to `autohelper`
- [ ] Remove any code using `CommandName::Wst`
- [ ] Remove `--allow-deprecated` flags from scripts
- [ ] Update documentation and README files
- [ ] Test your application with the new command names
- [ ] Update CI/CD pipelines if applicable

## Frequently Asked Questions

### Q: When will obsolete code be removed?

**A**: Obsolete code will be removed in version 1.0.0 or later, after a 6-month migration period from the deprecation announcement.

### Q: Can I still use obsolete code?

**A**: Yes, obsolete code is still functional and will continue to work during the migration period. However, you should plan to migrate to the recommended alternatives.

### Q: What happens if I don't migrate?

**A**: Your code will continue to work until the obsolete code is removed. After removal, you will need to update your code to use the new alternatives.

### Q: How do I report issues with obsolete code?

**A**: Please report issues through the main project issue tracker. Include details about which obsolete feature you're using and any problems you encounter.

### Q: Can I request an extension to the deprecation timeline?

**A**: If you have concerns about the deprecation timeline, please open an issue in the project repository with details about your use case.

## Related Documentation

- **Main README**: See the project README for general information
- **Migration Guide**: See the main documentation for detailed migration instructions
- **API Reference**: See the API documentation for information about new alternatives

## Summary

The preservation of the `wst` command name code is part of a larger effort to improve the tool's naming and structure. By migrating to `autohelper`, you'll benefit from:

- Clearer command naming
- Better alignment with project goals
- Improved documentation and support
- Access to new features and improvements

We appreciate your patience during this transition period and welcome any feedback or questions about the migration process.

## Preservation Notes

This code has been preserved in the `legacy/` directory to:

1. **Maintain Historical Record**: Document previous implementations and architectural decisions
2. **Enable Recovery**: Allow recovery of code patterns or logic if needed
3. **Provide Documentation**: Serve as documentation of what has been deprecated and why
4. **Create Audit Trail**: Provide an audit trail of code evolution

**Important**: This code should not be modified or used in new development. It is preserved as-is for historical reference only.

</content>
</invoke>