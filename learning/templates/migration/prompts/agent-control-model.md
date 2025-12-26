# AI Agent Control Model for Migration Tasks

## Purpose

Define explicit constraints for AI agents during migration to prevent:
- Context loss between sessions
- Premature code movement
- Standards drift in Reference System
- Scope creep beyond current slice

---

## Mandatory Task Prompt Structure

Every migration task MUST include these 7 sections:

### 1. PHASE (Required)
```
PHASE: {{phase_number}} - {{phase_name}}
```
Example: `PHASE: 3 - Conformance Layer`

### 2. SYSTEM SCOPE (Required)
```
SYSTEM: {{RS | CL | TS | context}}
MAY EDIT: {{file_list}}
MAY NOT EDIT: {{forbidden_list}}
```

### 3. CONTEXT REFRESH (Required)
```
CONTEXT FILES TO READ FIRST:
- context/00_identity.md
- context/0X_relevant_file.md
```
AI MUST read these before any action.

### 4. TASK DESCRIPTION (Required)
```
TASK: {{specific_atomic_task}}
EXPECTED OUTCOME: {{concrete_deliverable}}
SUCCESS CRITERIA: {{measurable_criteria}}
```

### 5. CONSTRAINTS (Required)
```
MUST DO:
- {{constraint_1}}
- {{constraint_2}}

MUST NOT DO:
- {{forbidden_1}}
- {{forbidden_2}}
```

### 6. SLICE SCOPE (Phase 5 only)
```
SLICE: {{slice_identifier}}
ENTRY POINT: {{entry_point_path}}
BEHAVIOR PATH: {{behavior_description}}
```

### 7. VERIFICATION (Required)
```
BEFORE COMPLETING, VERIFY:
- [ ] {{verification_item_1}}
- [ ] {{verification_item_2}}
```

---

## Phase-Specific Constraints

### Phase 0 Constraints
```
MAY: Read any source file, write to context/*
MAY NOT: Create RS/CL/TS code, modify source
```

### Phase 1 Constraints
```
MAY: Create/edit RS code, write characterization tests
MAY NOT: Apply standards, create CL/TS, refactor
```

### Phase 2 Constraints
```
MAY: Edit context/05_target_standards.md, create examples
MAY NOT: Modify RS/CL/TS production code
```

### Phase 3 Constraints
```
MAY: Create CL adapters, define TS interfaces
MAY NOT: Modify RS, implement TS logic
```

### Phase 4 Constraints
```
MAY: Edit CL/TS, run tests
MAY NOT: Move code from RS, modify RS
```

### Phase 5 Constraints
```
MAY: Implement native TS for ONE slice, delete RS slice code
MAY NOT: Touch other slices, skip differential validation
```

### Phase 6 Constraints
```
MAY: Delete RS, simplify CL, update all docs
MAY NOT: Add new features, skip final validation
```

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why Blocked |
|--------------|-------------|
| "Just fix this across all files" | No slice scope, violates one-slice rule |
| "Make it follow our standards" in Phase 1 | Standards not applied to RS |
| "Move this code to the new location" before Phase 5 | Movement before Phase 5 forbidden |
| "I already know how this works" | Must read context files, no assumptions |
| Task without explicit phase | No phase = no task execution |

---

## Context Refresh Protocol

**EVERY TASK** must start with reading context files.

### Minimum Context Files Per Phase

| Phase | Required Context Files |
|-------|------------------------|
| **0** | 00_identity.md |
| **1** | 00_identity.md, 01_dependency_inventory.md, 03_behavioral_contracts.md |
| **2** | 00_identity.md, 04_reference_status.md |
| **3** | 00_identity.md, 05_target_standards.md, 06_mapping_tables.md |
| **4** | 00_identity.md, 05_target_standards.md, 06_mapping_tables.md |
| **5** | 00_identity.md, 03_behavioral_contracts.md, 05_target_standards.md |
| **6** | 00_identity.md, 04_reference_status.md |

**Violation:** Starting work without reading context files = invalid task.

---

## Verification Gates

Before marking any task complete, AI must verify:

### All Phases
- [ ] Context files read before starting
- [ ] Task completed within file scope boundaries
- [ ] No forbidden files modified
- [ ] Context files updated if state changed

### Phase-Specific Verifications

**Phase 1:**
- [ ] RS compiles
- [ ] Characterization tests pass
- [ ] No standards applied to RS

**Phase 3:**
- [ ] Adapters implement interfaces
- [ ] Type mappings documented
- [ ] RS not modified

**Phase 5:**
- [ ] Differential tests pass (TS == RS behavior)
- [ ] Only ONE slice touched
- [ ] RS slice code deleted after validation

---

## Rollback Triggers

If any of these occur, STOP and rollback:

1. **Context files not read** → Reset task, read context
2. **Forbidden files modified** → Revert changes, restart task
3. **Phase constraints violated** → Revert to last valid state
4. **Verification checklist incomplete** → Do not mark task complete

---

## Success Metrics

Track these per task:

- **Context Read Time:** Time spent reading context before acting
- **Constraint Violations:** Count of forbidden actions attempted
- **Verification Pass Rate:** % of tasks passing verification first time
- **Rollback Count:** Number of rollbacks per phase

**Target:** 0 constraint violations, 0 rollbacks, 100% verification pass rate.

---

## References

- **Task Template:** `prompts/task-template.md`
- **Slice Template:** `prompts/slice-migration-template.md`
- **Gate Enforcement:** `prompts/phase-gate-enforcement.md`
- **Phase Guide:** `phases/README.md`
