---
inclusion: always
---

# Cross-Reference Update Guide

**Purpose**: Guidance for systematically updating documentation links after file consolidation or reorganization. Ensures all references remain valid and documentation stays navigable.

---

## Core Principles

1. **Mapping First**: Create explicit old → new path mapping before making any changes. This prevents missed references and enables rollback if needed.
2. **Search Comprehensively**: Find all references across all file types (markdown, code comments, configuration). Use regex patterns to catch variations.
3. **Update Atomically**: Replace all references to a single old path in one operation. Avoid partial updates that leave broken links.
4. **Verify Completely**: Validate that all updated links point to existing files and no new broken links were introduced.
5. **Track Thoroughly**: Document all changes with timestamps and rationale. Enable audit trail and rollback capability.

---

## Workflow

### Step 1: Create Mapping Document

Create `consolidation-mapping.md` documenting all path changes:

```
| Old Path | New Path | Reason | Status |
|----------|----------|--------|--------|
| docs/old-guide.md | docs/guides/new-guide.md | Reorganization | pending |
```

Include: old path, new path, reason for change, and status (pending/in-progress/complete).

### Step 2: Search for All References

Use `grepSearch` to find all references to old paths:

```
grepSearch query: "old-guide\.md" includePattern: "**/*.md"
```

Search patterns to try:
- Exact filename: `old-guide\.md`
- Path variations: `docs/old-guide`, `old-guide`, `old_guide`
- Relative paths: `../docs/old-guide.md`
- Absolute paths: `/docs/old-guide.md`

Document all matches in mapping file.

### Step 3: Update References

Use `strReplace` to update each reference:

```
strReplace path: "file.md"
  oldStr: "[link text](../../docs/old-guide.md)"
  newStr: "[link text](../../docs/guides/new-guide.md)"
```

Update in order:
1. Markdown links in documentation
2. Code comments and docstrings
3. Configuration files (if applicable)
4. Test fixtures and examples

### Step 4: Verify All Links

After updates, verify no broken links remain:

```
grepSearch query: "old-guide" includePattern: "**/*"
```

Should return zero results. If matches remain, update them.

Verify new paths exist:

```
fileSearch query: "new-guide\.md" explanation: "Verify new path exists"
```

### Step 5: Document Changes

Create change log in `.kiro/logs/`:

```
consolidation-update-{date}.log

Updated paths:
- docs/old-guide.md → docs/guides/new-guide.md (5 references)
- docs/old-api.md → docs/api/reference.md (3 references)

Total references updated: 8
Verification: All links validated
Status: Complete
```

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Mapping** | Create consolidation-mapping.md before any changes | Before starting any update work |
| **Search Pattern** | Use regex with filename and path variations | Finding all references to old paths |
| **Update Tool** | Use strReplace for each reference | Replacing old paths with new paths |
| **Verification** | Search for old path; should return zero results | After all updates complete |
| **Logging** | Document in .kiro/logs/ with date and summary | After verification passes |

---

## Common Patterns

### Pattern: Updating Markdown Links

```markdown
# Before
[See guide](../../docs/old-guide.md)

# After
[See guide](../../docs/guides/new-guide.md)
```

### Pattern: Updating Code Comments

```rust
// Before
// See docs/old-guide.md for details

// After
// See docs/guides/new-guide.md for details
```

### Pattern: Handling Multiple Variations

If old path had multiple reference styles:

```
docs/old-guide.md
docs/old_guide.md
old-guide.md
old_guide
```

Search for each variation separately and update all occurrences.

---

## Troubleshooting

**Problem**: Search finds references but strReplace fails to match

**Solution**: Ensure oldStr matches exactly including whitespace, quotes, and context. Include surrounding lines for uniqueness.

**Problem**: Some references still point to old path after updates

**Solution**: Search for all variations (underscores, hyphens, relative paths, absolute paths). Document any that can't be updated and why.

**Problem**: New path doesn't exist after update

**Solution**: Verify the new path exists before updating references. Update mapping document if path needs adjustment.

---

## See Also

- **Update Guide**: [best-practices/documentation/update-guide.md](../../best-practices/documentation/update-guide.md) - Comprehensive patterns and examples
- **Validation Guide**: [.kiro/steering/validation-guide.md](./validation-guide.md) - Validating links after consolidation
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md) - Operational procedures and logging
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Workspace organization

---

**For detailed guidance, examples, implementation details, and best practices, see the [Update Guide](../../best-practices/documentation/update-guide.md).**

