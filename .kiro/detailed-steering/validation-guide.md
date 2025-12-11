---
inclusion: always
---

# Documentation Link Validation Steering

**Purpose**: High-level guidance for validating and maintaining markdown links in documentation. Ensures all references point to existing files and documentation remains navigable. For comprehensive details, see [Validation Guide](../../best-practices/documentation/validation.md).

---

## Core Principles

1. **Broken Links Must Be Fixed**: All markdown links must point to existing files. Broken links block navigation and confuse users. Identify and fix immediately.
2. **Circular References Require Intent**: Cycles (A → B → C → A) are acceptable only when intentional. Accidental cycles indicate organizational issues and should be refactored.
3. **Orphaned Files Need Classification**: Files with zero incoming references should be archived, deleted, or linked from an index. Orphaned files waste space and confuse navigation.
4. **Malformed Syntax Must Be Corrected**: Incorrect markdown link syntax prevents proper rendering. All links must follow `[text](path)` format with valid relative paths.
5. **Validation Enables Maintenance**: Regular validation catches issues early, prevents documentation rot, and enables confident refactoring.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Broken Links** | All links must point to existing files; fix immediately | After file moves or deletions |
| **Circular References** | Acceptable only if intentional; document or refactor | During validation; before publishing |
| **Orphaned Files** | Classify and handle (keep, archive, delete, link) | During periodic maintenance |
| **Link Syntax** | Must follow `[text](relative/path.md)` format | All new documentation |
| **Relative Paths** | Use `../` for parent directories; avoid absolute paths | All cross-file links |

---

## Decision Criteria

### When to Validate

✅ **Validate when**:
- After file reorganization or consolidation
- Before publishing documentation
- When adding new documentation files
- Periodically (monthly) as part of maintenance
- After running update-guide operations

❌ **Don't validate for**:
- Temporary draft files
- Work-in-progress documentation
- External links (use separate tool)

### When to Fix Broken Links

✅ **Always fix**:
- Links to moved or deleted files
- Malformed link syntax
- Incorrect relative paths

❌ **Don't fix**:
- External links (outside workspace)
- Links to files not yet created (document as TODO)

---

## See Also

- **Validation Guide**: [best-practices/documentation/validation.md](../../best-practices/documentation/validation.md) - Comprehensive validation patterns and examples
- **Update Guide**: [.kiro/steering/update-guide.md](./update-guide.md) - Systematically updating links after reorganization
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md) - Operational procedures and logging
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Documentation organization standards

---

**For detailed guidance, examples, implementation details, and best practices, see the [Validation Guide](../../best-practices/documentation/validation.md).**

