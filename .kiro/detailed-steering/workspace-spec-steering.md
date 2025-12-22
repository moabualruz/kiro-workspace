# Workspace Spec Steering

**Category**: Workspace Governance

**SSD Phase Link**:  
Governance

**Purpose**  
Guidance for managing specifications in the workspace, including completion and archiving.

---

## Core Principles

1. **Spec-Driven Execution** — All work follows SSD phases: Requirements → Design → Tasks → Research → Implementation → Testing → Trace update.
2. **Completion Confirmation** — Specs are marked complete only when all phases are done and user confirms.
3. **Archiving Rule** — Completed specs are moved to `.kiro/archived-specs/` with the same name using `git mv`.

---

## When to Load This Steering File

- "spec complete"
- "archive spec"
- "spec done"
- "move spec"

---

## Quick Standards Table

| Aspect | Rule/Standard | Source |
|--------|---------------|--------|
| Completion check | All phases [x], user confirmation | SSD workflow |
| Archiving | `git mv` to `.kiro/archived-specs/<same-name>/` | This file |
| Routing clear | Empty `.agent-routing.json` after move | `.kiro/detailed-steering/workspace-governance-steering.md` |

---

## Execution Rules (Mandatory)

You MUST move completed specs to `.kiro/archived-specs/` by moving the directory when the user
confirms the spec is fully done. Use the same directory name.

You MUST clear `.agent-routing.json` after archiving the spec.

You MUST NOT execute any git commands. All file operations must be described as manual file system actions.

You MUST NOT auto commit changes. Commits require explicit user instruction.

---

## Traceability Requirements

- requirement IDs linked: none
- design IDs linked: none
- task IDs linked: none
- path routing: `.kiro/specs/<name>/` → `.kiro/archived-specs/<name>/`
- category classification: Workspace Governance

---

## Related Learning Files (required linkage)

- best-practices: none
- knowledge-base: none
- templates: none
- checklists: none
- operations: none
- scripts: none
- style-guides: none

---

## Detailed Guides & Examples

Move completed specs with `git mv .kiro/specs/<spec-name> .kiro/archived-specs/`.

---

## Index Metadata (MANDATORY)

This file MUST be indexed in `.kiro/detailed-steering/INDEX.md` under Workspace Governance.
