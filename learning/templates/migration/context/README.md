# Migration Context Files

## Purpose

These 7 context files provide the complete specification for a migration/port project. They serve as the **single source of truth** for all agents executing the migration.

## File Overview

| File | Purpose | When to Fill | Critical For |
|------|---------|--------------|--------------|
| `00_identity.md` | Project identity, scope, stakeholders | Start (Phase 0) | All phases |
| `01_dependency_inventory.md` | Complete dependency list (runtime, dev, implicit) | Phase 1 | Dependency analysis |
| `02_dependency_gaps.md` | Source→Target gap analysis | Phase 2 | Port feasibility |
| `03_behavioral_contracts.md` | Function contracts, test references | Phase 1 | Behavior preservation |
| `04_reference_status.md` | RS verification & test coverage | Phase 1 | Baseline validation |
| `05_target_standards.md` | TSS: structural/behavioral/code rules | Phase 0-1 | Architecture compliance |
| `06_mapping_tables.md` | Type/error/event/API/state mappings | Phase 2 | Translation logic |

## Reading Order

### For Agents Starting Work

1. **00_identity.md** - Understand scope and boundaries
2. **05_target_standards.md** - Understand target architecture rules
3. **03_behavioral_contracts.md** - Understand behavior to preserve
4. **06_mapping_tables.md** - Understand translation rules
5. **02_dependency_gaps.md** - Understand known gaps
6. **04_reference_status.md** - Verify RS baseline

### For Project Managers/Reviewers

1. **00_identity.md** - Scope and stakeholders
2. **04_reference_status.md** - Verification status
3. **02_dependency_gaps.md** - Risk assessment
4. **03_behavioral_contracts.md** - Coverage verification

## File Details

### 00_identity.md
**What:** Project metadata, scope boundaries, success criteria, stakeholders  
**Why:** Prevents scope creep, aligns team on goals  
**Update Frequency:** Rarely (only on scope changes)  
**Validation:** Review with stakeholders before Phase 1

### 01_dependency_inventory.md
**What:** Exhaustive list of dependencies (runtime, dev, peer, implicit, infrastructure)  
**Why:** No dependency can be forgotten or assumed  
**Update Frequency:** Phase 1 (initial), then as discovered  
**Validation:** Run dependency analysis tools, audit source code imports

### 02_dependency_gaps.md
**What:** For each source dependency, identify target equivalent or gap  
**Why:** Prevents "we'll figure it out during porting" failures  
**Update Frequency:** Phase 2 (analysis), Phase 3 (resolution status)  
**Validation:** All critical gaps resolved or mitigated before Phase 3 starts

### 03_behavioral_contracts.md
**What:** Function signatures, inputs, outputs, side effects, error cases, test references  
**Why:** Explicit contracts prevent behavior loss during migration  
**Update Frequency:** Phase 1 (extraction), continuous refinement  
**Validation:** Every contract has ≥1 passing characterization test

### 04_reference_status.md
**What:** RS build status, test coverage, characterization test pass rate  
**Why:** Proves RS behavior is captured and frozen  
**Update Frequency:** Daily during Phase 1, weekly thereafter  
**Validation:** All characterization tests must pass before Phase 3

### 05_target_standards.md
**What:** Structural rules (layering), behavioral rules (errors), code rules (naming)  
**Why:** Ensures target implementation meets architectural standards  
**Update Frequency:** Phase 0-1 (initial), rarely after  
**Validation:** TSS rules enforced via linting, architecture tests

### 06_mapping_tables.md
**What:** Type, error, event, API, state mappings with transformation logic  
**Why:** Explicit translation rules prevent agent hallucination  
**Update Frequency:** Phase 2 (initial), Phase 3 (refinement)  
**Validation:** Mapping coverage = 100% of RS surface area

## Interdependencies

```
00_identity.md
    ↓ (defines scope)
01_dependency_inventory.md
    ↓ (informs gaps)
02_dependency_gaps.md
    ↓ (shapes contracts)
03_behavioral_contracts.md ←→ 05_target_standards.md
    ↓                              ↓
06_mapping_tables.md (uses both to define translations)
    ↓
04_reference_status.md (validates contracts against RS)
```

## Completion Checklist

Before starting Phase 3 (Port Execution):

- [ ] `00_identity.md`: All placeholders replaced, scope reviewed
- [ ] `01_dependency_inventory.md`: All deps listed, no TODOs
- [ ] `02_dependency_gaps.md`: All gaps analyzed, critical gaps resolved
- [ ] `03_behavioral_contracts.md`: Contracts documented, tests passing
- [ ] `04_reference_status.md`: RS tests passing, coverage ≥80%
- [ ] `05_target_standards.md`: TSS rules defined, enforcement automated
- [ ] `06_mapping_tables.md`: Mappings complete for all subsystems

## Anti-Patterns

- ❌ Skipping files ("we don't need dependency inventory")
- ❌ Partial completion ("we'll fill the rest later")
- ❌ Treating as documentation rather than specifications
- ❌ Not updating as new information discovered
- ❌ Allowing agents to proceed without reading context

## Maintenance

- **Review Frequency:** Weekly during active migration
- **Update Triggers:** New dependency discovered, gap resolved, contract refined
- **Ownership:** Migration lead responsible for accuracy
- **Audit:** Monthly review of all 7 files against actual RS/target state
