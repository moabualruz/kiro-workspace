---
inclusion: fileMatch
fileMatchPattern: ['**/migration/**', '**/port/**']
---

# Phase 5: Slice Migration Checklist

**Category:** Migration / Checklist
**Phase:** 5 - Slice Migration (Incremental Native Implementation)
**Gate:** Per-slice validation, progressive RS decommission

---

## Prerequisites
- [ ] Phase 4 complete (TS→CL→RS aligned)
- [ ] Alignment report shows 100% parity
- [ ] Slice plan defined

---

## Slice Planning

### 5.1 Slice Definition
- [ ] Created: SLICE_PLAN.md
- [ ] For each slice:
  - [ ] Scope defined (specific functions/modules)
  - [ ] Dependencies identified
  - [ ] Order defined (independent slices first)
  - [ ] Success criteria defined

### 5.2 Slice Prioritization
- [ ] Independent slices identified
- [ ] Dependent slices mapped
- [ ] Critical path identified
- [ ] Slice order documented

---

## Per-Slice Execution (Repeat for Each Slice)

### Current Slice: [SLICE_ID]

#### 5.3 Slice Preparation
- [ ] Slice scope confirmed
- [ ] Dependencies verified (all ready or implemented)
- [ ] CL adapter for this slice identified
- [ ] RS code for this slice identified

#### 5.4 Native Implementation
- [ ] Created: TS implementation files
- [ ] Applied: All standards from 05_target_standards.md
- [ ] Implemented: All functions in slice
- [ ] Preserved: ALL RS functionality
- [ ] Added: Improvements (if applicable, per ADD NOT SUBTRACT)

#### 5.5 Dual Implementation Tests
- [ ] For each function in slice:
  - [ ] RS version test
  - [ ] TS version test
  - [ ] Differential test (RS output = TS output)
  - [ ] All tests pass

#### 5.6 CL Update
- [ ] Updated: CL adapter to route to TS (not RS)
- [ ] Verified: TS→CL routing works
- [ ] Verified: No performance regression
- [ ] All integration tests pass

#### 5.7 RS Decommission (This Slice Only)
- [ ] Deleted: RS code for this slice
- [ ] Updated: RS tests (remove tests for this slice)
- [ ] Verified: Remaining RS tests still pass
- [ ] Updated: 04_reference_status.md

#### 5.8 Slice Validation
- [ ] All slice tests pass
- [ ] All integration tests pass
- [ ] Performance acceptable
- [ ] Zero warnings in build

#### 5.9 Slice Documentation
- [ ] Updated: SLICE_PLAN.md (mark slice complete)
- [ ] Updated: context/04_reference_status.md (RS shrinks)
- [ ] Documented: Slice completion date
- [ ] Documented: Files modified

---

## Exit Criteria (Per Slice)

| Criterion | Status |
|-----------|--------|
| TS implementation complete | [ ] |
| All standards applied | [ ] |
| Differential tests pass | [ ] |
| CL routes to TS | [ ] |
| RS code deleted | [ ] |
| All tests pass | [ ] |

---

## Exit Criteria (All Slices)

| Criterion | Status |
|-----------|--------|
| All slices complete | [ ] |
| RS completely deleted | [ ] |
| All tests pass against TS | [ ] |
| Zero warnings | [ ] |
| Performance acceptable | [ ] |

---

## AI Agent Rules (Phase 5, Per Slice)

**MAY:**
- Create TS implementation (for current slice only)
- Update CL routing (for current slice only)
- Delete RS code (for current slice only)
- Update context files
- Create tests

**MAY NOT:**
- Work on multiple slices simultaneously
- Delete RS code outside current slice
- Skip differential testing
- Skip standards application

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why It's Wrong |
|--------------|----------------|
| Multiple slices at once | Breaks isolation, high risk |
| Deleted RS before TS ready | Lost functionality |
| Skipped differential tests | Behavior drift undetected |
| Skipped standards | TS not compliant |
| No CL update | Routing broken |

---

## Slice Execution Rules

1. **One slice at a time** (no parallelization)
2. **Complete before next** (all steps, all tests)
3. **Never skip validation** (differential tests required)
4. **Delete RS progressively** (shrink RS slice-by-slice)
5. **Update context files** (maintain truth)

---

## Next Phase Trigger

Proceed to Phase 6 when:
- [ ] ALL slices complete
- [ ] RS completely deleted
- [ ] All tests pass against TS
- [ ] Human review of final TS code (recommended)
