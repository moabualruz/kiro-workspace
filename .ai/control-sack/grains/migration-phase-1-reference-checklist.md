---
inclusion: fileMatch
fileMatchPattern: ['**/migration/**', '**/port/**']
---

# Phase 1: Reference System Checklist

**Category:** Migration / Checklist
**Phase:** 1 - Reference System (Faithful Behavioral Clone)
**Gate:** RS runs successfully, characterization tests pass

---

## Prerequisites
- [ ] Phase 0 complete (all context files exist)
- [ ] Source system accessible
- [ ] Target build environment ready

---

## Task Checklist

### 1.1 Setup Reference System
- [ ] Created: RS directory structure
- [ ] Initialized: Build configuration (cargo, npm, etc.)
- [ ] Configured: Dependencies from 01_dependency_inventory.md
- [ ] Documented: RS location in 04_reference_status.md

### 1.2 Mechanical Translation
- [ ] Read source file(s) completely
- [ ] Translate line-by-line (preserve logic, not style)
- [ ] Preserve ALL parameters
- [ ] Preserve ALL error cases
- [ ] Preserve ALL edge cases
- [ ] NO architectural changes
- [ ] NO naming changes (unless language requires)
- [ ] NO refactoring

### 1.3 Behavioral Contracts
- [ ] Each contract from 03_behavioral_contracts.md mapped to RS function
- [ ] Input/output signatures match contracts
- [ ] Side effects documented in code comments
- [ ] Error cases preserved

### 1.4 Characterization Tests
- [ ] Created: test/ directory
- [ ] For each behavioral contract:
  - [ ] Happy path test
  - [ ] Error case tests
  - [ ] Edge case tests
  - [ ] Side effect verification
- [ ] All tests pass
- [ ] No warnings in build

### 1.5 Build Verification
- [ ] RS builds without errors
- [ ] RS builds without warnings
- [ ] All dependencies resolve
- [ ] All tests pass

### 1.6 Documentation
- [ ] Updated: 04_reference_status.md
  - [ ] Status: "Complete"
  - [ ] Test count
  - [ ] Build status
  - [ ] Known limitations
- [ ] Created: RS README with usage examples

---

## Exit Criteria

| Criterion | Status |
|-----------|--------|
| RS builds successfully | [ ] |
| Zero build warnings | [ ] |
| All characterization tests pass | [ ] |
| All behavioral contracts tested | [ ] |
| 04_reference_status.md updated | [ ] |
| No standards applied to RS | [ ] |

---

## AI Agent Rules (Phase 1)

**MAY:**
- Edit RS files
- Add characterization tests
- Update context/04_reference_status.md
- Read source system files
- Install dependencies

**MAY NOT:**
- Apply target standards to RS
- Refactor RS code
- Change RS architecture
- Create CL or TS code
- Skip any behavioral contract

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why It's Wrong |
|--------------|----------------|
| "Improved" RS structure | RS must be faithful, not improved |
| Skipped edge cases | Behavior will drift |
| Applied standards early | Breaks faithful translation |
| No characterization tests | No proof of correctness |
| Warnings ignored | Breaks build discipline |

---

## Next Phase Trigger

Proceed to Phase 2 when:
- [ ] ALL exit criteria checked
- [ ] Human review of characterization tests (recommended)
- [ ] RS runs identically to source system
