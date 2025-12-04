---
inclusion: always
---

# Cross-Reference Update Guide

**Purpose**: Guidance for systematically updating documentation links after file consolidation or reorganization. Ensures all references remain valid and documentation stays navigable. For comprehensive details, see [Update Guide](../../best-practices/documentation/update-guide.md).

---

## Core Principles

1. **Mapping First**: Create explicit old → new path mapping before making any changes. This prevents missed references and enables rollback if needed.
2. **Search Comprehensively**: Find all references across all file types (markdown, code comments, configuration). Use regex patterns to catch variations.
3. **Update Atomically**: Replace all references to a single old path in one operation. Avoid partial updates that leave broken links.
4. **Verify Completely**: Validate that all updated links point to existing files and no new broken links were introduced.
5. **Track Thoroughly**: Document all changes with timestamps and rationale. Enable audit trail and rollback capability.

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

## Workflow

1. **Create mapping document** with old → new paths
2. **Search comprehensively** for all references using regex patterns
3. **Update atomically** using strReplace for each reference
4. **Verify completely** that all links point to existing files
5. **Document changes** in `.kiro/logs/` with timestamp and summary

---

## See Also

- **Update Guide**: [best-practices/documentation/update-guide.md](../../best-practices/documentation/update-guide.md) - Comprehensive patterns and examples
- **Validation Guide**: [.kiro/steering/validation-guide.md](./validation-guide.md) - Validating links after consolidation
- **Operations Guide**: [.kiro/steering/operations.md](./operations.md) - Operational procedures and logging
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Workspace organization

---

**For detailed guidance, examples, implementation details, and best practices, see the [Update Guide](../../best-practices/documentation/update-guide.md).**

