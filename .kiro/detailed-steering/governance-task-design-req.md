# Task-Design-Requirements Relationship Law

**Category:** Workspace Governance  
**Focus:** Traceability enforcement  
**Version:** 1.0  
**Date:** 2025-12-23

---

## Law: Metadata Linking (Non-Negotiable)

Every task MUST have metadata links:

In `tasks.md`, each task must declare:

```markdown
_Requirements: REQ-EDIT-001, REQ-EDIT-002_  
_Design Sections: Section 3.2, Section 4.1_
```

If missing → STOP, add metadata before executing task

---

## Law: Metadata Verification Workflow

For each task:

**Step 1:** Locate metadata links
- Check task entry for `_Requirements: …_`
- Check task entry for `_Design Sections: …_`
- If missing → Apply metadata generation workflow

**Step 2:** Load referenced requirements
- Read requirements using EARS format
- Understand acceptance criteria
- Map requirement ID to criteria

**Step 3:** Load referenced design
- Read relevant design.md sections
- Understand architecture decisions
- Map design section to implementation approach

**Step 4:** Research before coding
- Validate requirement/design relationship
- Document architectural context
- Identify risks
- Reference learning docs

**Step 5:** Create implementation plan
- Unify requirement + design + architecture
- Plan traceability comments
- Plan test structure
- Plan error handling approach

**Step 6:** Validate traceability
- Every function traces to requirement
- Every code path traces to design
- No code without traceability

---

## Law: Missing Metadata Handling

If task lacks metadata:

```
STOP execution
  ↓
Search requirements.md for matching IDs
  ↓
Search design.md for matching sections
  ↓
Derive correct links
  ↓
Rewrite task in tasks.md with metadata
  ↓
Record provenance (show work)
  ↓
Ask user: Execute with corrected metadata?
  ├─ Option 1: Execute with corrected
  ├─ Option 2: Execute with original
  └─ Option 3: Stop
  ↓
User chooses, then proceed
```

---

## Law: Metadata Provenance

When rewriting metadata, MUST show:

- [ ] Requirement context (what requirement says)
- [ ] Design context (what design says)
- [ ] Mapping explanation (how they connect)
- [ ] Reference steering (which steering informed mapping)
- [ ] Reference learning (which learning informed mapping)
- [ ] Reasoning (why this mapping)

No hidden mappings - all work shown.

---

## Law: Requirements Metadata (Per Requirement)

Every requirement.md entry MUST include:

- [ ] **ID** (REQ-FEATURE-001)
- [ ] **Intent** (What user/system needs)
- [ ] **Acceptance Criteria** (How to verify)
- [ ] **Dependencies** (Other requirements it depends on)
- [ ] **Constraints** (Limitations)
- [ ] **Trace** (Which tasks implement this)

---

## Law: Design Metadata (Per Section)

Every design.md section MUST include:

- [ ] **ID** (Section number or name)
- [ ] **Requirement Links** (Which requirements addressed)
- [ ] **Rationale** (Why this design)
- [ ] **Architecture Semantics** (How it works)
- [ ] **Testing Notes** (How to test this section)

---

## Law: Code Traceability

Every function/module MUST have header comment:

```rust
/// REQ-EDIT-001: [Requirement description]
/// Design: Section 3.2
/// Steering: quality-error-handling-steering.md (Rule 1)
```

**Why:** Code links to requirement, design, AND steering

---

## Law: No Automatic Rewrite

If metadata can't be matched to existing requirements/design:

Do NOT invent or force-fit metadata

Instead, present user with options:

```
Option 1: Execute with current understanding
  → Warning: may be incomplete
  
Option 2: Research & refine requirements/design
  → I will propose new text
  → You approve before I write
  
Option 3: Stop
```

User chooses, then proceed.

---

## Law: Output Traceability

All outputs MUST show:

- [ ] SSD phase
- [ ] Requirement IDs involved
- [ ] Design sections referenced
- [ ] Steering rules applied
- [ ] Learning docs consulted
- [ ] Reasoning

No magic - all work traceable.

---

## Law: Violations

Traceability violations:

- ❌ Code without requirement link
- ❌ Task without design reference
- ❌ Requirement with no task
- ❌ Design with no code
- ❌ Implementation without steering

→ STOP and fix traceability before proceeding

---

## Keywords for Loading This Document

When you encounter:
- "Task metadata"
- "Requirements linking"
- "Design sections"
- "Traceability"
- "REQ- refs"

→ Load this document

---

## Reference

- **AGENTS.md** - Task-Design-Requirements Relationship Law
- **agent-execution-workflow.md** - Phase-by-phase traceability
- **development-requirements-steering.md** - Requirement standards
