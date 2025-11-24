---
inclusion: always
---

# Cross-Reference Update Guide

**Purpose**: Guide AI assistants through updating documentation links after file consolidation.

**Scope**: Markdown files in `.kiro/steering/`, `best-practices/`, `knowledge-base/`, `templates/`, `checklists/`, `style-guides/`, `operations/`, and `projects/*/docs/`.

**When to use**: After consolidating multiple documentation files into a single file, update all references across the workspace to point to the new consolidated path.

## Quick Summary

1. **Map** old paths to new consolidated paths
2. **Search** for all references to old paths
3. **Update** references with new paths
4. **Verify** all links work correctly
5. **Track** changes for audit trail
6. **Validate** no regressions introduced

---

## Step 1: Create Reference Mapping

Create a mapping document listing all old file paths and their new consolidated paths.

**Actions**:

1. List all files being consolidated
2. Identify the new consolidated file path
3. Document why consolidation occurred
4. Create mapping table: Old Path → New Path
5. Save as `.kiro/steering/CONSOLIDATION-MAPPING.md`

**Example mapping**:

| Old Path | New Path | Reason |
|----------|----------|--------|
| `.kiro/steering/typescript-steering.md` | `.kiro/steering/language-steering.md` | Consolidated language-specific guidance |
| `.kiro/steering/python-steering.md` | `.kiro/steering/language-steering.md` | Consolidated language-specific guidance |
| `.kiro/steering/rust-steering.md` | `.kiro/steering/language-steering.md` | Consolidated language-specific guidance |

**Mapping document template**:

```markdown
# Consolidation Mapping


**Date**: [YYYY-MM-DD]
**Consolidation**: [Old files] → [New file]
**Rationale**: [Why consolidation occurred]

| Old Path | New Path | Status |
|----------|----------|--------|
| path/to/old1.md | path/to/new.md | ✓ Consolidated |
| path/to/old2.md | path/to/new.md | ✓ Consolidated |

**Content Preserved**: [What was kept from old files]
**Detailed Info**: [Where to find comprehensive guidance]
```

---

## Step 2: Search for All References

Find all references to old file paths across documentation.

**Search scope**: `.kiro/steering/`, `best-practices/`, `knowledge-base/`, `templates/`, `checklists/`, `style-guides/`, `operations/`, `projects/*/docs/`

**Search commands**:

```bash
# Find all references to old file

grep -rn "old-filename.md" . --include="*.md"

# Find with context (2 lines before/after)
grep -rn -B2 -A2 "old-filename.md" . --include="*.md"

# Find in specific directories
grep -rn "old-filename.md" .kiro/steering best-practices --include="*.md"
```

**Record for each reference found**:

- File path (where reference is)
- Line number
- Link text (visible text)
- Link target (the path being referenced)
- Context (surrounding text)

**Search patterns to try**:

| Pattern | Purpose |
|---------|---------|
| `old-filename.md` | Exact filename |
| `../steering/old-filename.md` | Relative path |
| `](.*old-filename.md)` | Markdown links only |
| `old1\|old2\|old3` | Multiple old paths |

---

## Step 3: Update References

Replace old paths with new paths while maintaining link integrity.

**Before updating**:

- [ ] Backup all files being modified
- [ ] Verify old path is correct
- [ ] Verify new path is correct
- [ ] Plan for relative path adjustments

**Update methods**:

**Manual (safer for small changes)**:

```bash
# In text editor: Find and replace

# Old: old-filename.md
# New: new-filename.md
# Review each match before replacing
```

**Automated (faster for large changes)**:

```bash
# Replace in single file

sed -i 's|old-filename\.md|new-filename.md|g' file.md

# Replace in all markdown files
find . -name "*.md" -type f -exec sed -i 's|old-filename\.md|new-filename.md|g' {} \;

# Replace with backup (safer)
find . -name "*.md" -type f -exec sed -i.bak 's|old-filename\.md|new-filename.md|g' {} \;
```

**Common update patterns**:

| Scenario | Before | After | Notes |
|----------|--------|-------|-------|
| Simple path | `[text](../../.kiro/steering/old.md)` | `[text](../../.kiro/steering/new.md)` | Same directory, no adjustment needed |
| With anchor | `[text](../../.kiro/steering/old.md#section)` | `[text](../../.kiro/steering/new.md#section)` | Preserve anchor if it exists in new file |
| Multiple refs | `[A](old.md) [B](old.md)` | `[A](new.md) [B](new.md)` | Update all occurrences in file |
| Different dir | `[text](../old/file.md)` | `[text](../new/file.md)` | Adjust relative path if new file location differs |

**Safety checks**:

- [ ] Link syntax is valid: `[text](path)`
- [ ] Relative paths are correct (count `../` levels)
- [ ] Anchor links exist in new file (if present)
- [ ] No unintended replacements occurred

---

## Step 4: Verify Updates

Ensure all updated links work and no broken links were introduced.

**Verification checklist**:

- [ ] Target files exist
- [ ] Relative paths resolve correctly
- [ ] Anchor links exist in target files
- [ ] Link syntax is valid
- [ ] No unintended replacements occurred
- [ ] File formatting is preserved

**Verification commands**:

```bash
# Check if target file exists

test -f "path/to/file.md" && echo "EXISTS" || echo "BROKEN"

# Find all markdown links in a file
grep -o '\[.*\](.*\.md)' file.md

# Verify all links in directory
for file in $(find . -name "*.md" -type f); do
  grep -o '\[.*\](.*\.md)' "$file" | while read link; do
    path=$(echo "$link" | sed 's/.*(\(.*\)).*/\1/')
    if [ ! -f "$path" ]; then
      echo "BROKEN: $file -> $path"
    fi
  done
done
```

**Common verification issues**:

| Issue | Cause | Fix |
|-------|-------|-----|
| Broken link | Target file doesn't exist | Verify new file was created; update path if needed |
| Wrong relative path | Incorrect `../` count | Count directory levels; adjust `../` accordingly |
| Anchor not found | Anchor doesn't exist in new file | Check new file for matching section; update anchor name |
| Syntax error | Malformed markdown link | Verify format: `[text](path)` with no spaces |

---

## Step 5: Track Changes

Document all changes for audit trail and rollback capability.

**Create change log** (save as `.kiro/logs/UPDATE-[DATE].md`):

```markdown
# Cross-Reference Update Log


**Date**: [YYYY-MM-DD]
**Consolidation**: [Old files] → [New file]
**Updater**: [Name/AI Assistant]

## Summary

- Total files updated: [X]
- Total references changed: [X]
- Broken links found: [X]
- Status: [PASS / FAIL / WARNINGS]

## Files Updated

| File | Changes | Status |
|------|---------|--------|
| path/to/file.md | 3 refs updated | ✓ Verified |
| path/to/file2.md | 2 refs updated | ✓ Verified |

## Changes by File

### File: path/to/file.md

**Line 12**: Updated reference

```text
Before: [text](../../.kiro/steering/old.md)
After:  [text](../../.kiro/steering/new.md)
```

**Line 45**: Updated reference

```text
Before: [text](../../.kiro/steering/old.md)
After:  [text](../../.kiro/steering/new.md)
```

## Verification

- Total links checked: [X]
- Valid links: [X]
- Broken links: [X]

## Issues Found

[List any issues]

## Rollback

If needed:

1. `git revert [commit-hash]`
2. Restore from backup: [backup-location]
3. Re-run verification

**Git tracking**:

```bash
# See what changed
git diff --name-only
git diff file.md

# Commit with clear message
git commit -m "Update cross-references: old-file.md → new-file.md

- Updated 15 references across 8 files
- All links verified
- See logs/UPDATE-[DATE].md for details"
```

---

## Step 6: Final Validation

Perform comprehensive validation to ensure all updates are complete and correct.

**Validation checklist**:

- [ ] All old paths have been updated
- [ ] No old paths remain in documentation
- [ ] All new paths are correct
- [ ] All links are valid
- [ ] No broken links introduced
- [ ] No unintended changes made
- [ ] File formatting preserved
- [ ] Audit trail complete

**Validation commands**:

```bash
# Search for any remaining old paths

grep -rn "old-filename.md" . --include="*.md"

# If no results, all old paths have been updated

# Verify new paths exist
test -f "path/to/new-file.md" && echo "✓ New file exists"

# Check for broken links (if markdown-link-check installed)
find . -name "*.md" -type f -exec markdown-link-check {} \;
```

**Compare with mapping**:

1. Open `.kiro/steering/CONSOLIDATION-MAPPING.md`
2. For each old path in mapping:
   - Search for remaining references: `grep -rn "old-path.md" .`
   - Should find 0 results (all updated)
3. For each new path in mapping:
   - Verify file exists: `test -f "new-path.md"`
   - Should return success

**Check for regressions**:

- Verify no new broken links introduced
- Verify existing valid links still work
- Ensure no unintended changes made
- Validate file formatting is preserved

---

## Common Issues and Solutions

| Issue | Cause | Solution |
|-------|-------|----------|
| **Broken link after update** | Target file doesn't exist or path is wrong | Verify new file exists; check relative path levels; test with `test -f "path"` |
| **Anchor link broken** | Anchor doesn't exist in new file | Check new file for matching section; update anchor name if needed |
| **Missed references** | Search pattern didn't match all variations | Search again with different patterns; check for path variations |
| **Unintended replacements** | Search pattern too broad | Use precise patterns; search for exact paths, not just filenames; review each match |
| **Relative path wrong** | Incorrect `../` count | Count directory levels from current file to workspace root; adjust accordingly |
| **Multiple old paths in same file** | Need to update multiple references | Update each individually; verify each separately; use find/replace carefully |

---

## Workflow by Scope

**Quick update** (15-30 min for small consolidations):

1. Create mapping (2 min)
2. Search for references (3 min)
3. Update references (5 min)
4. Verify updates (3 min)
5. Track changes (2 min)

**Full update** (1-2 hours for large consolidations):

1. Create mapping (5 min)
2. Search for references (15 min)
3. Update references (30 min)
4. Verify updates (20 min)
5. Track changes (10 min)
6. Final validation (10 min)

**Automated update** (if scripted):

1. Create update script
2. Run on all files
3. Generate change log
4. Verify results
5. Commit changes

---

## Quick Reference: Commands

```bash
# Find all references to old file

grep -rn "old-filename.md" . --include="*.md"

# Find with context
grep -rn -B2 -A2 "old-filename.md" . --include="*.md"

# Replace in single file
sed -i 's|old-filename\.md|new-filename.md|g' file.md

# Replace in all markdown files
find . -name "*.md" -type f -exec sed -i 's|old-filename\.md|new-filename.md|g' {} \;

# Replace with backup
find . -name "*.md" -type f -exec sed -i.bak 's|old-filename\.md|new-filename.md|g' {} \;

# Check if file exists
test -f "path/to/file.md" && echo "EXISTS" || echo "BROKEN"

# See git changes
git diff --name-only
git diff file.md
```

---

## AI Assistant Decision Tree

**When asked to update cross-references**:

1. **Do I have a mapping?**
   - No → Create mapping document first (Step 1)
   - Yes → Proceed to search

2. **Have I found all references?**
   - No → Run search commands (Step 2)
   - Yes → Proceed to update

3. **Are updates complete?**
   - No → Update references (Step 3)
   - Yes → Proceed to verify

4. **Are all links valid?**
   - No → Fix broken links (Step 4)
   - Yes → Proceed to track

5. **Is audit trail complete?**
   - No → Create change log (Step 5)
   - Yes → Proceed to final validation

6. **Is final validation passed?**
   - No → Fix issues (Step 6)
   - Yes → Complete; commit changes

---

## See Also

- **Validation Guide**: [VALIDATION-GUIDE.md](./VALIDATION-GUIDE.md) - Validate links after consolidation
- **Workspace Governance**: [workspace-governance.md](./workspace-governance.md) - Workspace organization rules
- **Operations Guide**: [operations.md](./operations.md) - Operational procedures
