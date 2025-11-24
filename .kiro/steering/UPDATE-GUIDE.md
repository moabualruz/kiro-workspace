# Cross-Reference Update Guide

**Purpose**: Document the manual process for updating references after consolidation to ensure all links point to new consolidated file paths.

**Scope**: Applies to all markdown files in `.kiro/steering/`, `best-practices/`, `knowledge-base/`, `templates/`, `checklists/`, `style-guides/`, and `operations/` directories.

---

## Overview

This guide provides step-by-step instructions for manually updating documentation links and references after files have been consolidated. The update process ensures:

- **Reference Mapping**: Old file paths are mapped to new consolidated paths
- **Comprehensive Search**: All references to old paths are found across all documentation
- **Safe Updates**: References are updated without breaking links or introducing errors
- **Verification**: All updated links are verified to work correctly
- **Audit Trail**: All changes are documented for tracking and rollback if needed

---

## Step 1: Create Reference Mapping

### Objective

Create a comprehensive mapping of old file paths to new consolidated file paths.

### Process

1. **Identify consolidation groups**:
   - List all files being consolidated
   - Identify the new consolidated file path
   - Document the consolidation decision

2. **Create mapping table**:
   - Old file path → New file path
   - Include all source files in each consolidation
   - Example:
     ```
     Old Path                                    → New Path
     .kiro/steering/typescript-steering.md       → .kiro/steering/language-steering.md
     .kiro/steering/python-steering.md           → .kiro/steering/language-steering.md
     .kiro/steering/rust-steering.md             → .kiro/steering/language-steering.md
     .kiro/steering/kotlin-steering.md           → .kiro/steering/language-steering.md
     .kiro/steering/java-steering.md             → .kiro/steering/language-steering.md
     .kiro/steering/go-steering.md               → .kiro/steering/language-steering.md
     .kiro/steering/php-steering.md              → .kiro/steering/language-steering.md
     ```

3. **Document consolidation rationale**:
   - Why these files were consolidated
   - What content was preserved
   - Where detailed information can be found
   - Any special considerations

4. **Create mapping document**:
   - Save as `.kiro/steering/CONSOLIDATION-MAPPING.md`
   - Include all mappings
   - Include rationale for each consolidation
   - Include date and version information

### Mapping Document Template

```markdown
# Consolidation Mapping

**Date**: [YYYY-MM-DD]
**Version**: [Version number]
**Consolidator**: [Name/AI Assistant]

## Consolidation Groups

### Group 1: Language-Specific Steering Files

**Rationale**: Consolidate language-specific guidance into single document with quick reference table

| Old Path | New Path | Status |
|----------|----------|--------|
| .kiro/steering/typescript-steering.md | .kiro/steering/language-steering.md | ✓ Consolidated |
| .kiro/steering/python-steering.md | .kiro/steering/language-steering.md | ✓ Consolidated |
| .kiro/steering/rust-steering.md | .kiro/steering/language-steering.md | ✓ Consolidated |
| .kiro/steering/kotlin-steering.md | .kiro/steering/language-steering.md | ✓ Consolidated |
| .kiro/steering/java-steering.md | .kiro/steering/language-steering.md | ✓ Consolidated |
| .kiro/steering/go-steering.md | .kiro/steering/language-steering.md | ✓ Consolidated |
| .kiro/steering/php-steering.md | .kiro/steering/language-steering.md | ✓ Consolidated |

**Content Preserved**: All language-specific patterns, conventions, and best practices
**Detailed Information**: See [language-steering.md](./language-steering.md), [style-guides/](../../style-guides/), and [knowledge-base/](../../knowledge-base/) directories

### Group 2: Quality Standards Files

**Rationale**: Consolidate quality-related guidance into single document

| Old Path | New Path | Status |
|----------|----------|--------|
| .kiro/steering/code-quality-standards.md | .kiro/steering/quality-standards.md | Consolidated |
| .kiro/steering/naming-conventions.md | .kiro/steering/quality-standards.md | Consolidated |
| .kiro/steering/testing-strategies.md | .kiro/steering/quality-standards.md | Consolidated |
| .kiro/steering/test-failure-handling.md | .kiro/steering/quality-standards.md | Consolidated |

**Content Preserved**: All code quality, naming, testing, and failure handling guidance
**Detailed Information**: See best-practices/code-quality/ and best-practices/testing/ directories

[Additional consolidation groups...]
```

---

## Step 2: Search for All References

### Objective

Find all references to old file paths across all documentation files.

### Process

1. **Identify search scope**:
   - Search in: `.kiro/steering/`, `best-practices/`, `knowledge-base/`, `templates/`, `checklists/`, `style-guides/`, `operations/`, `projects/*/docs/`
   - Include: All `.md` files
   - Exclude: Binary files, images, archives

2. **Search for each old path**:
   - Use exact filename matching
   - Include relative path variations
   - Document all occurrences

3. **Record search results**:
   - File path (where reference is found)
   - Line number (where reference appears)
   - Link text (visible text in markdown)
   - Link target (the old path being referenced)
   - Context (surrounding text for verification)

4. **Create reference inventory**:
   ```
   Old Path: .kiro/steering/typescript-steering.md
   
   References Found:
   - File: .kiro/steering/language-steering.md
     Line: 45
     Link: [TypeScript Guide](../../style-guides/typescript.md)
     Context: "For TypeScript-specific patterns, see [TypeScript Guide]"
   
   - File: best-practices/code-quality/formatting-standard.md
     Line: 12
     Link: [TypeScript Steering](../../.kiro/steering/language-steering.md)
     Context: "Refer to [TypeScript Steering] for language conventions"
   
   - File: knowledge-base/typescript/patterns.md
     Line: 8
     Link: [Steering Guide](../../.kiro/steering/language-steering.md)
     Context: "See [Steering Guide] for workspace standards"
   ```

### Tools

**Manual Search**:
- Use text editor find/replace with regex
- Search for exact filename
- Search for partial paths
- Manually review each result

**Automated Search**:
- Use grep or ripgrep:
  ```bash
  # Find all references to old file
  grep -rn "typescript-steering.md" . --include="*.md"
  
  # Find all references with context
  grep -rn -B2 -A2 "typescript-steering.md" . --include="*.md"
  
  # Find references in specific directories
  grep -rn "typescript-steering.md" .kiro/steering best-practices knowledge-base --include="*.md"
  ```

### Search Patterns

Search for these patterns to find all reference types:

| Pattern | Example | Purpose |
|---------|---------|---------|
| Exact filename | `language-steering.md` | Find consolidated references |
| Relative path | `../steering/language-steering.md` | Find relative references |
| Absolute path | `/steering/language-steering.md` | Find absolute references |
| In links | `](.*language-steering.md)` | Find markdown links |
| Old references | `typescript-steering\|python-steering\|rust-steering` | Find remaining old paths |

---

## Step 3: Update References Safely

### Objective

Replace old file paths with new consolidated file paths while maintaining link integrity.

### Process

1. **Prepare for updates**:
   - Create backup of all files being modified
   - Document current state
   - Prepare rollback plan

2. **Update each reference**:
   - Open the file containing the reference
   - Locate the exact line with the old path
   - Replace old path with new path
   - Verify link syntax is correct
   - Save the file

3. **Maintain link structure**:
   - Keep markdown link format intact: `[text](path)`
   - Preserve link text (don't change visible text)
   - Maintain relative path structure
   - Preserve anchor links if present

4. **Handle special cases**:
   - **Relative paths**: Adjust `../` levels if new file is in different location
   - **Anchor links**: Preserve `#section-name` anchors
   - **Multiple references**: Update all occurrences in same file
   - **Cross-references**: Update bidirectional links

### Update Examples

**Example 1: Simple Path Update**

```markdown
# Before
[TypeScript Guide](../../.kiro/steering/typescript-steering.md)

# After
[TypeScript Guide](../../.kiro/steering/language-steering.md)
```

**Example 2: Relative Path Adjustment**

```markdown
# Before (from .kiro/steering/typescript-steering.md)
[Style Guide](../../style-guides/typescript.md)

# After (from .kiro/steering/language-steering.md - same location)
[Style Guide](../../style-guides/typescript.md)
# No change needed - same relative path
```

**Example 3: With Anchor Link**

```markdown
# Before
[TypeScript Patterns](../../.kiro/steering/typescript-steering.md#typescript-patterns)

# After
[TypeScript Patterns](../../.kiro/steering/language-steering.md#typescript)
```

**Example 4: Multiple References in Same File**

```markdown
# Before
See [TypeScript Guide](../../.kiro/steering/typescript-steering.md) and 
[Python Guide](../../.kiro/steering/python-steering.md) for language-specific patterns.

# After
See [TypeScript Guide](../../.kiro/steering/language-steering.md) and 
[Python Guide](../../.kiro/steering/language-steering.md) for language-specific patterns.
```

### Tools

**Manual Update**:
- Use text editor find/replace
- Replace one file at a time
- Verify each change before saving
- Use undo if needed

**Automated Update**:
- Use sed or similar tools:
  ```bash
  # Replace in single file
  sed -i 's|typescript-steering\.md|language-steering.md|g' file.md
  
  # Replace in all files in directory
  find . -name "*.md" -type f -exec sed -i 's|typescript-steering\.md|language-steering.md|g' {} \;
  
  # Replace with backup
  find . -name "*.md" -type f -exec sed -i.bak 's|typescript-steering\.md|language-steering.md|g' {} \;
  ```

### Safety Checklist

Before updating each file:

- [ ] File is backed up
- [ ] Old path is correct
- [ ] New path is correct
- [ ] Link syntax will be valid after update
- [ ] Relative paths are correct
- [ ] Anchor links are preserved
- [ ] No unintended replacements will occur

---

## Step 4: Verify All Updates

### Objective

Ensure all updated links work correctly and no broken links were introduced.

### Process

1. **Verify each updated link**:
   - Check that target file exists
   - Check that path is correct
   - Check that link syntax is valid
   - Check that anchor links point to valid sections

2. **Test link resolution**:
   - Resolve relative paths to absolute paths
   - Verify resolved path matches target file
   - Check file permissions (readable)
   - Verify file is not empty

3. **Check for broken links**:
   - Identify any links that don't resolve
   - Identify any malformed link syntax
   - Identify any incorrect relative paths
   - Document all issues found

4. **Verify no unintended changes**:
   - Check that only intended references were updated
   - Verify no accidental replacements occurred
   - Check that file content is otherwise unchanged
   - Verify formatting is preserved

### Verification Examples

**Example 1: Verify Relative Path**

```
File: best-practices/code-quality/formatting-standard.md
Link: [Language Guide](../../.kiro/steering/language-steering.md)

Resolution:
- Current file: best-practices/code-quality/formatting-standard.md
- Go up 2 levels: best-practices/
- Go to: .kiro/steering/language-steering.md
- Resolved path: .kiro/steering/language-steering.md
- File exists: ✓ YES
- Status: ✓ VALID
```

**Example 2: Verify Anchor Link**

```
File: knowledge-base/typescript/patterns.md
Link: [TypeScript Patterns](../../.kiro/steering/language-steering.md#typescript-patterns)

Resolution:
- Target file: .kiro/steering/language-steering.md
- File exists: ✓ YES
- Anchor section: #typescript-patterns
- Section exists: ✓ YES
- Status: ✓ VALID
```

**Example 3: Identify Broken Link**

```
File: templates/domain/entity.md
Link: [Quality Standards](../../.kiro/steering/quality-standards.md)

Resolution:
- Target file: .kiro/steering/quality-standards.md
- File exists: ✗ NO
- Status: ✗ BROKEN
- Action: Check if file was created; if not, update to correct path
```

### Tools

**Manual Verification**:
- Open each file in editor
- Check that links resolve correctly
- Verify target files exist
- Test links in markdown preview

**Automated Verification**:
- Use markdown link checker:
  ```bash
  # Check links in markdown files
  markdown-link-check file.md
  
  # Check all markdown files
  find . -name "*.md" -type f -exec markdown-link-check {} \;
  ```

- Use custom script:
  ```bash
  # Verify relative paths
  for file in $(find . -name "*.md" -type f); do
    grep -o '\[.*\](.*\.md)' "$file" | while read link; do
      path=$(echo "$link" | sed 's/.*(\(.*\)).*/\1/')
      if [ ! -f "$path" ]; then
        echo "BROKEN: $file -> $path"
      fi
    done
  done
  ```

### Verification Checklist

- [ ] All updated links verified
- [ ] All target files exist
- [ ] All relative paths resolve correctly
- [ ] All anchor links point to valid sections
- [ ] No broken links introduced
- [ ] No unintended changes made
- [ ] File formatting preserved
- [ ] All changes documented

---

## Step 5: Track Changes

### Objective

Create comprehensive audit trail of all changes made during update process.

### Process

1. **Document each file updated**:
   - File path
   - Number of references changed
   - Old paths replaced
   - New paths used
   - Verification status

2. **Record change details**:
   - Line numbers of changes
   - Before/after content
   - Reason for change
   - Verification result

3. **Create change log**:
   - Timestamp of changes
   - Who made changes (name/AI Assistant)
   - What was changed
   - Why it was changed
   - Verification status

4. **Maintain audit trail**:
   - Save change log in version control
   - Include in commit message
   - Reference consolidation mapping
   - Enable rollback if needed

### Change Log Template

```markdown
# Cross-Reference Update Log

**Date**: [YYYY-MM-DD]
**Consolidation**: [Old files] → [New file]
**Updater**: [Name/AI Assistant]
**Status**: [In Progress / Complete]

## Summary

- Total files updated: [X]
- Total references changed: [X]
- Broken links found: [X]
- Verification status: [PASS / FAIL / WARNINGS]

## Files Updated

| File | Old References | New References | Status | Notes |
|------|---|---|---|---|
| path/to/file.md | 3 | 3 | ✓ Verified | All links updated and verified |
| path/to/file2.md | 2 | 2 | ✓ Verified | Relative paths adjusted |
| path/to/file3.md | 1 | 1 | ⚠ Warning | Anchor link needs review |

## Changes Made

### File: best-practices/code-quality/formatting-standard.md

**Line 12**: Updated TypeScript reference
```
Before: [TypeScript Steering](../../.kiro/steering/typescript-steering.md)
After:  [TypeScript Steering](../../.kiro/steering/language-steering.md)
Status: ✓ Verified
```

**Line 45**: Updated Python reference
```
Before: [Python Steering](../../.kiro/steering/python-steering.md)
After:  [Python Steering](../../.kiro/steering/language-steering.md)
Status: ✓ Verified
```

### File: knowledge-base/typescript/patterns.md

**Line 8**: Updated steering reference
```
Before: [Steering Guide](../../.kiro/steering/typescript-steering.md)
After:  [Steering Guide](../../.kiro/steering/language-steering.md)
Status: ✓ Verified
```

### File: .kiro/steering/language-steering.md

**Line 15**: Added cross-reference to style guides
```
Before: (no reference)
After:  [style-guides/](../../style-guides/)
Status: ✓ Verified
```

## Verification Results

- Total links checked: [X]
- Valid links: [X]
- Broken links: [X]
- Warnings: [X]

## Issues Found

[List any issues encountered during update]

## Rollback Information

If rollback is needed:
1. Revert changes in version control
2. Restore from backup
3. Re-run validation to confirm

**Backup Location**: [Path to backup]
**Backup Date**: [Date]

## Sign-Off

- [ ] All changes verified
- [ ] No broken links introduced
- [ ] Audit trail complete
- [ ] Ready for deployment
```

### Change Tracking Tools

**Git Tracking**:
- Use git diff to see changes:
  ```bash
  git diff --name-only
  git diff file.md
  ```

- Create meaningful commit messages:
  ```bash
  git commit -m "Update cross-references: typescript-steering.md → language-steering.md"
  ```

**Manual Tracking**:
- Create change log file
- Document each change
- Save with timestamp
- Include in version control

---

## Step 6: Final Validation

### Objective

Perform comprehensive final validation to ensure all updates are complete and correct.

### Process

1. **Run full validation**:
   - Use VALIDATION-GUIDE.md process
   - Check all markdown files
   - Verify all links
   - Identify any remaining issues

2. **Compare with mapping**:
   - Verify all old paths have been updated
   - Check that no old paths remain
   - Confirm all new paths are used
   - Identify any missed references

3. **Check for regressions**:
   - Verify no new broken links introduced
   - Check that existing valid links still work
   - Ensure no unintended changes made
   - Validate file integrity

4. **Generate final report**:
   - Document all findings
   - List any remaining issues
   - Provide recommendations
   - Sign off on completion

### Final Validation Checklist

- [ ] All old paths have been updated
- [ ] No old paths remain in documentation
- [ ] All new paths are correct
- [ ] All links are valid
- [ ] No broken links introduced
- [ ] No unintended changes made
- [ ] File formatting preserved
- [ ] Audit trail complete
- [ ] Change log documented
- [ ] Ready for deployment

---

## Common Update Issues and Solutions

### Issue 1: Incorrect Relative Path After Update

**Problem**:
```markdown
# Before (in .kiro/steering/typescript-steering.md)
[Guide](../../style-guides/typescript.md)

# After (in .kiro/steering/language-steering.md - same location)
[Guide](../../style-guides/typescript.md)  # Still correct!
```

**Solution**:
- If new file is in same directory, relative paths don't change
- If new file is in different directory, adjust `../` levels
- Test path resolution to verify correctness

### Issue 2: Multiple Old Paths in Same File

**Problem**:
```markdown
# Before
[TypeScript](../../.kiro/steering/typescript-steering.md)
[Python](../../.kiro/steering/python-steering.md)
[Rust](../../.kiro/steering/rust-steering.md)

# After - all consolidated to language-steering.md
[TypeScript](../../.kiro/steering/language-steering.md)
[Python](../../.kiro/steering/language-steering.md)
[Rust](../../.kiro/steering/language-steering.md)
```

**Solution**:
- Update each reference individually
- Verify each update separately
- Use find/replace carefully to avoid unintended changes
- All language-specific files now point to single consolidated file

### Issue 3: Anchor Links Need Updating

**Problem**:
```markdown
# Before
[TypeScript Patterns](../../.kiro/steering/typescript-steering.md#patterns)

# After - anchor updated to match new file structure
[TypeScript Patterns](../../.kiro/steering/language-steering.md#typescript)
```

**Solution**:
- Check if anchor sections exist in new consolidated file
- Update anchor names to match new file structure
- Verify anchor links point to valid sections in language-steering.md

### Issue 4: Missed References

**Problem**:
```
Old path: .kiro/steering/typescript-steering.md
References found: 5
References updated: 4
Missing: 1 reference not found
```

**Solution**:
- Search again with different patterns
- Check for variations (with/without .md, different paths)
- Manually review search results
- Update any missed references

### Issue 5: Unintended Replacements

**Problem**:
```markdown
# Before
The typescript-steering.md file contains patterns.

# After (unintended replacement)
The language-steering.md file contains patterns.
```

**Solution**:
- Use precise search patterns
- Search for exact paths, not just filenames
- Review each replacement before applying
- Use find/replace with confirmation

---

## Update Workflow

### Quick Update (15-30 minutes)

For small consolidations with few references:

1. **Step 1**: Create mapping (2 min)
2. **Step 2**: Search for references (3 min)
3. **Step 3**: Update references (5 min)
4. **Step 4**: Verify updates (3 min)
5. **Step 5**: Track changes (2 min)

### Full Update (1-2 hours)

For large consolidations with many references:

1. **Step 1**: Create mapping (5 min)
2. **Step 2**: Search for references (15 min)
3. **Step 3**: Update references (30 min)
4. **Step 4**: Verify updates (20 min)
5. **Step 5**: Track changes (10 min)
6. **Step 6**: Final validation (10 min)

### Automated Update (if scripted)

For continuous or batch updates:

1. Create update script
2. Run on all files
3. Generate change log
4. Verify results
5. Commit changes

---

## Update Checklist

Use this checklist to ensure complete and correct updates:

- [ ] Consolidation mapping created
- [ ] All old paths identified
- [ ] All references found
- [ ] All references updated
- [ ] All updates verified
- [ ] No broken links introduced
- [ ] No unintended changes made
- [ ] Change log created
- [ ] Audit trail complete
- [ ] Final validation passed
- [ ] Ready for deployment

---

## Tools and Resources

### Manual Update Tools

- **Text Editor**: VS Code with find/replace
- **File Explorer**: Navigate and verify files
- **Terminal**: Use grep and sed for searching/replacing

### Automated Update Tools

- **Markdown Link Checker**: Verify links after update
- **Sed/Awk**: Batch find and replace
- **Git**: Track changes and enable rollback

### Recommended Commands

```bash
# Find all references to old file
grep -rn "typescript-steering.md" . --include="*.md"

# Replace in single file
sed -i 's|typescript-steering\.md|language-steering.md|g' file.md

# Replace in all files
find . -name "*.md" -type f -exec sed -i 's|typescript-steering\.md|language-steering.md|g' {} \;

# Verify links after update
markdown-link-check file.md

# Check git diff
git diff --name-only
git diff file.md
```

---

## Next Steps

After completing updates:

1. **Review the change log**: Understand all changes made
2. **Run final validation**: Ensure all links work
3. **Commit changes**: Save to version control
4. **Deploy**: Make changes available to team
5. **Monitor**: Watch for any issues with new paths
6. **Document**: Update any related documentation

---

## See Also

- **Cross-Reference Validation Guide**: [VALIDATION-GUIDE.md](./VALIDATION-GUIDE.md)
- **Steering File Template**: [TEMPLATE.md](./TEMPLATE.md)
- **Workspace Governance**: [workspace-governance.md](./workspace-governance.md)
- **Operations Guide**: [operations.md](./operations.md)

---

**For questions or issues with updates, refer to the comprehensive guides in best-practices/ and knowledge-base/ directories.**
