# Steering Discovery & Compliance Law

**Category:** Workspace Governance  
**Focus:** Steering discovery and compliance enforcement  
**Version:** 1.0  
**Date:** 2025-12-23

---

## Law: Steering Index Enforcement

You MUST load and follow:
- `.kiro/detailed-steering/INDEX.md` (central registry)

You MUST update INDEX whenever:
- New steering document created
- Steering category changes
- Document filename changes
- Document moves

---

## Law: Continuous Steering Scanning

You MUST continuously:

1. **Scan** `.kiro/detailed-steering/` and `.kiro/steering/`
2. **Detect** new files (compare against INDEX.md)
3. **Check** index alignment (is it listed?)
4. **Classify** documents (which category?)
5. **Preserve** naming order (alphabetical per category)
6. **Never assume** missing files

---

## Law: Discovery Workflow

When looking for guidance:

```
1. Identify need (what are you doing?)
2. Search detailed-steering/[category]-[topic].md
3. If found: LOAD and use it
4. If NOT found: Check INDEX.md for similar docs
5. If still not found: Search learning/
6. If learning found: Summarize into steering (create steering doc)
7. If nothing found: Load steering-discovery.md (research workflow)
```

---

## Law: Category Classification

Every steering document MUST belong to EXACTLY ONE category:

- Development
- Architecture
- Quality
- Security
- Operations
- Language
- **Workspace Governance** (new governance docs)

If unclear which category:
- Propose new category to user
- Document in INDEX.md
- Update governance structure

---

## Law: Governance Category

NEW governance documents go in **Workspace Governance** category:

```
.kiro/detailed-steering/governance-*.md

Governance documents:
- governance-ssd-workflow.md (7-phase enforcement)
- governance-steering-framework.md (authority order)
- governance-steering-compliance.md (THIS: discovery & compliance)
- governance-steering-creation.md (auto-creation law)
- governance-template-usage.md (template enforcement)
- governance-task-design-req.md (traceability law)
- governance-code-quality.md (SRP, SOLID, testing)
- governance-tool-usage.md (tool equivalence)
```

All governance docs focused on ONE topic each.

---

## Law: Compliance Verification

Every spec must have:

- [ ] Active steering documents loaded
- [ ] No steering gap (all patterns have guidance)
- [ ] No duplicate steering (one doc per topic)
- [ ] INDEX.md up-to-date (lists all docs)
- [ ] Governance docs in focused format (not generic)

If ANY check fails:
- Create missing steering
- Update INDEX.md
- Document what was created

---

## Law: Naming Convention Enforcement

Steering documents MUST follow:

| Type | Pattern | Example |
|------|---------|---------|
| Category | `[category]-steering.md` | `quality-steering.md` |
| Specific | `[category]-[topic]-steering.md` | `quality-error-handling-steering.md` |
| Governance | `governance-[topic].md` | `governance-ssd-workflow.md` |

**Rules:**
- lowercase with hyphens
- No underscores or CamelCase
- Topic is last (before .md)
- Descriptive, not vague

---

## Law: INDEX.md Alignment

INDEX.md MUST contain:

- [ ] All steering docs listed under correct category
- [ ] All governance docs listed under Workspace Governance
- [ ] All docs linked and working
- [ ] Categories complete and accurate
- [ ] Document relationships tree up-to-date
- [ ] Last updated timestamp current

If INDEX.md is out of date:
- STOP current task
- Update INDEX.md
- Resume task

---

## Law: No Silent Gaps

If steering is missing:

Do NOT:
- ❌ Proceed with guessed rules
- ❌ Use "common sense" patterns
- ❌ Bypass research (too slow)

Do:
- ✅ Load steering-discovery.md
- ✅ Trigger research workflow (3 phases)
- ✅ Create learning + steering
- ✅ Resume work with new guidance

---

## Law: Discovery Triggers

When discovering that steering is missing, STOP and:

```
STOP
  ↓
Load: steering-discovery.md
  ↓
Phase 1: Generalized Research
  → Create learning/knowledge-base/[domain]/[topic].md
  ↓
Phase 2: Specialized Research
  → Create learning/best-practices/[project]/[topic].md
  ↓
Phase 3: Steering Creation
  → Create .kiro/detailed-steering/[category]-[topic].md
  → Update INDEX.md
  ↓
RESUME WORK with new steering
```

---

## Law: Validation Checklist

Before proceeding with spec:

- [ ] All required steering documents exist
- [ ] All steering docs in INDEX.md
- [ ] All steering docs use correct naming
- [ ] All governance docs focused (one topic each)
- [ ] No steering gaps for this spec domain
- [ ] All links in docs work

If ANY unchecked → Fix before proceeding

---

## Keywords for Loading This Document

When you encounter:
- "Steering missing"
- "Can't find guidance"
- "Discovery process"
- "Compliance check"
- "Steering gap"
- "INDEX.md update"

→ Load this document

---

## Reference

- **AGENTS.md** - Smart Research & Steering Creation Workflow
- **INDEX.md** - Central steering registry
- **steering-discovery.md** - Detailed discovery process
