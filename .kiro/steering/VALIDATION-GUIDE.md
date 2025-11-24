---
inclusion: always
---

# Cross-Reference Validation Guide

**Purpose**: Validate markdown links in documentation to identify broken references, circular dependencies, and orphaned files.

**Scope**: `.kiro/steering/`, `best-practices/`, `knowledge-base/`, `templates/`, `checklists/`, `style-guides/`, `operations/`, and `projects/*/docs/` directories.

## What This Guide Covers

- **Broken Links**: References to non-existent files
- **Circular References**: Chains where A → B → C → A
- **Orphaned Files**: Files with no incoming references
- **Malformed Links**: Incorrect markdown syntax

---

## Validation Process

### Phase 1: Collect Files and Links

Identify all markdown files in scope directories and extract all links from each file.

**Find all markdown files:**

```bash
find . -name "*.md" -type f | grep -E "(steering|best-practices|knowledge-base|templates|checklists|style-guides|operations)" | sort
```

**Extract all markdown links:**

```bash
grep -rn "\[.*\](.*)" . --include="*.md" | grep -E "(steering|best-practices|knowledge-base)"
```

**Link format to match:**

```markdown
[link text](path/to/file.md)
[link text](../relative/path.md)
[link text](https://external-url.com)
```

**Record for each link:**

- File path (where link is located)
- Line number
- Link text (visible text)
- Link target (URL or path)
- Link type (relative, absolute, external)

### Phase 2: Validate Links

For each link, verify the target exists and is accessible.

**For relative links:**

1. Resolve the path from the source file
2. Check if target file exists: `test -f "path/to/file.md"`
3. Check if target directory exists: `test -d "path/to/directory"`
4. Record result: ✓ Valid, ✗ Broken, ? Uncertain

**For external links:**

1. Verify URL format (http/https/ftp protocol)
2. Verify domain is valid
3. Optional: Check HTTP status code
4. Record result: ✓ Valid, ✗ Malformed, ? Uncertain

**Common link patterns:**

| Pattern | Example | Type |
|---------|---------|------|
| Relative | `./file.md` | Relative |
| Parent | `../other/file.md` | Relative |
| Absolute | `/absolute/path/file.md` | Absolute |
| External | `https://example.com` | External |
| Anchor | `#section-name` | Internal |
| File + anchor | `./file.md#section` | Relative + anchor |

### Phase 3: Detect Circular References

Build a reference graph and identify cycles (A → B → C → A).

**Process:**

1. Create mapping: file → [files it references]
2. For each file, follow all reference chains
3. Check if any chain leads back to starting file
4. Record complete cycle path

**Cycle types:**

- **Direct**: A → A (file references itself)
- **Two-way**: A → B → A
- **Multi-way**: A → B → C → A
- **Indirect**: A → B → C → D → A

**Acceptable cycles:**

- ✓ "See Also" sections (cross-references between related docs)
- ✓ Bidirectional links (A links to B, B links back to A for navigation)
- ✓ Hub-and-spoke (central doc links to many, many link back)

**Problem cycles:**

- ✗ Circular dependencies (A requires B, B requires A)
- ✗ Unintended cycles (created by mistake during consolidation)
- ✗ Deep cycles (long chains hard to follow)

### Phase 4: Identify Orphaned Files

Find files with no incoming references from other documentation files.

**Process:**

1. For each file, count how many other files reference it
2. Identify files with 0 incoming references
3. Classify as intentional, accidental, or deprecated
4. Record findings

**Classification:**

- **Intentional**: Standalone documents not meant to be linked
- **Accidental**: Should be linked but aren't
- **Deprecated**: Old files that should be removed

**Actions:**

- **Link it**: Add reference from appropriate index
- **Archive it**: Move to archive if deprecated
- **Delete it**: Remove if no longer needed
- **Keep it**: If intentionally standalone

---

## Validation Report

After completing all phases, generate a report documenting findings.

**Report structure:**

```markdown
# Documentation Validation Report

**Date**: [YYYY-MM-DD]
**Validator**: [Name/AI Assistant]
**Scope**: Steering, best practices, knowledge base, templates

## Summary

- Total files checked: [X]
- Total links checked: [X]
- Broken links found: [X]
- Circular references found: [X]
- Orphaned files found: [X]
- Overall status: [PASS / FAIL / WARNINGS]

## Broken Links

| File | Line | Link Text | Target | Issue | Severity | Fix |
|------|------|-----------|--------|-------|----------|-----|
| path/to/file.md | 42 | [Old Guide] | ../../old/guide.md | File not found | HIGH | Update to ../../new/guide.md |

## Circular References

| Type | Chain | Files | Severity | Recommendation |
|------|-------|-------|----------|-----------------|
| Two-way | A → B → A | file-a.md, file-b.md | MEDIUM | Review if intentional |

## Orphaned Files

| File | References | Status | Recommendation |
|------|-----------|--------|-----------------|
| best-practices/old-pattern.md | 0 | Deprecated | Archive or delete |

## Recommendations

1. **High Priority**: Fix all broken links
2. **Medium Priority**: Review intentional circular references
3. **Low Priority**: Archive deprecated files
```

---

## Common Issues and Fixes

### Incorrect Relative Path

**Problem**: Too many or too few `../` levels

**Fix**:

1. Count directory levels from current file to workspace root
2. Count directory levels from workspace root to target
3. Adjust `../` count accordingly

Example:

```text
Current: .kiro/steering/language-steering.md
Target: style-guides/rust.md

From .kiro/steering/ to root: 2 levels (.., ..)
From root to style-guides/: 1 level (style-guides/)

Correct: ../../style-guides/rust.md
```

### Broken File Reference

**Problem**: Link target doesn't exist

**Fix**:

1. Verify file exists
2. If moved, update path
3. If deleted, remove link or create redirect

### Circular Reference

**Problem**: A → B → A cycle

**Fix**:

1. Determine if intentional (navigation) or accidental
2. If accidental, remove one link in cycle
3. If intentional, document as "See Also" section

### Orphaned File

**Problem**: No incoming references

**Fix**:

1. Determine if still relevant
2. If relevant, add link from appropriate index
3. If deprecated, archive or delete

### Malformed Link Syntax

**Problem**: Space between `]` and `(`, missing parenthesis, etc.

**Fix**:

1. Ensure no spaces between `]` and `(`
2. Ensure all parentheses are balanced
3. Correct syntax: `[text](path)`

---

## AI Assistant Decision Guide

### When to Run Validation

**Run validation when:**

- Documentation is consolidated or reorganized
- Large number of files are moved or renamed
- Cross-references are updated
- New documentation is added
- Before major releases or documentation updates

**Quick validation** (5-10 min): Check specific files or directories

**Full validation** (30-60 min): Check all documentation directories

### How to Approach Validation

1. **Collect phase**: Find all markdown files and extract links
2. **Validate phase**: Check each link target exists
3. **Analyze phase**: Detect cycles and orphaned files
4. **Report phase**: Document findings and recommendations
5. **Fix phase**: Address issues and re-validate

### When to Accept vs. Fix Issues

**Always fix:**

- ✗ Broken links (file doesn't exist)
- ✗ Malformed syntax (invalid markdown)
- ✗ Unintended cycles (created by mistake)

**Review before fixing:**

- ? Circular references (may be intentional navigation)
- ? Orphaned files (may be intentionally standalone)

**Can defer:**

- External link accessibility (may be temporarily unavailable)
- Minor formatting issues (if link still works)

---

## Validation Checklist

- [ ] All markdown files identified
- [ ] All links extracted from each file
- [ ] Each link validated for existence
- [ ] Circular references detected and documented
- [ ] Orphaned files identified and classified
- [ ] Validation report generated
- [ ] Broken links documented with fixes
- [ ] Circular references reviewed for intent
- [ ] Orphaned files reviewed for relevance
- [ ] Recommendations prioritized

---

## Useful Commands

```bash
# Find all markdown files in scope
find . -name "*.md" -type f | grep -E "(steering|best-practices|knowledge-base|templates|checklists|style-guides|operations)" | sort

# Extract all markdown links
grep -rn "\[.*\](.*)" . --include="*.md" | grep -E "(steering|best-practices|knowledge-base)"

# Check if file exists
test -f "path/to/file.md" && echo "EXISTS" || echo "BROKEN"

# Count incoming references to a file
grep -r "filename.md" . --include="*.md" | wc -l
```

---

## See Also

- **Cross-Reference Update Guide**: [UPDATE-GUIDE.md](./UPDATE-GUIDE.md) - How to update links after consolidation
- **Workspace Governance**: [workspace-governance.md](./workspace-governance.md) - Workspace organization rules
- **Operations Guide**: [operations.md](./operations.md) - Operational procedures
