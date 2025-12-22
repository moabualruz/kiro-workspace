# SPEC INDEX — ULTRAFAST HYBRID SEARCH PROJECT
This document tells AI agents how to navigate, read, and update the Specification-Driven Development tree.

---

## 1. PROJECT PURPOSE
The whole folder contains the full specification for the Ultrafast Hybrid Search system.  
Agents reading this document should use it as a starting point to locate deeper requirement,
design, and implementation instructions.

---

## 2. HIERARCHY CONTROL
This project is structured into 3 formal layers:

### 2.1 Project layer
`specs/ultrafast-hybrid-search/*.md`

Defines:
- global requirements
- system architecture
- non-functional requirements
- global tasks
- shared glossary
- dependencies
- traceability matrix
  Use this information before touching milestone files.

### 2.2 Milestone layer
`specs/ultrafast-hybrid-search/milestones/*`

Each milestone:
- groups features into a stage
- contains milestone-specific requirements, tasks, and design refs
- may have dependencies on other milestones

### 2.3 Feature layer
`specs/ultrafast-hybrid-search/milestones/<milestone>/features/<feature>/`

Contains:
- actionable implementation requirements
- design details
- actionable tasks
- research notes

**Agents implementing code must operate at this level.**

---

## 3. WHICH FILE SHOULD THE AI READ FIRST?

**Always in this order:**

1. `requirements.md` (project root)
2. `design.md` (project root)
3.	`tasks.md` (project root)
4.	then Milestone folder matching task scope
5.	then Feature folder matching assigned work

Agents MUST NOT start reading feature specs in isolation.

---

## 4. HOW TO KNOW WHERE TO WRITE CODE

AI must:

1. Locate active task in:  
   `/milestones/<M>/features/<F>/tasks.md`

2. Read its research notes in:  
   `/milestones/<M>/features/<F>/context/*`

3. If writing code or docs:
    - Put implementation details into `/context/implementation-*`
    - Update design changes into `/design.md` under the same feature
    - Update requirements ONLY if scope changes

---

## 5. RULE: NEVER CHANGE PROJECT ROOT FILES UNLESS:
- modifying architecture
- updating global requirements
- adding a milestone
- adding features
- fixing traceability matrix
- modifying definitions

Feature-level updates stay local.

---

## 6. HOW TO FIND RELEVANT CONTEXT FILES
For every feature:
`/context/` contains research and implementation records.

Agents modifying functionality MUST:
- scan all context files for clues
- update those files if decisions change

---

## 7. FILE TYPE DEFINITIONS

### requirements.md
Defines “what” must be built.  
Changes require justification + traceability.

### design.md
Defines “how” it must operate.  
Update whenever architecture changes.

### tasks.md
Defines “who does what” at implementation level.  
Must evolve continuously.

### dependencies.md
Defines ordering and blocking constraints.

### status.md
Shows progress and tracking.

### context/*
Contains research, implementation notes, documents, and benchmarking.

### rollup.md
Summarizes milestone health + progress.

---

## 8. AI WORKFLOW FOR UPDATES

Whenever an agent adds or updates code:

### Step 1: Read project-level design + requirements
### Step 2: Go to milestone → feature → tasks
### Step 3: Update:
- design.md (only if needed)
- tasks.md (progress updates)
- status.md (mark completion %)
- context/* (research/notes)

### Step 4: Never modify:
- sibling features
- unrelated milestones
- core requirements without approval

---

## 9. HOW CODE GENERATION SHOULD HAPPEN
Generated code MUST:

- follow requirements BEFORE implementation
- follow design BEFORE architecture restructuring
- follow tasks BEFORE writing functions

Order enforced:
requirements → design → tasks → implementation.

---

## 10. TRACEABILITY Standard
All changes must reference:

- requirement IDs (P-#, M-#, F-#.#.#)
- task numbers
- commit messages referencing spec lineage

---

## 11. REFUSAL CONDITIONS
The agent MUST refuse when:

- request conflicts with requirements
- implementation contradicts design
- update touches wrong milestone
- coding begins without research notes
- someone requests “just code this quickly”

---

## 12. WHEN IN DOUBT
Agents must:
- ask for clarification or feature ID
- never assume missing requirement
- never generate code outside structure
- always update specs first, then code
