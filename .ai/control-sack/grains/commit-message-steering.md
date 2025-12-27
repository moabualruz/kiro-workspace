# Commit Message Steering

**Category**: Workspace Governance

**SSD Phase Link**:  
Governance

**Purpose**  
Binding guidance for commit message formatting and per-project commit splitting.
This file sets the rules; detailed guidance lives in learning documents.

---

## Core Principles

1. **Multi-line conventional-ish commits** — subject + required body with Why/Details/Impact/Testing.
2. **Per-project split** — changes under `projects/<name>/` commit separately from root assets.
3. **Scope clarity** — subject scope must reflect the project or shared area.
4. **New file classification** — every new file is tracked or ignored explicitly.

---

## When to Load This Steering File

- "commit"
- "commit message"
- "git commit"
- "changelog"

---

## Quick Standards Table

| Aspect | Rule/Standard | Source |
|--------|---------------|--------|
| Message format | `<type>(<scope>): <summary>` + required multi-line body | `learning/best-practices/version-control/commit-messaging-and-splitting.md` |
| Commit splitting | one commit per project + one for root assets | `learning/best-practices/version-control/commit-messaging-and-splitting.md` |
| New file rule | classify tracked vs ignored; add to proper `.gitignore` if ignored | `learning/best-practices/version-control/commit-messaging-and-splitting.md` |
| Template | use the shared template | `learning/templates/documentation/commit-message-template.md` |

---

## Execution Rules (Mandatory)

You MUST NOT perform any git actions. All file operations must be described as manual file system actions.

You MUST classify every new file as tracked or ignored. If ignored, add it to the
nearest `.gitignore`. If tracked, add to version control so IDEs show it as versioned.

---

## Traceability Requirements

- requirement IDs linked: none
- design IDs linked: none
- task IDs linked: none
- path routing: `projects/<name>/` vs root assets
- category classification: Workspace Governance

---

## Related Learning Files (required linkage)

- best-practices: `learning/best-practices/version-control/commit-messaging-and-splitting.md`
- knowledge-base: none
- templates: `learning/templates/documentation/commit-message-template.md`
- checklists: none
- operations: none
- scripts: none
- style-guides: none

---

## Detailed Guides & Examples

See `learning/best-practices/version-control/commit-messaging-and-splitting.md`.

---

## Index Metadata (MANDATORY)

This file MUST be indexed in `.ai/control-sack/grains/INDEX.md` under Workspace Governance.
