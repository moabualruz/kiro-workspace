# [Topic] Steering

**Category**: [Development | Architecture | Quality | Security | Operations | Language | Workspace Governance]

**SSD Phase Link**:  
[Discovery | Requirements | Design | Tasks | Execution | Testing | Review | Architecture | Governance | Security | Operations]

**Purpose**  
High-level and binding steering guidance for [topic].  
This file defines the rules the assistant must follow before performing any reasoning or action.  
Detailed technical implementation must be sourced from learning documents, not duplicated here.

---

## Core Principles

1. **[Principle 1]** — concise rule and justification
2. **[Principle 2]**
3. **[Principle 3]**
4. *(optional)*
5. *(optional)*

Principles MUST be:
- stable
- workspace-wide
- spec-first
- directly actionable

---

## When to Load This Steering File

Automatic loading triggers include keywords or activities such as:

- “[keyword 1]”
- “[keyword 2]”
- “[keyword 3]”

If any match appears in inputs, commands, or tasks, Codex MUST load this document.

---

## Quick Standards Table

| Aspect | Rule/Standard | Source |
|--------|---------------|--------|
| [Aspect 1] | [Rule] | [Learning or SSD link] |
| [Aspect 2] | [Rule] | [Learning or SSD link] |
| [Aspect 3] | [Rule] | [Learning or SSD link] |
| [Aspect 4] | [Rule] | [Learning or SSD link] |

Rules must not appear without provenance.

---

## Execution Rules (Mandatory)

Codex MUST NOT act in this topic area without referencing:

- this steering file
- the SSD phase
- related learning material

Codex MUST STOP IF:
- inputs unclear
- requirements missing
- design unspecified
- metadata incomplete

---

## Traceability Requirements

This steering file MUST define:

- requirement IDs linked
- design IDs linked
- task IDs linked
- path routing
- category classification

Codex output MUST show which rule from this file guided the action.

---

## Related Learning Files (required linkage)

Link relevant learning documents by folder:

- best-practices: [file or none]
- knowledge-base: [file or none]
- templates: [file or none]
- checklists: [file or none]
- operations: [file or none]
- scripts: [file or none]
- style-guides: [file or none]

If a topic does not have learning coverage → create learning document first.

---

## Detailed Guides & Examples

Authority flows from learning, not from steering text.

Steering documents MUST point to:
- deep explanation
- examples
- implementations  
  located under `learning/`.

---

## Index Metadata (MANDATORY)

This file MUST be:

- indexed in `.kiro/detailed-steering/INDEX.md`
- placed under correct category
- alphabetically listed
- referenced by filename
- discovered by scans

If missing → Codex MUST propose index update.

---

## Revision Requirements

When steering is updated:

1. provide reasoning
2. link SSD source
3. update index classification
4. record breaking changes
5. add history notes if needed

---

## Actions Forbidden Without This Steering

Codex MUST NOT:

- invent reasoning
- bypass SSD
- violate category isolation
- derive actions from memory
- rely on unstated logic

Unknown → ask user.

---

## Template Usage Instructions

1. Replace [Topic] with subject name
2. Declare category precisely
3. Link SSD phase
4. Define 3–5 principles
5. Complete the table
6. Add related learning documents
7. Finalize traceability
8. Ensure index compliance

---

## Document Length & Stability

- limit content to guidance
- keep under 100 lines
- avoid low-level duplication
- update only when rules change

---
