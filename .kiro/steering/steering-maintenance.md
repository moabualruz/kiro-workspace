---
inclusion: manual
title: Steering Document Maintenance Guide
description: Guidelines for maintaining and updating steering documents when workspace changes
version: 1.0.0
---

# Steering Document Maintenance Guide

## Overview

This document provides guidelines for maintaining steering documents when new files, folders, or resources are added to the workspace. This steering document is **ONLY** activated when the user explicitly requests to update steering documents.

## Activation Trigger

**This document ONLY applies when the user says**:

- "Update the steering documents"
- "Check and update steering files"
- "Refresh steering documentation"
- "Sync steering with workspace changes"
- "Maintain steering documents"

**DO NOT apply this document for**:

- Regular development tasks
- Feature implementation
- Bug fixes
- General questions
- Any other requests

## Maintenance Workflow

### Step 1: Scan for New Content

When explicitly asked to update steering documents, scan these directories for new or changed content:

**Primary Directories**:

- `knowledge-base/` - New documentation or guides
- `best-practices/` - New best practice documents
- `templates/` - New code templates
- `boilerplates/` - New project boilerplates
- `style-guides/` - New style guides
- `checklists/` - New checklists
- `.kiro/specs/` - New spec examples

**What to Look For**:

- New subdirectories
- New markdown files
- New template categories
- New boilerplate frameworks
- New knowledge base topics

### Step 2: Identify Affected Steering Documents

Map new content to existing steering documents:

| New Content Location | Affected Steering Document |
|---------------------|---------------------------|
| `knowledge-base/architecture/` | `architecture-patterns.md` |
| `knowledge-base/patterns/` | `architecture-patterns.md` |
| `knowledge-base/observability/` | `observability.md` |
| `knowledge-base/real-time-communication/` | `observability.md` or new document |
| `knowledge-base/offline-first/` | `architecture-patterns.md` |
| `knowledge-base/testing/` | `testing-strategies.md` |
| `knowledge-base/databases/` | `architecture-patterns.md` or create new if substantial |
| `knowledge-base/messaging/` | `architecture-patterns.md` or create new if substantial |
| `knowledge-base/storage/` | `architecture-patterns.md` or create new if substantial |
| `knowledge-base/healthcare/` | `security-compliance.md` |
| `knowledge-base/workflows/` | `architecture-patterns.md` |
| `knowledge-base/specification-driven-development/` | `specification-driven-development.md` |
| `best-practices/architecture/` | `architecture-patterns.md` |
| `best-practices/security/` | `security-compliance.md` |
| `best-practices/testing/` | `testing-strategies.md` |
| `best-practices/api-design/` | `security-compliance.md` |
| `best-practices/performance/` | `architecture-patterns.md` or `observability.md` |
| `best-practices/white-labeling/` | `boilerplates-templates.md` |
| `best-practices/project-structures/` | `boilerplates-templates.md` |
| `templates/domain/` | `architecture-patterns.md`, `boilerplates-templates.md` |
| `templates/application/` | `architecture-patterns.md`, `boilerplates-templates.md` |
| `templates/infrastructure/` | `architecture-patterns.md`, `boilerplates-templates.md` |
| `templates/interfaces/` | `architecture-patterns.md`, `boilerplates-templates.md` |
| `templates/workflows/` | `architecture-patterns.md`, `boilerplates-templates.md` |
| `templates/ui-compositions/` | `architecture-patterns.md`, `boilerplates-templates.md` |
| `templates/legal/` | `security-compliance.md`, `boilerplates-templates.md` |
| `boilerplates/*/` | `boilerplates-templates.md` |
| `style-guides/` | `boilerplates-templates.md` |
| `checklists/` | `security-compliance.md`, `testing-strategies.md` |

### Step 3: Update Existing Steering Documents

For each affected steering document:

1. **Read the current document** to understand its structure
2. **Identify the appropriate section** for new content
3. **Add markdown links** to new resources using relative paths
4. **Maintain consistent formatting** with existing entries
5. **Update quick reference tables** if present
6. **Preserve existing content** - only add, don't remove

**Link Format**:

```markdown
[Display Name](../../path/to/file.md)
```

**Example Update**:

```markdown
## New Section (if needed)

**New Resource**: [Resource Name](../../knowledge-base/new-topic/resource.md)
- Description of resource
- When to use
- Key features
```

### Step 4: Determine if New Steering Document is Needed

Create a new steering document if:

**Criteria for New Document**:

- ✅ Topic has 5+ related files in knowledge base
- ✅ Topic doesn't fit naturally in existing documents
- ✅ Topic represents a distinct domain (e.g., DevOps, CI/CD, Deployment)
- ✅ Topic has its own best practices, templates, and guides
- ✅ Topic would make existing document too large (> 1000 lines)

**Don't Create New Document If**:

- ❌ Only 1-2 files for the topic
- ❌ Topic fits naturally in existing document
- ❌ Topic is a subtopic of existing document
- ❌ Would create redundancy

**Potential New Topics**:

- DevOps and CI/CD
- Deployment Strategies
- Database Management
- Message Queue Patterns
- Caching Strategies
- API Gateway Patterns
- Service Mesh
- Container Orchestration

### Step 5: Verify Coverage

**Ensure all new resources are linked** in appropriate steering documents:

- New knowledge base directories are covered
- New major sections are documented
- New steering documents are cross-referenced
- Significant new resources are accessible

### Step 6: Verify Cross-References

Ensure all steering documents properly cross-reference each other:

**Check**:

- Related Documentation sections are up-to-date
- New steering documents are linked from related documents
- Knowledge base index includes all steering documents
- No broken links

### Step 7: Report Changes

After updates, provide a summary:

```markdown
## Steering Document Updates

### Updated Documents
- [Document Name] - Added links to X new resources
- [Document Name] - Added new section for Y

### New Documents Created
- [New Document Name] - Covers Z topic

### Resources Added
- X new knowledge base articles
- Y new templates
- Z new boilerplates

### Recommendations
- Consider creating steering document for [Topic] if more resources are added
- [Document Name] is getting large, consider splitting into subtopics
```

## Steering Document Structure Template

When creating new steering documents, follow this structure:

```markdown
---
inclusion: always
title: [Topic Name]
description: [Brief description]
version: 1.0.0
---

# [Topic Name]

## Overview

[Brief introduction to the topic and when to use this guidance]

## Core Concepts

### [Concept 1]

**Guide**: [Link to knowledge base](../../knowledge-base/...)

**Key Points**:
- Point 1
- Point 2
- Point 3

**When to Use**:
- Use case 1
- Use case 2

**Best Practices**: [Link to best practices](../../best-practices/...)

### [Concept 2]

[Similar structure]

## Templates and Tools

**Available Templates**:
- [Template Name](../../templates/...) - Description

**Available Tools**:
- Tool 1 - Description
- Tool 2 - Description

## Best Practices

**Core Guidelines**:
- [Best Practice 1](../../best-practices/...)
- [Best Practice 2](../../best-practices/...)

## Checklists

**Available Checklists**:
- [Checklist Name](../../checklists/...)

## Related Documentation

- **[Related Steering 1]**: [Link](./related-steering-1.md)
- **[Related Steering 2]**: [Link](./related-steering-2.md)
- **[Knowledge Base]**: [Link](../../knowledge-base/...)

## Quick Reference

| Item | Description | Link |
|------|-------------|------|
| Resource 1 | Description | [Link](../../...) |
| Resource 2 | Description | [Link](../../...) |
```

## Maintenance Best Practices

### Consistency

**Maintain Consistent**:

- Link format: `[Display Name](../../relative/path.md)`
- Section structure across documents
- Heading levels (## for main sections, ### for subsections)
- List formatting (- for bullets, 1. for numbered)
- Code block language tags

### Completeness

**Ensure**:

- All new resources are linked
- All links are tested and working
- All sections have descriptions
- All tables are complete
- All cross-references are bidirectional

### Organization

**Keep**:

- Related content grouped together
- Logical section ordering
- Clear hierarchy
- Scannable structure
- Quick reference tables at the end

### Documentation

**Document**:

- When resources were added
- Why new sections were created
- Rationale for new steering documents
- Version updates in front matter

## Automation Opportunities

**Consider automating**:

- Scanning for new files
- Detecting missing links
- Validating link integrity
- Generating quick reference tables
- Creating initial steering document drafts

**Agent Hook Potential**:

- "Steering Document Sync" hook
- Trigger: When files added to knowledge-base/, templates/, or boilerplates/
- Action: Scan and suggest updates to steering documents

## Quality Checks

Before completing maintenance, verify:

- [ ] All new files are linked in appropriate steering documents
- [ ] All links use relative paths and are clickable
- [ ] Knowledge base index is updated
- [ ] Cross-references are bidirectional
- [ ] No broken links
- [ ] Consistent formatting
- [ ] Quick reference tables updated
- [ ] Version numbers updated if significant changes
- [ ] No duplicate content across documents
- [ ] All steering documents properly cross-referenced

## Example Maintenance Session

**User Request**: "Update the steering documents"

**Process**:

1. **Scan workspace**:

   ```
   Found new files:
   - knowledge-base/databases/postgresql-optimization.md
   - templates/infrastructure/cache-manager/
   - boilerplates/rust-tauri/
   ```

2. **Identify affected documents**:
   - `architecture-patterns.md` - Add database optimization guide
   - `boilerplates-templates.md` - Add Rust Tauri boilerplate
   - Consider: New caching steering document? (No, only 1 file)

3. **Update documents**:
   - Added PostgreSQL optimization to architecture-patterns.md under Databases section
   - Added Rust Tauri to boilerplates-templates.md under Rust section
   - Added cache manager template to architecture-patterns.md

4. **Verify**:
   - All links working ✓
   - Cross-references updated ✓
   - Formatting consistent ✓

5. **Report**:

   ```
   Updated 3 steering documents with 3 new resources.
   No new steering documents needed.
   ```

## Related Steering Documents

- **Workspace Rules**: [.kiro/steering/workspace-rules.md](./workspace-rules.md)
- **Automatic Correction**: [.kiro/steering/automatic-correction.md](./automatic-correction.md)
- **Architecture Patterns**: [.kiro/steering/architecture-patterns.md](./architecture-patterns.md)

## Version History

- **v1.0.0** (2024-11-18): Initial steering maintenance guide
