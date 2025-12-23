# Steering Authority Framework (Enforcement & Resolution Order)

**Category:** Workspace Governance  
**Focus:** Authority hierarchy for decision-making  
**Version:** 1.0  
**Date:** 2025-12-23

---

## Law: Authority Resolution Order (MANDATORY)

When making ANY decision, resolve through this order:

```
1. .kiro/detailed-steering/*.md (BINDING - if exists, use it)
2. .kiro/steering/*.md (SECONDARY guidance)
3. learning/knowledge-base/*.md (DEEP knowledge)
4. User clarification (ask if unclear)
5. External research (only if authorized)
6. NEVER invent or guess
```

**Rule:** Never skip a level to go to the next.

---

## Law: Detailed-Steering is Binding

If a document exists in `.kiro/detailed-steering/[category]-[topic].md`:

- Load it immediately
- Follow it completely
- Do not look further up the chain (unless it refers you)
- Apply it to your current decision

**Example:** Need error handling guidance?
- Search: `.kiro/detailed-steering/quality-error-handling-steering.md`
- If found: LOAD IT, follow it, DONE
- If not found: go to next level

---

## Law: Steering Overrides Everything Below It

Steering decision > Learning knowledge > User memory > Guessing

If steering says X and learning says Y:
- Ignore learning, follow steering
- Steering is fresh, tested, project-specific
- Learning is general reference

---

## Law: Multiple Steering Docs

If multiple steering documents apply to one decision:

**Load them IN ORDER:**
1. Most specific category (quality-error-handling-steering.md)
2. Parent category (quality-steering.md)
3. Language-specific (language-rust-async-safety.md)
4. General (architecture-steering.md)

**Resolve conflicts:** Most specific wins

---

## Law: Learning Provides Depth

Steering says WHAT. Learning explains WHY.

If steering says:
- "All I/O errors must be type-discriminated"

Load learning for depth:
- "learning/knowledge-base/code-quality/error-type-discrimination.md"
- Understand principles, patterns, anti-patterns

**But:** Steering rule is NOT optional just because learning questions it.

---

## Law: User Clarification

Ask user ONLY if:
- Requirement unclear or contradictory
- Multiple steering docs conflict
- Decision has no steering/learning guidance
- Steering and design/requirement mismatch

Do NOT ask for:
- Help deciding between two clear options (steering resolves it)
- Implementation details (steering has it)
- Authority questions (this document resolves it)

---

## Law: External Research

Only perform external research if:
- User explicitly authorizes it
- No steering found (Phase 4 research workflow)
- Research creates learning + steering for future use

Never:
- Research instead of loading existing steering
- Use external sources to override steering
- Bypass authority chain for "better" answer

---

## Law: Never Invent

Unknown → STOP

Do NOT invent:
- Behaviors or rules
- File paths or APIs
- Design decisions
- Code structures

If you don't have guidance:
1. Search detailed-steering
2. Search learning
3. Check agent-decision-tree.md
4. Load steering-discovery.md (research workflow)
5. Ask user

---

## Law: Steering Governance Documents

Governance-specific authority is in:

| Document | Enforces |
|----------|----------|
| `governance-ssd-workflow.md` | 7-phase execution order |
| `governance-steering-framework.md` | THIS: authority order |
| `governance-steering-compliance.md` | Discovery & scanning |
| `governance-steering-creation.md` | Auto-creation workflow |
| `governance-template-usage.md` | Template-first law |
| `governance-task-design-req.md` | Traceability law |
| `governance-code-quality.md` | SRP, SOLID, testing |
| `governance-tool-usage.md` | Tool equivalence |

Load focused governance doc, not generic rules.

---

## Law: Conflicts

If steering docs conflict:

```
Specific > Generic
Recent > Old  
Project-specific > Workspace-wide
Detailed-steering > Steering > Learning
```

Example conflict:
- `quality-error-handling-steering.md` says "type discriminate all I/O errors"
- `language-rust-async-safety.md` says "use ? operator for async errors"

→ Resolution: Load both, apply both (they're not contradictory)

---

## Keywords for Loading This Document

When you encounter:
- "Authority order"
- "Which rule applies?"
- "Steering vs learning"
- "Conflict between docs"
- "Where to get answer?"

→ Load this document

---

## Reference

- **AGENTS.md** - Authority & Overrides section
- **INDEX.md** - Full steering registry
- **steering-discovery.md** - How to search for docs
