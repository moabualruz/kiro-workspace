---
inclusion: always
---

# Cross-Reference Update Guide

**Purpose**: Systematically updating documentation links after file consolidation or reorganization. Ensures all references remain valid and documentation stays navigable.

## Core Principles

Mapping first (create explicit old → new path mapping before changes). Search comprehensively (all file types, use regex patterns). Update atomically (replace all references to single path in one operation). Verify completely (validate all links point to existing files). Track thoroughly (document changes with timestamps and rationale).

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Mapping** | Create consolidation-mapping.md before changes | Before starting update work |
| **Search Pattern** | Use regex with filename and path variations | Finding all references to old paths |
| **Update Tool** | Use strReplace for each reference | Replacing old paths with new paths |
| **Verification** | Search for old path; should return zero results | After all updates complete |
| **Logging** | Document in .kiro/logs/ with date and summary | After verification passes |

## Workflow

1. Create mapping document with old → new paths
2. Search comprehensively for all references using regex patterns
3. Update atomically using strReplace for each reference
4. Verify completely that all links point to existing files
5. Document changes in `.kiro/logs/` with timestamp and summary

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "update", "cross-reference", "reorganize", "consolidate", "move files", "documentation links"

**Update Enforcement**: 
- Create mapping before making changes
- Use comprehensive search patterns
- Update atomically with strReplace
- Verify all links after updates

## Conditional Loading

**Always Load When**: Reorganizing documentation files, updating cross-references after moves, consolidating documentation, maintaining documentation links

**Load When Needed** (trigger keywords in parentheses):

- **Documentation Validation** (validation, links): [validation-guide.md](./validation-guide.md)
- **Operations Tasks** (operations, maintenance): [operations.md](./operations.md)
- **Workspace Maintenance** (workspace, governance): [workspace-governance.md](./workspace-governance.md)
- **Quality Assurance** (quality, standards): [quality-standards.md](./quality-standards.md)

## See Also

**Best Practices**: [Documentation Update Guide](../../learning/best-practices/documentation/update-guide.md) | [File Reorganization Patterns](../../learning/best-practices/documentation/reorganization.md) | [Cross-Reference Management](../../learning/best-practices/documentation/cross-references.md)

**Scripts**: [Documentation Update Scripts](../../learning/scripts/documentation-update/) | [Link Update Utilities](../../learning/scripts/link-management/)

**Templates**: [Update Log Templates](../../learning/templates/documentation/update-logs/) | [Change Documentation Templates](../../learning/templates/documentation/change-logs/)

**Related Standards**: [Validation Guide](./validation-guide.md) | [Operations](./operations.md) | [Workspace Governance](./workspace-governance.md) | [Quality Standards](./quality-standards.md)

