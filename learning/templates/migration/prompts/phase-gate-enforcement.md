# Phase Gate Enforcement Prompts

Use these prompts to validate phase completion before proceeding.

---

## Phase 0 → 1 Gate Check

```
GATE CHECK: Phase 0 Complete?

VERIFY ALL:
- [ ] context/00_identity.md exists and is complete
- [ ] context/01_dependency_inventory.md has all dependencies
- [ ] context/02_dependency_gaps.md has analysis for each dependency
- [ ] context/03_behavioral_contracts.md has key functions documented
- [ ] context/04_reference_status.md initialized
- [ ] context/05_target_standards.md has draft standards
- [ ] context/06_mapping_tables.md has table structures

IF ANY UNCHECKED: Remain in Phase 0
IF ALL CHECKED: Proceed to Phase 1
```

---

## Phase 1 → 2 Gate Check

```
GATE CHECK: Phase 1 Complete?

VERIFY ALL:
- [ ] Reference System directory exists
- [ ] RS compiles without errors
- [ ] RS runs and produces expected output
- [ ] Characterization tests exist
- [ ] Characterization tests pass (document count: ___)
- [ ] context/04_reference_status.md updated with passing status
- [ ] No target standards applied to RS

IF ANY UNCHECKED: Remain in Phase 1
IF ALL CHECKED: Proceed to Phase 2
```

---

## Phase 2 → 3 Gate Check

```
GATE CHECK: Phase 2 Complete?

VERIFY ALL:
- [ ] context/05_target_standards.md complete
- [ ] Structural rules are specific and enforceable
- [ ] Behavioral rules are specific and enforceable
- [ ] Code rules are specific and enforceable
- [ ] Example implementations exist for each rule category
- [ ] Standards do not conflict with each other

IF ANY UNCHECKED: Remain in Phase 2
IF ALL CHECKED: Proceed to Phase 3
```

---

## Phase 3 → 4 Gate Check

```
GATE CHECK: Phase 3 Complete?

VERIFY ALL:
- [ ] conformance_layer/ directory exists
- [ ] All RS functionality accessible through CL adapters
- [ ] target_system/ has interface definitions
- [ ] TS interfaces match target standards
- [ ] context/06_mapping_tables.md documents all translations
- [ ] TS can call CL (integration test passes)

IF ANY UNCHECKED: Remain in Phase 3
IF ALL CHECKED: Proceed to Phase 4
```

---

## Phase 4 → 5 Gate Check

```
GATE CHECK: Phase 4 Complete?

VERIFY ALL:
- [ ] TS builds with zero warnings
- [ ] All characterization tests pass via TS→CL→RS path
- [ ] Linting passes on TS code
- [ ] Type checking passes on TS code
- [ ] No code has moved from RS to TS
- [ ] TS behavior matches RS behavior exactly

IF ANY UNCHECKED: Remain in Phase 4
IF ALL CHECKED: Proceed to Phase 5
```

---

## Phase 5 → 6 Gate Check (All Slices)

```
GATE CHECK: Phase 5 Complete (All Slices)?

SLICES TO CHECK:
| Slice | Native TS Exists | Differential Tests Pass | Traffic Routed | RS Code Deleted |
|-------|------------------|------------------------|----------------|-----------------|
| {{slice_1}} | [ ] | [ ] | [ ] | [ ] |
| {{slice_2}} | [ ] | [ ] | [ ] | [ ] |
| {{slice_3}} | [ ] | [ ] | [ ] | [ ] |
| ... | [ ] | [ ] | [ ] | [ ] |

VERIFY ALL SLICES COMPLETE:
- [ ] Every slice has native TS implementation
- [ ] Every slice passes differential tests
- [ ] All traffic routes to TS
- [ ] All RS slice code deleted

IF ANY UNCHECKED: Remain in Phase 5
IF ALL CHECKED: Proceed to Phase 6
```

---

## Phase 6 Complete (Migration Done)

```
GATE CHECK: Migration Complete?

VERIFY ALL:
- [ ] reference_system/ deleted or archived
- [ ] conformance_layer/ minimal (only third-party adapters if any)
- [ ] All tests pass against TS only
- [ ] Documentation updated (no RS references)
- [ ] context/ files marked as complete
- [ ] No behavior regressions (all characterization tests pass)

IF ANY UNCHECKED: Migration incomplete
IF ALL CHECKED: MIGRATION COMPLETE 🎉
```

---

## Automated Gate Validation Scripts

### Phase 0 Validation
```bash
#!/bin/bash
# validate-phase-0.sh

echo "Phase 0 Gate Validation"
echo "======================="

check_file() {
  if [ -f "$1" ]; then
    echo "✓ $1 exists"
    return 0
  else
    echo "✗ $1 missing"
    return 1
  fi
}

PASS=0

check_file "context/00_identity.md" || PASS=1
check_file "context/01_dependency_inventory.md" || PASS=1
check_file "context/02_dependency_gaps.md" || PASS=1
check_file "context/03_behavioral_contracts.md" || PASS=1
check_file "context/04_reference_status.md" || PASS=1
check_file "context/05_target_standards.md" || PASS=1
check_file "context/06_mapping_tables.md" || PASS=1

# Check for placeholders
if grep -r "{{" context/ >/dev/null 2>&1; then
  echo "✗ Placeholders remain in context files"
  PASS=1
else
  echo "✓ No placeholders found"
fi

if [ $PASS -eq 0 ]; then
  echo ""
  echo "✅ PHASE 0 COMPLETE - Proceed to Phase 1"
  exit 0
else
  echo ""
  echo "❌ PHASE 0 INCOMPLETE - Do NOT proceed to Phase 1"
  exit 1
fi
```

### Phase 1 Validation
```bash
#!/bin/bash
# validate-phase-1.sh

echo "Phase 1 Gate Validation"
echo "======================="

# Check if RS compiles
echo "Checking if Reference System compiles..."
if cd reference_system && cargo build 2>/dev/null; then
  echo "✓ RS compiles"
  RS_COMPILES=0
else
  echo "✗ RS does not compile"
  RS_COMPILES=1
fi

# Check if characterization tests exist and pass
echo "Checking characterization tests..."
if cargo test --test characterization 2>/dev/null; then
  TEST_COUNT=$(cargo test --test characterization 2>&1 | grep "test result" | awk '{print $4}')
  echo "✓ Characterization tests pass (count: $TEST_COUNT)"
  TESTS_PASS=0
else
  echo "✗ Characterization tests fail or do not exist"
  TESTS_PASS=1
fi

# Check status document
if grep -q "Status: Verified" context/04_reference_status.md 2>/dev/null; then
  echo "✓ RS marked as verified"
  STATUS_OK=0
else
  echo "✗ RS not marked as verified"
  STATUS_OK=1
fi

PASS=$((RS_COMPILES + TESTS_PASS + STATUS_OK))

if [ $PASS -eq 0 ]; then
  echo ""
  echo "✅ PHASE 1 COMPLETE - Proceed to Phase 2"
  exit 0
else
  echo ""
  echo "❌ PHASE 1 INCOMPLETE - Do NOT proceed to Phase 2"
  exit 1
fi
```

---

## Manual Gate Review Checklist

Use this for team review before phase transitions:

### Pre-Phase Transition Meeting Agenda

1. **Review Phase Deliverables**
   - All exit criteria met?
   - All tasks completed?
   - No outstanding blockers?

2. **Run Automated Validation Scripts**
   - Execute phase validation script
   - Review any failures
   - Document exceptions (if any)

3. **Code Review (if applicable)**
   - RS code review (Phase 1)
   - Standards review (Phase 2)
   - CL adapter review (Phase 3)
   - TS code review (Phase 4)

4. **Risk Assessment**
   - Any unresolved dependency gaps?
   - Any known behavioral edge cases?
   - Rollback plan documented?

5. **Team Sign-Off**
   - Migration lead approves
   - Tech lead approves
   - Stakeholders notified

6. **Document Decision**
   - Update context/04_reference_status.md with phase completion
   - Note any deviations or exceptions
   - Document next phase start date

---

## Exception Handling

### When to Waive a Gate Requirement

Exceptions should be RARE. Document in context files:

```markdown
## Phase N Gate Exception

**Requirement Waived:** [specific requirement]
**Reason:** [business justification]
**Risk:** [documented risk]
**Mitigation:** [mitigation plan]
**Approver:** [name, date]
```

### Example Exception
```markdown
## Phase 1 Gate Exception

**Requirement Waived:** Characterization test coverage for legacy admin panel
**Reason:** Admin panel being deprecated in Q2, not migrating
**Risk:** Behavior drift in admin panel if RS is modified
**Mitigation:** RS is frozen, admin panel excluded from scope
**Approver:** Jane Doe, 2025-01-15
```

---

## Rollback from Failed Gate

If gate validation fails:

1. **STOP all work on next phase**
2. **Document failure** in context/04_reference_status.md
3. **Create remediation tasks** to address failures
4. **Re-run gate validation** after remediation
5. **Do NOT proceed** until gate passes

---

## References

- **Phase Guide:** `phases/README.md`
- **Task Template:** `prompts/task-template.md`
- **Control Model:** `prompts/agent-control-model.md`
