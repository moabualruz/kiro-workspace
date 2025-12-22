# Semantic Search Tooling Steering

**Category**: Development

**SSD Phase Link**:  
Design

**Purpose**  
High-level and binding steering guidance for evaluating semantic search claims and exposing tool variants for agent integrations.  
Detailed technical implementation must be sourced from learning documents, not duplicated here.

---

## Core Principles

1. **Evidence Before Adoption** — Performance claims must be treated as hypotheses unless benchmark data and methodology are available.
2. **Compatibility First** — Drop-in tool compatibility must remain stable and separate from natural-language enhancements.
3. **Opt-in Overrides** — Tool replacement must be explicit and user-configured; defaults remain intact.

---

## When to Load This Steering File

Automatic loading triggers include keywords or activities such as:

- “semantic search”
- “natural language search”
- “tool override”
- “performance claim”

---

## Quick Standards Table

| Aspect | Rule/Standard | Source |
|--------|---------------|--------|
| Evidence | Require dataset + methodology before treating claims as validated | learning/knowledge-base/agent-tools/semantic-search-claims-guide.md |
| Tool variants | Provide drop-in tool and separate NL tool | learning/knowledge-base/agent-tools/semantic-search-claims-guide.md |
| Overrides | Must be opt-in | learning/knowledge-base/agent-tools/semantic-search-claims-guide.md |

---

## Execution Rules (Mandatory)

Codex MUST NOT act in this topic area without referencing:

- this steering file
- the SSD phase
- related learning material

Codex MUST STOP IF:

- performance claims lack evidence
- tool replacement conflicts with user policy
- requirements/design metadata are missing

---

## Traceability Requirements

This steering file MUST define:

- requirement IDs linked: R.14, R.20, R.21
- design IDs linked: D12, D18, D19
- task IDs linked: 9.5, 9.6
- path routing: `.kiro/specs/ricecoder-ricegrep-improvements/`
- category classification: Development

Codex output MUST show which rule from this file guided the action.

---

## Related Learning Files (required linkage)

- knowledge-base: learning/knowledge-base/agent-tools/semantic-search-claims-guide.md
- templates: learning/templates/steering/TEMPLATE.md

---

## Detailed Guides & Examples

Authority flows from learning, not from steering text.

---

## Index Metadata (MANDATORY)

This file MUST be:

- indexed in `.kiro/detailed-steering/INDEX.md`
- placed under correct category
- alphabetically listed

---
