---
inclusion: fileMatch
fileMatchPattern: ['**/migration/**', '**/port/**']
---

# Phase 4: Alignment Validation Checklist

**Category:** Migration / Checklist
**Phase:** 4 - Alignment Validation (Prove Correctness Before Movement)
**Gate:** TS→CL→RS output matches RS direct output, zero divergence

---

## Prerequisites
- [ ] Phase 3 complete (CL wraps RS, TS interfaces exist)
- [ ] CL tests pass
- [ ] RS characterization tests pass

---

## Task Checklist

### 4.1 Differential Test Setup
- [ ] Created: alignment_tests/ directory
- [ ] For each behavioral contract:
  - [ ] Test RS directly
  - [ ] Test TS→CL→RS path
  - [ ] Compare outputs (must be identical)

### 4.2 Output Validation
- [ ] For each test case:
  - [ ] RS output captured
  - [ ] TS→CL→RS output captured
  - [ ] Outputs compared byte-by-byte (or equivalent)
  - [ ] Differences documented
  - [ ] Differences resolved

### 4.3 Error Path Validation
- [ ] For each error case:
  - [ ] RS error behavior documented
  - [ ] TS→CL→RS error behavior documented
  - [ ] Error types match
  - [ ] Error messages preserved
  - [ ] Error context preserved

### 4.4 Side Effect Validation
- [ ] For each side effect:
  - [ ] RS side effect documented
  - [ ] TS→CL→RS side effect documented
  - [ ] Side effects identical
  - [ ] Timing/ordering preserved

### 4.5 Performance Baseline
- [ ] RS performance measured
- [ ] TS→CL→RS performance measured
- [ ] Overhead documented
- [ ] No unexpected performance degradation

### 4.6 Gap Documentation
- [ ] All divergences documented
- [ ] For each divergence:
  - [ ] Root cause identified
  - [ ] Fix implemented (in CL, not RS)
  - [ ] Re-tested
  - [ ] Zero divergence confirmed

### 4.7 Alignment Report
- [ ] Created: ALIGNMENT_REPORT.md
- [ ] Test results documented
- [ ] All divergences resolved
- [ ] Performance baseline recorded
- [ ] Confidence level: 100%

---

## Exit Criteria

| Criterion | Status |
|-----------|--------|
| All differential tests pass | [ ] |
| Zero output divergence | [ ] |
| Error paths identical | [ ] |
| Side effects identical | [ ] |
| Performance acceptable | [ ] |
| ALIGNMENT_REPORT.md complete | [ ] |

---

## AI Agent Rules (Phase 4)

**MAY:**
- Create alignment tests
- Fix divergences in CL
- Update context files
- Measure performance
- Read RS and CL code

**MAY NOT:**
- Edit RS code (except critical bugs)
- Create TS implementation code
- Move code from RS to TS
- Skip any divergence

---

## Divergence Resolution Rules

When divergence found:

1. **Identify**: Document exact difference
2. **Root Cause**: Why does output differ?
3. **Fix Location**: Always fix in CL (not RS)
4. **Verify**: Re-run differential test
5. **Document**: Record in ALIGNMENT_REPORT.md

**NEVER:**
- Ignore divergence
- Change RS to match TS
- Mark test as "acceptable difference"

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why It's Wrong |
|--------------|----------------|
| "Close enough" output | Behavior WILL drift |
| Skipped error cases | Lost error handling |
| Changed RS to match TS | RS no longer faithful |
| Moved code early | Broke isolation |
| No performance baseline | Can't detect regressions |

---

## Confidence Validation

Ask these questions:

- [ ] Can I deploy TS→CL→RS to production?
- [ ] Would users notice ANY difference?
- [ ] Are ALL edge cases tested?
- [ ] Are ALL error cases tested?
- [ ] Is performance acceptable?

**If ANY answer is "no" → Phase 4 NOT complete**

---

## Next Phase Trigger

Proceed to Phase 5 when:
- [ ] ALL exit criteria checked
- [ ] Human review of alignment report (recommended)
- [ ] 100% confidence in behavioral parity
