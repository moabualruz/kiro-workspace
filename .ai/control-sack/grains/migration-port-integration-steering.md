---
inclusion: always
---

# Migration, Port & Integration Steering

**Category:** Development Workflow / Migration  
**Version:** 1.0  
**Date:** 2025-12-26  
**Authority:** AGENTS.md, faithful-translation-steering.md

**Purpose:**  
Universal playbook for porting code between languages/frameworks while preserving behavior and applying target standards. Enforces phase discipline to prevent context loss in AI agents.

---

## Core Axioms (NON-NEGOTIABLE)

### Axiom 1: Two Systems Exist Until Proven Otherwise
- Reference System (RS): faithful behavioral clone
- Target System (TS): standards-compliant, long-term owner
- They must NOT be merged early

### Axiom 2: Behavior Is Frozen Before Architecture
- Freeze behavior FIRST (characterization tests)
- Apply standards SECOND
- Any other order WILL drift

### Axiom 3: AI Agents Do Not "Know" The Project
- All knowledge must be externalized
- Knowledge must be immutable
- Knowledge must be re-fed each session
- The context/ directory IS the only truth

---

## Phase Overview

| Phase | Name | Purpose | Gate |
|-------|------|---------|------|
| 0 | Context Setup | Establish single source of truth | All context files exist |
| 1 | Reference System | Create faithful behavioral clone | RS runs, characterization tests pass |
| 2 | Target Standards | Declare explicit standards | TSS complete and enforceable |
| 3 | Conformance Layer | Introduce isolation boundary | CL wraps RS, TS can call CL |
| 4 | Alignment | Validate without moving code | TS→CL→RS matches RS directly |
| 5 | Slice Migration | Incremental native implementation | Per-slice validation |
| 6 | Decommission | Remove RS | RS deleted, TS owns all |

---

## Mandatory Rules

### Rule 1: Phase Gates Are Hard Stops
You MUST NOT proceed to Phase N+1 until Phase N exit criteria are met.
Partial completion = still in Phase N.

### Rule 2: One Phase, One Task
Each AI task MUST specify:
- Current phase number
- Which system may be edited (RS / CL / TS)
- Allowed files (explicit list)
- Slice scope (Phase 5 only)

### Rule 3: No Movement Before Phase 5
Code from RS may NOT be moved to TS until Phase 5.
Copying for reference is allowed; deletion/movement is not.

### Rule 4: No Standards in Reference System
RS must remain a faithful behavioral clone.
Do NOT apply standards (naming, architecture) to RS.
Standards apply ONLY to TS.

### Rule 5: Context Directory Is Sacred
- context/ files are the ONLY source of truth
- Update context files when state changes
- Read context files at session start
- Never assume - always read

---

## AI Agent Control Model

Every migration task prompt MUST include:

1. **PHASE**: Which phase is active (0-6)
2. **SYSTEM**: Which system may be edited (RS / CL / TS / context)
3. **FILES**: Explicit file allowlist
4. **TSS**: Link to 05_target_standards.md
5. **SLICE**: Slice identifier (Phase 5 only)

### Hard Constraints Per Phase

| Phase | May Edit | May NOT Edit | Special Rules |
|-------|----------|--------------|---------------|
| 0 | context/* | RS, CL, TS | Read-only on source code |
| 1 | RS, context/* | CL, TS | No standards, mechanical translation |
| 2 | context/05*, examples | RS, CL, TS | Standards definition only |
| 3 | CL, TS interfaces, context/* | RS | TS: interfaces only, no implementation |
| 4 | CL, TS | RS | No code movement |
| 5 | TS, CL, RS (delete only) | - | One slice per task |
| 6 | All (cleanup) | - | Only after all slices complete |

---

## When to Load This Steering

Load when task involves:
- "migrate", "migration", "port", "porting"
- "language translation", "framework migration"
- "strangler fig", "branch by abstraction"
- "reference system", "target system"
- "characterization test", "golden master"
- "conformance layer", "anti-corruption layer"

---

## Related Documents

**Templates:**
- learning/templates/migration/README.md
- learning/templates/migration/context/*
- learning/templates/migration/phases/*
- learning/templates/migration/prompts/*

**Steering:**
- faithful-translation-steering.md (ADD NOT SUBTRACT principle)
- development-parallel-batch-migration.md (batch migration pattern)

**Learning:**
- learning/knowledge-base/migration/universal-port-integration-methodology.md

---

## Verification Checklist (End of Migration)

- [ ] All Phase 0-6 exit criteria met
- [ ] RS deleted or archived
- [ ] All characterization tests pass against TS
- [ ] TS meets all standards from 05_target_standards.md
- [ ] context/ files reflect final state
- [ ] No behavior regressions
