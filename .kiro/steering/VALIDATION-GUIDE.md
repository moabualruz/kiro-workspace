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

## Validation Workflow

### When to Validate

- ✅ After file reorganization or consolidation
- ✅ Before publishing documentation
- ✅ When adding new documentation files
- ✅ Periodically (monthly) as part of maintenance
- ✅ After running update-guide operations

### How to Validate

1. **Search for broken links**: Use `grepSearch` to find all markdown links and verify targets exist
2. **Detect circular references**: Trace link chains to identify cycles; classify as intentional or accidental
3. **Find orphaned files**: Identify files with no incoming references; decide: keep, archive, or delete
4. **Check syntax**: Verify all links follow markdown format `[text](path)` with valid relative paths
5. **Generate report**: Document findings with file paths, link counts, and recommendations

### Tools and Patterns

| Task | Tool | Pattern |
|------|------|---------|
| **Find all links** | `grepSearch` | `\[.*?\]\(.*?\)` to find markdown links |
| **Verify file exists** | `fileSearch` | Search for target filename to confirm existence |
| **Find references** | `grepSearch` | Search for filename to find all incoming links |
| **Check syntax** | `grepSearch` | `\[.*?\]\([^)]*\)` to validate link format |
| **Trace cycles** | Manual analysis | Follow link chains to identify circular patterns |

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

## Common Issues and Fixes

| Issue | Cause | Fix |
|-------|-------|-----|
| **Broken link** | Target file moved or deleted | Update link to new path or delete link |
| **Circular reference** | A → B → C → A pattern | Refactor to remove cycle or document as intentional |
| **Orphaned file** | No incoming links | Add to index, archive, or delete |
| **Malformed syntax** | Incorrect markdown format | Correct to `[text](path)` format |
| **Absolute path** | Using `/path/to/file` instead of relative | Convert to relative path `../path/to/file` |

---

## See Also

- **Validation Guide**: [best-practices/documentation/validation.md](../../best-practices/documentation/validation.md) - Comprehensive validation patterns and examples
- **Update Guide**: [.kiro/steering/update-guide.md](./update-guide.md) - Systematically updating links after reorganization
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md) - Operational procedures and logging
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Documentation organization standards

---

**For detailed guidance, examples, implementation details, and best practices, see the [Validation Guide](../../best-practices/documentation/validation.md).**

