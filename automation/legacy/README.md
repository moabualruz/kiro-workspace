# Legacy Code Directory

This directory contains obsolete and deprecated code that is no longer actively maintained but is preserved for historical reference and potential future recovery.

## Purpose

- **Historical Reference**: Maintains a record of previous implementations and architectural decisions
- **Recovery**: Allows recovery of code patterns or logic if needed
- **Documentation**: Serves as documentation of what has been deprecated and why
- **Audit Trail**: Provides an audit trail of code evolution

## Organization

Code in this directory is organized by:
- **Module**: Original module name or purpose
- **Version**: Version when code was deprecated
- **Reason**: Why the code was deprecated

## Guidelines

- **No Active Development**: Code in this directory should not be modified
- **No Imports**: Other code should not import from this directory
- **Documentation**: Each file should include a comment explaining why it was deprecated
- **Cleanup**: Periodically review and archive old code

## Migration

If you need to recover code from this directory:

1. Review the deprecation notes
2. Understand why it was deprecated
3. Consider if the current implementation is better
4. If recovery is needed, copy to appropriate location and update
5. Remove from legacy directory once migrated

## See Also

- `automation/deprecated/` - Deprecated modules and code
- `DEPRECATION.md` - Deprecation policy and timeline
