# Automatic Steering Creation Law

**Category:** Workspace Governance  
**Focus:** Steering auto-creation workflow  
**Version:** 1.0  
**Date:** 2025-12-23

---

## Law: Automatic Steering Creation

If steering is missing:

```
1. STOP execution immediately
2. Search all learning folders
3. If knowledge incomplete → Create learning document
4. Generate steering using template
5. Index it in INDEX.md
6. Ask user if uncertain
7. Resume work with new steering
```

---

## Law: Creation Trigger

Trigger steering creation when:

- ✅ Task requires guidance that doesn't exist
- ✅ Pattern discovered needs formalization
- ✅ Learning doc created but no steering exists
- ✅ Multiple specs repeat same pattern
- ✅ User requests guidance for topic

Do NOT create steering for:
- ❌ One-off implementations
- ❌ Project-specific hacks
- ❌ Undecided patterns
- ❌ Incomplete research

---

## Law: Research First

Before creating steering, ALWAYS research:

Load: `steering-discovery.md` (3-phase workflow)

**Phase 1:** Generalized Research
- Create: `learning/knowledge-base/[domain]/[topic].md`
- Document: WHY, WHEN, anti-patterns, references

**Phase 2:** Specialized Research
- Create: `learning/best-practices/[project]/[topic].md`
- Document: Actual code examples, locations, metrics

**Phase 3:** Steering Creation
- Create: `.ai/control-sack/grains/[category]-[topic].md`
- Link: Both learning docs
- Document: Actionable rules

---

## Law: Steering Template

All steering must use template:
- `learning/templates/steering/TEMPLATE.md`

Template structure:
- Category declaration
- Purpose statement
- Core principles (3-5)
- Execution rules (specific)
- Related learning documents
- Stop conditions
- Keywords for loading

---

## Law: Governance Steering Format

New governance documents MUST:

- Be focused (ONE topic per file)
- Have clear name: `governance-[topic].md`
- Have entry/exit criteria (if workflow)
- Have numbered laws/rules
- Have keywords for loading
- Have reference section
- Be under 300 lines (stay focused)

**Anti-pattern:** Big document with multiple unrelated topics

---

## Law: Indexing Requirement

After creating steering:

MUST update: `.ai/control-sack/grains/INDEX.md`

- Add to correct category section
- Add to document relationships tree
- Update last-modified timestamp
- Ensure link works

If INDEX.md not updated:
- Steering is incomplete
- Next search may miss it
- Update INDEX.md IMMEDIATELY

---

## Law: Category Determination

New steering document determines category:

| Category | When to Use |
|----------|------------|
| Governance | Rules, laws, enforcement (NEW) |
| Development | Feature implementation, coding |
| Quality | Testing, code review, error handling |
| Architecture | System design, module organization |
| Operations | Deployment, monitoring, logging |
| Security | Auth, encryption, validation |
| Language | Language-specific patterns |

If category unclear → Propose new category or use most relevant

---

## Law: Naming Governance Documents

Governance documents follow strict pattern:

```
governance-[topic].md

Examples:
- governance-ssd-workflow.md (workflow enforcement)
- governance-steering-framework.md (authority order)
- governance-steering-compliance.md (discovery)
- governance-steering-creation.md (THIS: auto-creation)
- governance-template-usage.md (template law)
- governance-task-design-req.md (traceability)
- governance-code-quality.md (SRP, SOLID)
- governance-tool-usage.md (tool rules)

NOT:
- governance-code-standards.md (too broad, needs specific topic)
- governance-all-rules.md (not focused)
```

**Rule:** One focused topic per governance document

---

## Law: Completion Criteria

Steering document is complete when:

- [ ] Template structure followed
- [ ] Purpose clear (1 paragraph)
- [ ] 3-5 core principles stated
- [ ] Execution rules explicit
- [ ] Related learning docs linked
- [ ] Keywords for loading included
- [ ] Stop conditions defined
- [ ] Less than 300 lines (stay focused)
- [ ] Added to INDEX.md
- [ ] Link verified

If ANY unchecked → Complete before calling it done

---

## Law: Creation Workflow

```
TRIGGER: Steering missing
  ↓
Load: steering-discovery.md
  ↓
Research (Phase 1 & 2):
  → Create learning/knowledge-base/[topic].md
  → Create learning/best-practices/[project]/[topic].md
  ↓
Phase 3 (Steering Creation):
  → Load: learning/templates/steering/TEMPLATE.md
  → Create: .ai/control-sack/grains/[category]-[topic].md
  ↓
Index:
  → Update: .ai/control-sack/grains/INDEX.md
  → Add to correct category
  ↓
Verify:
  → Link works
  → Template complete
  → All criteria met
  ↓
RESUME WORK with new steering
```

---

## Law: User Confirmation

After creating steering, ask user:

"I've created steering for [topic]:
- Learning doc: [path]
- Steering doc: [path]
- How should we proceed?"

User options:
1. Use new steering, resume work
2. Refine steering, then resume
3. Skip, use alternative approach

---

## Keywords for Loading This Document

When you encounter:
- "Steering missing"
- "Create steering"
- "Auto-create"
- "Research workflow"
- "Missing guidance"

→ Load this document

---

## Reference

- **AGENTS.md** - Smart Research & Steering Creation Workflow
- **steering-discovery.md** - Detailed 3-phase research process
- **learning-management.md** - Learning organization rules
