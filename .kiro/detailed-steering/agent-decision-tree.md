# Agent Decision Tree (When to Use Which Guidance)

**Category:** Workspace Governance  
**Version:** 1.0  
**Date:** 2025-12-23  
**Authority:** AGENTS.md (authority hierarchy)

**Purpose:**  
Help agents quickly navigate to the right steering/learning document based on their current task or question. Prevents analysis paralysis and ensures systematic decision-making.

---

## Quick Entry Points (START HERE)

```
Am I starting a new task in a spec?
  ├─ YES → Load agent-execution-workflow.md (7-phase SSD workflow)
  └─ NO ↓
  
Is my code ready to commit?
  ├─ YES → Load quality-code-review-steering.md (review checklist)
  └─ NO ↓
  
Am I stuck or need guidance?
  ├─ YES → Follow decision tree below
  └─ NO → Continue work
```

---

## Decision Tree (Full Navigation)

```
START: What are you doing?
│
├─ IMPLEMENTING A FEATURE
│  ├─ First time on this task?
│  │  ├─ YES → Load: AGENTS.md (Quick Start section)
│  │  │         Then: Load agent-execution-workflow.md (Phase 1)
│  │  └─ NO → Go to Phase [current]: agent-execution-workflow.md
│  │
│  └─ Need implementation guidance?
│     ├─ Module structure? → Load: architecture-module-split.md
│     ├─ Async patterns? → Load: language-rust-async-safety.md
│     ├─ Error handling? → Load: quality-error-handling-steering.md
│     ├─ Logging? → Load: operations-logging-steering.md
│     └─ Not sure → Load: steering-discovery.md
│
├─ WRITING TESTS
│  └─ Load: quality-testing-steering.md
│     Context: agent-execution-workflow.md Phase 6
│
├─ REVIEWING CODE
│  └─ Load: quality-code-review-steering.md
│     Checklist: development-execution-steering.md
│
├─ DESIGNING SYSTEM
│  ├─ Module boundaries? → Load: architecture-module-split.md
│  ├─ Configuration? → Load: configuration-driven-architecture.md
│  ├─ Layering? → Load: architecture-system-steering.md
│  └─ Not sure → Load: steering-discovery.md
│
├─ LOST OR STUCK
│  ├─ Don't know where to start → Load: AGENTS.md (Quick Start)
│  ├─ Can't find steering → Load: steering-discovery.md
│  ├─ Need learning depth → Load: learning/knowledge-base/[topic]
│  └─ Still stuck → Load: QWEN.md (Governance Laws)
│
├─ COMPLETING SPEC
│  ├─ Finishing implementation → Load: agent-execution-workflow.md Phase 7
│  ├─ Gap analysis → Load: workspace-spec-completion-gates.md Phase 1
│  ├─ Verifying completion → Load: workspace-spec-completion-gates.md Phase 5
│  └─ Archiving spec → Load: workspace-spec-steering.md
│
├─ MANAGING KNOWLEDGE
│  ├─ Organizing learning → Load: learning-management.md
│  ├─ Creating steering → Load: steering-discovery.md
│  └─ Finding existing docs → Load: INDEX.md
│
└─ OTHER
   └─ Check .kiro/detailed-steering/INDEX.md for full catalog
```

---

## Flowchart by Role/Activity

### If You're an IMPLEMENTATION AGENT

```
START TASK
  ↓
Load agent-execution-workflow.md
  ↓
Phase 1: Requirements
  → Load: development-requirements-steering.md
  → Load: spec/requirements.md
  ↓
Phase 2: Design
  → Load: development-design-steering.md
  → Load: spec/design.md
  ↓
Phase 3: Tasks
  → Load: development-tasks-steering.md
  → Load: spec/tasks.md
  ↓
Phase 4: Research
  → Load: steering-discovery.md
  → Search: [category]-[topic].md in detailed-steering/
  → If not found: research workflow (Phase 1-3)
  ↓
Phase 5: Implementation
  → Load: development-execution-steering.md
  → Load: [domain]-[pattern]-steering.md (per research)
  → Write code per steering
  ↓
Phase 6: Testing
  → Load: quality-testing-steering.md
  → Write tests
  → Run suite (100% passing)
  ↓
Phase 7: Trace Update
  → Load: agent-execution-workflow.md Phase 7
  → Mark task complete
  → Refresh routing
  ↓
NEXT TASK (Phase 1)
```

---

### If You're a CODE REVIEWER

```
RECEIVE CODE FOR REVIEW
  ↓
Load: quality-code-review-steering.md
  ↓
Load: quality-[category]-steering.md (per code type)
  ├─ Error handling? → quality-error-handling-steering.md
  ├─ Logging? → operations-logging-steering.md
  ├─ Testing? → quality-testing-steering.md
  └─ Type safety? → quality-type-safety-steering.md
  ↓
Load: language-[lang]-standards.md
  └─ (e.g., rust-code-quality.md for Rust)
  ↓
REVIEW using checklist from quality-code-review-steering.md
  ↓
APPROVE or REQUEST CHANGES
```

---

### If You're a RESEARCH/LEARNING AGENT

```
DISCOVER NEW PATTERN
  ↓
Load: learning-management.md (organization rules)
  ↓
Phase 1: Generalized Research
  → Create: learning/knowledge-base/[domain]/[topic].md
  → Document: WHY, WHEN, anti-patterns
  ↓
Phase 2: Specialized Research
  → Create: learning/best-practices/[project]/[topic].md
  → Document: Actual code examples with locations
  ↓
Phase 3: Steering Creation
  → Create: .kiro/detailed-steering/[category]-[topic].md
  → Link to both learning docs
  ↓
UPDATE: .kiro/detailed-steering/INDEX.md
  ↓
DOCUMENT: Where new steering should be loaded
```

---

### If You're an ARCHITECTURE AGENT

```
DESIGN NEW SYSTEM
  ↓
Load: architecture-steering.md (parent)
  ↓
Choose pattern:
  ├─ Modules? → Load: architecture-module-split.md
  ├─ Layering? → Load: architecture-system-steering.md
  ├─ Configuration? → Load: configuration-driven-architecture.md
  └─ Not sure? → Load: steering-discovery.md
  ↓
Create: design.md section with chosen pattern
  ↓
Document: Module boundaries, dependencies, responsibilities
  ↓
Load: [pattern]-steering.md for detailed rules
  ↓
Write: design.md per chosen architecture + steering rules
```

---

## Decision Points: Which Steering to Load?

### Decision: "What does the task require?"

| Task Type | Primary Steering | Secondary Steering |
|-----------|------------------|-------------------|
| Implement feature | development-execution-steering.md | [domain]-[pattern]-steering.md |
| Write tests | quality-testing-steering.md | quality-code-review-steering.md |
| Review code | quality-code-review-steering.md | language-[lang]-standards.md |
| Design system | architecture-steering.md | configuration-driven-architecture.md |
| Handle errors | quality-error-handling-steering.md | development-execution-steering.md |
| Organize modules | architecture-module-split.md | language-steering.md |
| Deploy code | operations-steering.md | operations-deployment-steering.md |
| Log events | operations-logging-steering.md | security-audit-steering.md |
| Complete spec | workspace-spec-completion-gates.md | agent-execution-workflow.md |
| Create steering | steering-discovery.md | learning-management.md |

---

### Decision: "Which category?"

Use this table to determine steering category:

| Question | Category | Load Steering |
|----------|----------|---------------|
| "How should I implement this?" | Development | development-execution-steering.md |
| "How should the system be organized?" | Architecture | architecture-steering.md |
| "Is this code high quality?" | Quality | quality-[topic]-steering.md |
| "Is this data safe?" | Security | security-steering.md |
| "How should I deploy this?" | Operations | operations-steering.md |
| "What language patterns to use?" | Language | language-steering.md |
| "How do I manage specs?" | Workspace | workspace-spec-completion-gates.md |

---

## Search Strategy (If Uncertain)

```
1. EXACT MATCH
   .kiro/detailed-steering/[category]-[topic].md
   
2. PARENT DOCUMENT
   .kiro/detailed-steering/[category]-steering.md
   
3. LEARNING DEPTH
   learning/knowledge-base/[domain]/[topic].md
   
4. BEST PRACTICES
   learning/best-practices/[project]/[topic].md
   
5. STEERING DISCOVERY
   Load: steering-discovery.md (how to find/create steering)
   
6. RESEARCH WORKFLOW
   If steering missing → Follow 3-phase research workflow
   (See: AGENTS.md, steering-discovery.md)
```

---

## Keywords -> Steering Mapping

| Keyword(s) | Load This Steering |
|------------|-------------------|
| "async", "await", "future" | language-rust-async-safety.md |
| "error", "handle", "recovery" | quality-error-handling-steering.md |
| "test", "coverage", "mock" | quality-testing-steering.md |
| "review", "approve", "feedback" | quality-code-review-steering.md |
| "module", "boundary", "isolation" | architecture-module-split.md |
| "config", "configuration", "toml" | configuration-driven-architecture.md |
| "log", "logging", "trace", "debug" | operations-logging-steering.md |
| "deploy", "release", "push" | operations-deployment-steering.md |
| "spec", "complete", "gap", "fix" | workspace-spec-completion-gates.md |
| "steering", "discovery", "missing" | steering-discovery.md |
| "learning", "knowledge", "organize" | learning-management.md |
| "task", "phase", "SSD" | agent-execution-workflow.md |
| "stuck", "uncertain", "lost" | AGENTS.md (Quick Start) |

---

## Stop & Escalate Conditions

```
If you encounter ANY of these → STOP and escalate to user

❌ Steering missing → Load steering-discovery.md
❌ Guidance contradicts requirement → Document in spec status files
❌ Requirement unclear → STOP, ask user for clarification
❌ Design contradicts requirements → STOP, request design review
❌ Test fails unexpectedly → STOP, investigate root cause
❌ Task blocked by dependency → STOP, document blocker
❌ Steering conflict → STOP, load AGENTS.md authority order
❌ Unknown domain/pattern → Load steering-discovery.md research workflow
```

---

## Quick Reference: Load These First

For ANY new task:
1. **AGENTS.md** (Quick Start - 5 steps)
2. **agent-execution-workflow.md** (Which phase?)
3. **[Category]-steering.md** (Rule for your task)
4. **Specific steering docs** (Detailed rules)
5. **learning/** (Deep knowledge if needed)

---

## When You're Completely Lost

```
LOST → Load these IN ORDER:

1. AGENTS.md (Session Start)
   "How do I begin a task?"
   → Follow Quick Start (5 steps)
   
2. .agent-routing.json
   "Where are we in the spec?"
   → Check entrypoint_spec
   → Check current status
   
3. agent-execution-workflow.md
   "What phase are we in?"
   → Find current phase
   → Load phase exit criteria
   
4. Index.md
   "What steering exists?"
   → Browse Specialized Steering section
   → Find relevant documents
   
5. steering-discovery.md
   "How do I find missing guidance?"
   → Follow search strategy
   → Trigger research if needed

Still stuck? → Ask user for clarification
```

---

## Architecture of This Decision Tree

This decision tree is:

- **Discoverable:** Keywords map to steering docs
- **Hierarchical:** Start with parent, then specialize
- **Contextual:** Adapts to current phase/activity
- **Fallback-Safe:** If path fails, escalate
- **Learning-Integrated:** Directs to learning for depth
- **SSD-Aligned:** Respects 7-phase workflow
- **Traceable:** Every path documented

---

## Using This Document

### As a Guide
Load this document when:
- Starting a new task
- Uncertain which steering to follow
- Navigating multiple domains
- Lost or confused about direction

### As Reference
Use this when:
- Need to find specific steering doc
- Want to understand steering categories
- Mapping keywords to documents
- Planning research workflow

### As Diagnostic
Use when:
- Code review gets complex
- Multiple steering docs applicable
- Unsure about priority order
- Deciding research vs. execution

---

## Maintenance & Updates

This decision tree should be:
- **Updated** when new steering documents created
- **Expanded** when new decision points discovered
- **Simplified** when categories consolidate
- **Maintained** in sync with INDEX.md

Last updated: 2025-12-23

---

## Reference

- **AGENTS.md** - Authority hierarchy and overview
- **INDEX.md** - Complete catalog of steering documents
- **steering-discovery.md** - How to find/create steering
- **agent-execution-workflow.md** - 7-phase SSD workflow
