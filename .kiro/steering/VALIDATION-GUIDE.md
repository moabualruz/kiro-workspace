# Cross-Reference Validation Guide

**Purpose**: Document the manual process for validating all markdown links in documentation to identify broken references, circular dependencies, and orphaned files.

**Scope**: Applies to all markdown files in `.kiro/steering/`, `best-practices/`, `knowledge-base/`, `templates/`, `checklists/`, `style-guides/`, and `operations/` directories.

---

## Overview

This guide provides step-by-step instructions for manually validating documentation links and references. The validation process identifies:

- **Broken Links**: References to files that don't exist
- **Circular References**: Chains where A → B → C → A
- **Orphaned Files**: Files with no incoming references
- **Malformed Links**: Incorrect markdown link syntax

---

## Step 1: Identify All Markdown Files

### Objective

Create a comprehensive list of all markdown files in the documentation directories.

### Process

1. **List all markdown files** in these directories:
   - `.kiro/steering/` - Steering documents
   - `best-practices/` - Best practice guides
   - `knowledge-base/` - Technical knowledge base
   - `templates/` - Code and documentation templates
   - `checklists/` - Development checklists
   - `style-guides/` - Coding standards
   - `operations/` - Operational procedures
   - `projects/*/docs/` - Project-specific documentation (if present)

2. **Record file information**:
   - Full file path (relative to workspace root)
   - File size (optional, for tracking)
   - Last modified date (optional, for tracking)

3. **Create a file inventory**:
   ```
   .kiro/steering/TEMPLATE.md
   .kiro/steering/language-steering.md
   .kiro/steering/quality-standards.md
   best-practices/code-quality/formatting-standard.md
   best-practices/code-quality/linting-standard.md
   knowledge-base/rust/module-organization.md
   ...
   ```

### Tools

- **Manual**: Use file explorer or terminal commands
- **Automated**: Use `find` command:
  ```bash
  find . -name "*.md" -type f | grep -E "(steering|best-practices|knowledge-base|templates|checklists|style-guides|operations)" | sort
  ```

---

## Step 2: Extract All Links from Each File

### Objective

Identify all markdown links in each file and record their targets.

### Markdown Link Format

Markdown links follow this pattern:
```markdown
[link text](path/to/file.md)
[link text](../relative/path.md)
[link text](https://external-url.com)
```

### Process

1. **Open each markdown file**

2. **Find all markdown links** using this regex pattern:
   ```regex
   \[([^\]]+)\]\(([^)]+)\)
   ```
   This matches: `[text](path)`

3. **Record for each link**:
   - File path (where the link is located)
   - Line number (where the link appears)
   - Link text (the visible text)
   - Link target (the URL or path)
   - Link type (relative, absolute, external)

4. **Create a link inventory**:
   ```
   File: .kiro/steering/language-steering.md
   Line 45: [Rust Style Guide](../../style-guides/rust.md)
   Line 48: [Python Style Guide](../../style-guides/python.md)
   Line 51: [Best Practices](../../best-practices/code-quality/)
   
   File: best-practices/code-quality/formatting-standard.md
   Line 12: [Linting Standard](./linting-standard.md)
   Line 15: [Type Checking](./type-checking-standard.md)
   ```

### Tools

- **Manual**: Read each file and identify links
- **Automated**: Use grep or ripgrep:
  ```bash
  grep -rn "\[.*\](.*)" . --include="*.md" | grep -E "(steering|best-practices|knowledge-base)"
  ```

### Common Link Patterns

| Pattern | Example | Type |
|---------|---------|------|
| Relative path | `./file.md` | Relative |
| Parent directory | `../other/file.md` | Relative |
| Absolute path | `/absolute/path/file.md` | Absolute |
| External URL | `https://example.com` | External |
| Anchor link | `#section-name` | Internal |
| File + anchor | `./file.md#section` | Relative + anchor |

---

## Step 3: Validate Each Link

### Objective

Check that each link target exists and is accessible.

### Process for Relative Links

1. **Resolve the path**:
   - Start from the file containing the link
   - Apply relative path navigation (../, ./)
   - Calculate the absolute path

2. **Check file existence**:
   - Verify the target file exists in the workspace
   - Check file permissions (readable)
   - Verify file is not empty (optional)

3. **Record validation result**:
   - ✓ Valid: File exists and is accessible
   - ✗ Broken: File doesn't exist
   - ? Uncertain: Path is ambiguous or unclear

### Process for External Links

1. **Check URL format**:
   - Verify URL is properly formatted
   - Check protocol (http, https, ftp)
   - Verify domain is valid

2. **Optional: Verify accessibility**:
   - Ping the URL (if automation is available)
   - Check HTTP status code
   - Note: External links may be temporarily unavailable

3. **Record validation result**:
   - ✓ Valid: URL is properly formatted
   - ✗ Broken: URL is malformed
   - ? Uncertain: URL format is unclear

### Example Validation

```
File: .kiro/steering/language-steering.md
Line 45: [Rust Style Guide](../../style-guides/rust.md)
  Resolved path: style-guides/rust.md
  File exists: ✓ YES
  Status: ✓ VALID

Line 48: [Python Style Guide](../../style-guides/python.md)
  Resolved path: style-guides/python.md
  File exists: ✓ YES
  Status: ✓ VALID

Line 51: [Best Practices](../../best-practices/code-quality/)
  Resolved path: best-practices/code-quality/
  Directory exists: ✓ YES
  Status: ✓ VALID

Line 60: [Old Guide](../../old-steering/deprecated.md)
  Resolved path: old-steering/deprecated.md
  File exists: ✗ NO
  Status: ✗ BROKEN
```

### Tools

- **Manual**: Navigate to each file and verify existence
- **Automated**: Use file system commands:
  ```bash
  # Check if file exists
  test -f "path/to/file.md" && echo "EXISTS" || echo "BROKEN"
  
  # Check if directory exists
  test -d "path/to/directory" && echo "EXISTS" || echo "BROKEN"
  ```

---

## Step 4: Detect Circular References

### Objective

Identify chains where files reference each other in a cycle (A → B → C → A).

### Process

1. **Build a reference graph**:
   - Create a mapping of file → [files it references]
   - Example:
     ```
     file-a.md → [file-b.md, file-c.md]
     file-b.md → [file-c.md, file-d.md]
     file-c.md → [file-a.md]  ← Creates cycle!
     file-d.md → [file-e.md]
     ```

2. **Detect cycles**:
   - For each file, follow all reference chains
   - Check if any chain leads back to the starting file
   - Record the complete cycle path

3. **Classify cycles**:
   - **Direct cycle**: A → A (file references itself)
   - **Two-way cycle**: A → B → A
   - **Multi-way cycle**: A → B → C → A
   - **Indirect cycle**: A → B → C → D → A

4. **Record circular references**:
   ```
   Cycle 1: Direct
   - file-a.md → file-a.md
   
   Cycle 2: Two-way
   - file-b.md → file-c.md → file-b.md
   
   Cycle 3: Multi-way
   - file-d.md → file-e.md → file-f.md → file-d.md
   ```

### Example Detection

```
Reference Graph:
  architecture-standards.md → [quality-standards.md, security-compliance.md]
  quality-standards.md → [architecture-standards.md, code-quality/]
  security-compliance.md → [architecture-standards.md]

Cycle Detected:
  architecture-standards.md → quality-standards.md → architecture-standards.md
  
This is a two-way cycle that should be reviewed.
```

### Tools

- **Manual**: Trace references by hand (works for small graphs)
- **Automated**: Use graph analysis tools or scripts:
  ```bash
  # Simple cycle detection (requires programming)
  # Build adjacency list from links
  # Use depth-first search (DFS) to detect cycles
  ```

### When Cycles Are Acceptable

Some cycles are acceptable and expected:

- ✓ **See Also sections**: Cross-references between related documents
- ✓ **Bidirectional links**: A links to B, B links back to A (for navigation)
- ✓ **Hub-and-spoke**: Central document links to many, many link back

### When Cycles Are Problems

- ✗ **Circular dependencies**: A requires B, B requires A (architectural issue)
- ✗ **Unintended cycles**: Created by mistake during consolidation
- ✗ **Deep cycles**: Long chains that are hard to follow

---

## Step 5: Identify Orphaned Files

### Objective

Find files that have no incoming references from other documentation files.

### Process

1. **Create incoming reference map**:
   - For each file, count how many other files reference it
   - Example:
     ```
     file-a.md: 5 incoming references
     file-b.md: 3 incoming references
     file-c.md: 0 incoming references ← ORPHANED
     file-d.md: 1 incoming reference
     ```

2. **Identify orphaned files**:
   - Files with 0 incoming references
   - Files that are not linked from any index or navigation

3. **Classify orphaned files**:
   - **Intentionally orphaned**: Standalone documents, not meant to be linked
   - **Accidentally orphaned**: Should be linked but aren't
   - **Deprecated**: Old files that should be removed

4. **Record orphaned files**:
   ```
   Orphaned Files:
   - best-practices/old-pattern.md (0 references)
   - knowledge-base/experimental/new-feature.md (0 references)
   - templates/deprecated/old-template.md (0 references)
   ```

### Example Identification

```
Incoming Reference Count:
  .kiro/steering/language-steering.md: 8 references
  .kiro/steering/quality-standards.md: 6 references
  .kiro/steering/TEMPLATE.md: 2 references
  best-practices/code-quality/formatting.md: 0 references ← ORPHANED
  knowledge-base/rust/patterns.md: 0 references ← ORPHANED
  templates/domain/entity.md: 0 references ← ORPHANED
```

### Tools

- **Manual**: Review each file and check if it's referenced
- **Automated**: Count incoming references:
  ```bash
  # For each file, count how many times it's referenced
  for file in $(find . -name "*.md" -type f); do
    count=$(grep -r "$(basename $file)" . --include="*.md" | wc -l)
    if [ $count -eq 0 ]; then
      echo "ORPHANED: $file"
    fi
  done
  ```

### Handling Orphaned Files

1. **Review the file**:
   - Is it still relevant?
   - Should it be linked from somewhere?
   - Is it deprecated?

2. **Take action**:
   - **Link it**: Add reference from appropriate index or navigation
   - **Archive it**: Move to archive directory if deprecated
   - **Delete it**: Remove if no longer needed
   - **Keep it**: If intentionally standalone

---

## Step 6: Generate Validation Report

### Objective

Create a comprehensive report documenting all validation findings.

### Report Structure

```markdown
# Documentation Validation Report

**Date**: [Date of validation]
**Validator**: [Name or AI Assistant]
**Scope**: [Directories validated]

## Executive Summary

- Total files checked: [number]
- Total links checked: [number]
- Broken links found: [number]
- Circular references found: [number]
- Orphaned files found: [number]
- Overall status: [PASS / FAIL / WARNINGS]

## Broken Links

| File | Line | Link Text | Link Target | Issue | Severity | Fix |
|------|------|-----------|-------------|-------|----------|-----|
| path/to/file.md | 42 | [Old Guide] | ../../old/guide.md | File not found | HIGH | Update to ../../new/guide.md |
| path/to/file.md | 87 | [Reference] | ../missing.md | File not found | HIGH | Create file or remove link |

## Circular References

| Type | Chain | Files | Severity | Recommendation |
|------|-------|-------|----------|-----------------|
| Two-way | A → B → A | file-a.md, file-b.md | MEDIUM | Review if intentional |
| Multi-way | A → B → C → A | file-a.md, file-b.md, file-c.md | MEDIUM | Consider restructuring |

## Orphaned Files

| File | Incoming References | Status | Recommendation |
|------|-------------------|--------|-----------------|
| best-practices/old-pattern.md | 0 | Deprecated | Archive or delete |
| knowledge-base/experimental.md | 0 | Intentional | Keep as standalone |
| templates/unused.md | 0 | Accidental | Link from index |

## Recommendations

1. **High Priority**:
   - Fix all broken links (prevents 404 errors)
   - Resolve unintended circular references

2. **Medium Priority**:
   - Review intentional circular references
   - Link orphaned files that should be discoverable

3. **Low Priority**:
   - Archive deprecated files
   - Clean up unused templates

## Validation Checklist

- [ ] All broken links identified
- [ ] All circular references documented
- [ ] All orphaned files reviewed
- [ ] Recommendations prioritized
- [ ] Report reviewed by maintainer
- [ ] Fixes scheduled and tracked
```

### Report Template

Use this template for your validation report:

```markdown
# Documentation Validation Report

**Date**: [YYYY-MM-DD]
**Validator**: [Name/AI Assistant]
**Scope**: Steering files, best practices, knowledge base, templates

## Summary

- Total files checked: [X]
- Total links checked: [X]
- Broken links found: [X]
- Circular references found: [X]
- Orphaned files found: [X]

## Broken Links

[Table with broken links]

## Circular References

[Table with circular references]

## Orphaned Files

[Table with orphaned files]

## Recommendations

[List of recommended fixes]
```

---

## Common Link Issues and How to Fix Them

### Issue 1: Incorrect Relative Path

**Problem**:
```markdown
[Guide](../../../old/path.md)  ← Too many ../ levels
```

**Solution**:
1. Count directory levels from current file to target
2. Adjust ../ count accordingly
3. Example:
   ```
   Current: .kiro/steering/language-steering.md
   Target: style-guides/rust.md
   
   From .kiro/steering/ to workspace root: 2 levels (.., ..)
   From workspace root to style-guides/: 1 level (style-guides/)
   
   Correct path: ../../style-guides/rust.md
   ```

### Issue 2: Broken File Reference

**Problem**:
```markdown
[Old Guide](../../old-steering/deprecated.md)  ← File doesn't exist
```

**Solution**:
1. Verify the file exists
2. If file was moved, update the path
3. If file was deleted, remove the link or create a redirect
4. Example:
   ```markdown
   [New Guide](../../.kiro/steering/language-steering.md)  ← Updated path
   ```

### Issue 3: Circular Reference

**Problem**:
```
file-a.md → file-b.md → file-a.md
```

**Solution**:
1. Determine if the cycle is intentional (navigation) or accidental
2. If accidental, remove one link in the cycle
3. If intentional, document it as a "See Also" section
4. Example:
   ```markdown
   ## See Also
   
   - [Related Document](./file-b.md)  ← Intentional cross-reference
   ```

### Issue 4: Orphaned File

**Problem**:
```
best-practices/old-pattern.md  ← No incoming references
```

**Solution**:
1. Determine if file is still relevant
2. If relevant, add link from appropriate index
3. If deprecated, archive or delete
4. Example:
   ```markdown
   ## Related Resources
   
   - [Old Pattern](../../best-practices/old-pattern.md)  ← Now linked
   ```

### Issue 5: Malformed Link Syntax

**Problem**:
```markdown
[Guide] (../../guide.md)  ← Space between text and URL
[Guide](../../guide.md   ← Missing closing parenthesis
```

**Solution**:
1. Fix markdown syntax
2. Ensure no spaces between ] and (
3. Ensure all parentheses are balanced
4. Example:
   ```markdown
   [Guide](../../guide.md)  ← Correct syntax
   ```

---

## Validation Workflow

### Quick Validation (5-10 minutes)

For quick checks of specific files:

1. Open the file in an editor
2. Manually check each link
3. Verify files exist
4. Note any issues

### Full Validation (30-60 minutes)

For comprehensive validation of all documentation:

1. **Step 1**: Identify all markdown files (5 min)
2. **Step 2**: Extract all links (10 min)
3. **Step 3**: Validate each link (10 min)
4. **Step 4**: Detect circular references (5 min)
5. **Step 5**: Identify orphaned files (5 min)
6. **Step 6**: Generate report (5 min)

### Automated Validation (if scripted)

For continuous validation:

1. Create a validation script
2. Run on every commit or scheduled
3. Generate automated report
4. Alert on new issues

---

## Validation Checklist

Use this checklist to ensure complete validation:

- [ ] All markdown files identified and listed
- [ ] All links extracted from each file
- [ ] Each link validated for existence
- [ ] Circular references detected and documented
- [ ] Orphaned files identified and classified
- [ ] Validation report generated
- [ ] Broken links documented with fixes
- [ ] Circular references reviewed for intent
- [ ] Orphaned files reviewed for relevance
- [ ] Recommendations prioritized
- [ ] Report reviewed by maintainer
- [ ] Fixes scheduled and tracked

---

## Tools and Resources

### Manual Validation Tools

- **Text Editor**: VS Code with markdown preview
- **File Explorer**: Navigate and verify file existence
- **Terminal**: Use grep, find, and other CLI tools

### Automated Validation Tools

- **Markdown Link Checker**: Check links in markdown files
- **Graph Analysis**: Detect cycles in reference graphs
- **File Inventory**: Generate lists of files and references

### Recommended Commands

```bash
# Find all markdown files
find . -name "*.md" -type f | sort

# Find all markdown links
grep -rn "\[.*\](.*)" . --include="*.md"

# Check if file exists
test -f "path/to/file.md" && echo "EXISTS" || echo "BROKEN"

# Count incoming references
grep -r "filename.md" . --include="*.md" | wc -l
```

---

## Next Steps

After completing validation:

1. **Review the report**: Understand all findings
2. **Prioritize fixes**: Address high-severity issues first
3. **Fix broken links**: Update or remove broken references
4. **Resolve cycles**: Review and fix unintended circular references
5. **Link orphaned files**: Add references to discoverable files
6. **Re-validate**: Run validation again to confirm fixes
7. **Document changes**: Record all changes made

---

## See Also

- **Cross-Reference Update Guide**: [UPDATE-GUIDE.md](./UPDATE-GUIDE.md)
- **Steering File Template**: [TEMPLATE.md](./TEMPLATE.md)
- **Workspace Governance**: [workspace-governance.md](./workspace-governance.md)
- **Operations Guide**: [operations.md](./operations.md)

---

**For questions or issues with validation, refer to the comprehensive guides in best-practices/ and knowledge-base/ directories.**
