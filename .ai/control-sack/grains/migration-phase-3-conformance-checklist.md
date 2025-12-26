---
inclusion: fileMatch
fileMatchPattern: ['**/migration/**', '**/port/**']
---

# Phase 3: Conformance Layer Checklist

**Category:** Migration / Checklist
**Phase:** 3 - Conformance Layer (Isolation Boundary)
**Gate:** CL wraps RS, TS can call CL, tests pass through CL

---

## Prerequisites
- [ ] Phase 2 complete (TSS defined and validated)
- [ ] RS runs successfully
- [ ] TS interfaces defined (no implementation yet)

---

## Task Checklist

### 3.1 Interface Definition (Target System)
- [ ] Created: TS interface files
- [ ] Defined: Public API surface
- [ ] Defined: Type signatures (per 05_target_standards.md)
- [ ] Defined: Error types
- [ ] NO implementation code (interfaces/traits only)

### 3.2 Conformance Layer Structure
- [ ] Created: CL directory
- [ ] Created: Adapter modules
- [ ] Created: Type conversion utilities
- [ ] Created: Error mapping utilities
- [ ] Documented: CL architecture

### 3.3 Adapter Implementation
- [ ] For each RS module:
  - [ ] Created: Corresponding adapter
  - [ ] Wrapped: RS function calls
  - [ ] Mapped: RS types → TS types
  - [ ] Mapped: RS errors → TS errors
  - [ ] Preserved: ALL RS functionality

### 3.4 Type Mapping
- [ ] Updated: context/06_mapping_tables.md
- [ ] For each type mapping:
  - [ ] Source type documented
  - [ ] Target type documented
  - [ ] Conversion function implemented
  - [ ] Edge cases handled

### 3.5 Error Mapping
- [ ] Updated: context/06_mapping_tables.md
- [ ] For each error type:
  - [ ] RS error documented
  - [ ] TS error documented
  - [ ] Conversion function implemented
  - [ ] Error context preserved

### 3.6 Conformance Tests
- [ ] Created: CL test suite
- [ ] For each adapter:
  - [ ] Happy path test
  - [ ] Error case tests
  - [ ] Type conversion tests
  - [ ] Behavioral parity test (CL output = RS output)
- [ ] All tests pass

### 3.7 Integration Points
- [ ] TS can call CL
- [ ] CL can call RS
- [ ] No direct TS → RS calls
- [ ] Build succeeds

---

## Exit Criteria

| Criterion | Status |
|-----------|--------|
| TS interfaces defined | [ ] |
| CL wraps ALL RS functions | [ ] |
| All type mappings implemented | [ ] |
| All error mappings implemented | [ ] |
| CL tests pass | [ ] |
| TS → CL → RS path works | [ ] |
| No direct TS → RS calls | [ ] |

---

## AI Agent Rules (Phase 3)

**MAY:**
- Create TS interface files (NO implementation)
- Create CL adapter code
- Update context/06_mapping_tables.md
- Create CL tests
- Read RS code

**MAY NOT:**
- Edit RS code (except critical bugs)
- Create TS implementation code
- Skip any RS function
- Create direct TS → RS calls

---

## Architecture Validation

The system MUST have this structure:

```
TS (interfaces only)
  ↓ calls
CL (adapters + mappings)
  ↓ calls
RS (faithful clone)
```

**INVALID:**
- TS → RS (direct call)
- TS implementation before Phase 5
- CL bypassing RS

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why It's Wrong |
|--------------|----------------|
| TS implementation code | Too early, breaks isolation |
| Direct TS → RS calls | Bypasses CL, breaks migration |
| Incomplete type mapping | Type errors in Phase 5 |
| Skipped RS functions | Lost functionality |
| No CL tests | No proof of correctness |

---

## Next Phase Trigger

Proceed to Phase 4 when:
- [ ] ALL exit criteria checked
- [ ] Human review of CL architecture (recommended)
- [ ] All CL tests pass
