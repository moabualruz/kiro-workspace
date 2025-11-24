# Documentation Maintenance and Expansion - Design

**Status**: DESIGN

**Date**: November 24, 2025

**Scope**: Technical design for consolidating steering files and implementing validation

---

## Overview

The workspace has 29 steering files that provide guidance to the AI assistant. This design consolidates them into 12 minimal files using a standard template and implements automated validation to maintain documentation integrity.

## Architecture

### Steering File Consolidation Plan

**Current**: 29 files → **Target**: 12 files (59% reduction)

**Consolidation Groups**:

| Group | Source Files | Target File | Content |
|-------|--------------|-------------|---------|
| Language | typescript, python, rust, kotlin, java, go, php (7) | `language-steering.md` | Quick reference for each language |
| Quality | code-quality-standards, naming-conventions, testing-strategies, test-failure-handling (4) | `quality-standards.md` | Code quality, naming, testing |
| Architecture | architecture-patterns, api-design-standards (2) | `architecture-standards.md` | Patterns, API design |
| Specification | specification-driven-development, spec-lifecycle-management (2) | `specification-process.md` | SDD methodology, lifecycle |
| Templates | boilerplates-templates, automatic-correction (2) | `templates-boilerplates.md` | Templates, correction process |
| Governance | workspace-rules, research-first-implementation, response-style (3) | `workspace-governance.md` | Rules, research-first, response style |
| Operations | command-logging, tech, steering-maintenance (3) | `operations.md` | Logging, tech stack, maintenance |
| Keep | security-compliance, white-labeling-standards, observability, rust-guidance (4) | N/A | Unchanged |

### Steering File Template

```markdown
# [Topic] Steering

**Purpose**: High-level guidance for [topic]. For comprehensive details, see [Comprehensive Guide](link).

## Core Principles

1. [Principle 1]
2. [Principle 2]
3. [Principle 3]

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| [Aspect 1] | [Standard] | [Comprehensive Guide Section] |
| [Aspect 2] | [Standard] | [Comprehensive Guide Section] |

## See Also

- [Comprehensive Guide](link)
- [Related Resources](link)

---

**For detailed guidance, examples, and implementation details, see the [Comprehensive Guide](link).**
```

## Manual Validation Process

### Cross-Reference Validation Guide

**Purpose**: Document how to manually validate all markdown links in documentation

**Steps**:

1. **Identify all markdown files**
   - List all `.md` files in documentation directories
   - Include: `.kiro/steering/`, `best-practices/`, `knowledge-base/`, `templates/`, etc.

2. **Extract all links from each file**
   - Find all markdown links: `[text](path)`
   - Record file path, line number, and link target

3. **Validate each link**
   - For relative links: resolve path and check if file exists
   - For absolute links: verify they point to valid locations
   - Record status: valid, broken, or circular

4. **Detect circular references**
   - Build reference graph: file A → file B → file C
   - Identify cycles: A → B → A
   - Report circular chains

5. **Identify orphaned files**
   - Find files with no incoming references
   - Determine if they should be linked or removed

6. **Generate validation report**
   - List all broken links with file and line number
   - List all circular references with chains
   - List all orphaned files
   - Provide suggestions for fixes

### Cross-Reference Update Process

**Purpose**: Document how to manually update references after consolidation

**Steps**:

1. **Create reference mapping**
   - List old file paths (being consolidated)
   - List new file paths (consolidated targets)
   - Create mapping: old → new

2. **Search for all references**
   - For each old file path, search all documentation files
   - Find all occurrences of the old path in links
   - Record file, line number, and context

3. **Update references**
   - Replace old path with new path in each file
   - Maintain link text and formatting
   - Preserve relative path structure

4. **Verify updates**
   - For each updated link, verify the target file exists
   - Check that link formatting is correct
   - Ensure no broken links were introduced

5. **Track changes**
   - Document each file that was updated
   - Record number of references changed per file
   - Create change log for audit trail

6. **Final validation**
   - Run full validation on all documentation
   - Confirm zero broken references
   - Verify all links work correctly

## Validation Report Template

**Purpose**: Document validation results for audit and tracking

**Format**:

```markdown
# Documentation Validation Report

**Date**: [Date]
**Validator**: [Name/AI Assistant]

## Summary

- Total files checked: [number]
- Total links checked: [number]
- Broken links found: [number]
- Circular references found: [number]
- Orphaned files found: [number]

## Broken Links

| File | Line | Link | Issue | Fix |
|------|------|------|-------|-----|
| path/to/file.md | 42 | ../old/path.md | File not found | Update to ../new/path.md |

## Circular References

| Chain | Files |
|-------|-------|
| A → B → A | file-a.md, file-b.md |

## Orphaned Files

| File | Reason |
|------|--------|
| path/to/unused.md | No incoming references |

## Recommendations

- [List of fixes needed]
```

## Cross-Reference Update Log

**Purpose**: Track all reference updates for audit trail

**Format**:

```markdown
# Cross-Reference Update Log

**Date**: [Date]
**Consolidation**: [Old files] → [New file]
**Updater**: [Name/AI Assistant]

## Files Updated

| File | Old References | New References | Status |
|------|---|---|---|
| path/to/file.md | 3 | 3 | ✓ Verified |

## Changes Made

- File A: Updated 5 references from `old/path.md` to `new/path.md`
- File B: Updated 2 references from `old/path.md` to `new/path.md`

## Verification

- All updated links verified: ✓
- No broken links introduced: ✓
- All target files exist: ✓
```

## Common Issues and Solutions

**Broken File References**:
- Issue: Link points to non-existent file
- Solution: Update link to correct file path or remove if file was deleted
- Example: `[Guide](../old/path.md)` → `[Guide](../new/path.md)`

**Circular References**:
- Issue: File A links to B, B links to C, C links back to A
- Solution: Remove one link in the cycle or restructure documentation
- Example: Remove link from C back to A, or create separate index file

**Orphaned Files**:
- Issue: File exists but no other files link to it
- Solution: Add link from index/navigation file or remove if obsolete
- Example: Add to navigation index or archive if no longer needed

**Incorrect Relative Paths**:
- Issue: Link uses wrong number of `../` levels
- Solution: Count directory levels and adjust path
- Example: `../../file.md` (wrong) → `../file.md` (correct)

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Validation Completeness

*For any* documentation directory, manual validation should check all markdown links and identify all broken references.

**Validates: Requirement 3**

### Property 2: Reference Update Consistency

*For any* cross-reference update operation, all references to a moved file should be updated consistently across all documentation files.

**Validates: Requirement 4**

### Property 3: Consolidation Preserves Content

*For any* set of files being consolidated, the consolidated result should contain all unique information from source files without loss.

**Validates: Requirement 1**

### Property 4: Template Consistency

*For any* steering file created from the template, the file should follow the template structure exactly.

**Validates: Requirement 2**

## Validation Checklist

**Before Consolidation**:
- [ ] All source files identified and listed
- [ ] Template structure reviewed and approved
- [ ] Consolidation plan documented
- [ ] Backup of original files created

**During Consolidation**:
- [ ] Content extracted from each source file
- [ ] Template applied to new consolidated file
- [ ] All information preserved (nothing lost)
- [ ] Links to comprehensive guides added
- [ ] File saved with correct name and location

**After Consolidation**:
- [ ] All old file references found
- [ ] All references updated to new file paths
- [ ] All updated links verified to work
- [ ] Validation report generated
- [ ] Update log created for audit trail
- [ ] Zero broken references confirmed

## Success Criteria

- Steering files reduced from 29 to 12 (59% reduction)
- All consolidation decisions documented
- Zero broken cross-references
- Validation script runs in under 30 seconds
- CI/CD integration working
- All steering files follow template
