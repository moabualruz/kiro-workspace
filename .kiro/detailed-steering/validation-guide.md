---
inclusion: always
---

# Documentation Link Validation

**Purpose**: Validating and maintaining markdown links in documentation. Ensures all references point to existing files and documentation remains navigable.

## Core Principles

Broken links must be fixed (all links point to existing files). Circular references require intent (acceptable only when intentional). Orphaned files need classification (archive, delete, or link from index). Malformed syntax must be corrected (`[text](path)` format with valid relative paths). Validation enables maintenance (catches issues early, prevents rot).

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Broken Links** | All links point to existing files; fix immediately | After file moves or deletions |
| **Circular References** | Acceptable only if intentional; document or refactor | During validation; before publishing |
| **Orphaned Files** | Classify and handle (keep, archive, delete, link) | During periodic maintenance |
| **Link Syntax** | `[text](relative/path.md)` format | All new documentation |
| **Relative Paths** | Use `../` for parent directories; avoid absolute paths | All cross-file links |

## Decision Criteria

**Validate When**: After file reorganization/consolidation, before publishing documentation, when adding new files, periodically (monthly), after update-guide operations

**Don't Validate For**: Temporary draft files, work-in-progress documentation, external links (use separate tool)

**Always Fix**: Links to moved/deleted files, malformed link syntax, incorrect relative paths

**Don't Fix**: External links (outside workspace), links to files not yet created (document as TODO)

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "validation", "links", "broken links", "documentation quality", "markdown", "orphaned files"

**Validation Enforcement**: 
- Fix all broken links immediately
- Validate relative path syntax
- Handle orphaned files appropriately
- Ensure proper link formatting

## Conditional Loading

**Always Load When**: Validating documentation links, maintaining documentation quality, after file reorganization, before publishing documentation

**Load When Needed** (trigger keywords in parentheses):

- **Documentation Updates** (update, cross-reference): [update-guide.md](./update-guide.md)
- **Operations Tasks** (operations, maintenance): [operations.md](./operations.md)
- **Workspace Maintenance** (workspace, governance): [workspace-governance.md](./workspace-governance.md)
- **Quality Assurance** (quality, standards): [quality-standards.md](./quality-standards.md)

## See Also

**Best Practices**: [Documentation Validation Guide](../../learning/best-practices/documentation/validation.md) | [Documentation Quality Standards](../../learning/best-practices/documentation/quality-standards.md) | [Link Management Patterns](../../learning/best-practices/documentation/link-management.md)

**Scripts**: [Link Validation Script](../../learning/scripts/validate-documentation-links.ts) | [Documentation Maintenance Scripts](../../learning/scripts/documentation-maintenance/)

**Checklists**: [Documentation Review Checklist](../../learning/checklists/documentation-review.md) | [Publication Readiness Checklist](../../learning/checklists/publication-readiness.md)

**Related Standards**: [Update Guide](./update-guide.md) | [Operations](./operations.md) | [Workspace Governance](./workspace-governance.md) | [Quality Standards](./quality-standards.md)

