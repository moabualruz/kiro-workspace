# Specification Completion Gates (Post-Review Gap Fix Workflow)

**Category:** Workspace Governance

**Version:** 1.0  
**Date:** 2025-12-23  
**Authority:** AGENTS.md (Post-Review Gap Fix Workflow section)

**Purpose:**  
Define the mandatory workflow to complete a specification AFTER initial implementation. This ensures no specification is marked complete without comprehensive gap analysis, fixes, and traceability verification.

---

## Core Principle

**NO SPECIFICATION IS COMPLETE WITHOUT THIS WORKFLOW.**

A spec is only truly complete when:
1. All requirements are implemented AND verified
2. All gaps between code and requirements are identified AND fixed
3. All code changes are tested AND validated
4. All steering & learning documents are created AND linked
5. All traceability is complete AND verified

---

## Quick Reference (5-Phase Workflow)

| Phase | Purpose | Deliverable | Duration | Pass Criteria |
|-------|---------|-------------|----------|---|
| **Code Review** | Identify gaps between code & requirements | CODE_REVIEW_GAPS.md | 20-30% | All gaps documented, categorized, prioritized |
| **Gap Fixes** | Implement all identified gaps | Modified code + tests | 40-50% | All fixes tested, 100% tests passing |
| **Steering & Learning** | Document patterns for future prevention | Learning + steering docs | 10-15% | Both created, linked, indexed |
| **Update Spec Status** | Mark complete in all spec files | Updated spec metadata | 5% | All status files marked "COMPLETE" |
| **Final Verification** | Verify all gates passed | Verification checklist completed | 5% | 14/14 items checked ✓ |

---

## Phase 1: Code Review (Identify Gaps)

### Trigger

When implementation is complete and tests pass (100%), code review begins.

### Workflow

1. **Read full requirements.md** - Understand every acceptance criterion
2. **Scan implementation code** - Check what was actually implemented
3. **Identify mismatches** - Document all cases where code ≠ requirements
4. **Categorize gaps:**
   - **Functional gaps:** Feature not implemented
   - **Quality gaps:** Code missing error handling, logging, validation
   - **Documentation gaps:** Missing comments, design decisions undocumented
   - **Test gaps:** Missing test cases for edge cases
   - **Architecture gaps:** Implementation doesn't match design.md
5. **Create CODE_REVIEW_GAPS.md** in spec directory with:
   - Gap ID (GAP-001, GAP-002, ...)
   - Category (functional|quality|documentation|test|architecture)
   - Description (what's missing)
   - Impact (why it matters)
   - Requirement reference (which acceptance criterion)
   - Priority (critical|high|medium|low)
   - Acceptance criteria for fix

### Example Gap Entry

```markdown
## GAP-001: Index Update Integration
**Category:** Functional  
**Status:** Identified  
**Requirement Ref:** REQ-EDIT-001 (Section 3.2)  
**Priority:** Critical  
**Description:**  
Watch loop detects file changes but doesn't call index update function. Tests pass because no integration test for watch → index flow.

**Impact:** Index becomes stale after file edits, breaking search results

**Fix Acceptance Criteria:**
- [ ] Update index after apply_edit completes
- [ ] Add integration test for watch → index flow
- [ ] Verify test passes with 100% coverage
```

### Completion Criteria

- [ ] CODE_REVIEW_GAPS.md exists with all gaps documented
- [ ] Each gap has ID, category, requirement reference
- [ ] All gaps prioritized
- [ ] At least one owner identified for each gap
- [ ] No gaps discovered during gap fix phase

---

## Phase 2: Gap Fixes (Implement All Fixes)

### Trigger

CODE_REVIEW_GAPS.md exists with all gaps identified and prioritized.

### Workflow

1. **Sort gaps by priority** - Fix critical → high → medium → low
2. **For each gap:**
   - Create branch or note in task tracking
   - Implement fix
   - Write/update tests
   - Run full test suite
   - Verify fix doesn't break existing tests
   - Update gap status in CODE_REVIEW_GAPS.md
3. **Run final full suite** - Verify all tests passing, zero warnings
4. **Update GAP_FIX_IMPLEMENTATION_PLAN.md** with:
   - All gaps from CODE_REVIEW_GAPS.md
   - Implementation status (pending|in-progress|fixed|verified)
   - Code changes for each gap
   - Test coverage for each gap

### Example Gap Fix

```markdown
## GAP-001 FIX: Index Update Integration

**Status:** ✅ FIXED AND VERIFIED

**Code Changes:**
- File: projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs
- Lines: 268-280 (watch_event_handler)
- Change: Call index_update_for_changes() after apply_edit success

**Test Changes:**
- File: projects/ricecoder/crates/ricegrep/tests/integration_tests.rs
- Test: test_watch_triggers_index_update
- Status: ✅ PASSING (100% coverage for gap)

**Verification:**
- Full suite: 56/56 PASSING
- Warnings: 0
- Coverage: 95%+
```

### Completion Criteria

- [ ] All critical gaps fixed and tested
- [ ] All high gaps fixed and tested
- [ ] All medium gaps fixed and tested
- [ ] 100% tests passing
- [ ] Zero compilation warnings
- [ ] Zero code review warnings
- [ ] All gap statuses marked "FIXED AND VERIFIED"
- [ ] GAP_FIX_IMPLEMENTATION_PLAN.md complete

---

## Phase 3: Steering & Learning Update

### Trigger

All gaps fixed, all tests passing, ready to document patterns.

### Workflow

1. **Analyze gap patterns** - What gaps occurred most? What could prevent them?
2. **Create/update learning docs:**
   - Location: `learning/knowledge-base/[domain]/[pattern-name].md` OR `learning/best-practices/[domain]/[pattern-name].md`
   - Content:
     - WHY the pattern exists (from gaps discovered)
     - WHEN to use it (from gap discovery context)
     - HOW to implement it (solutions from gap fixes)
     - CODE EXAMPLES from actual fixes
     - ANTI-PATTERNS (what to avoid - from the gaps themselves)
   - Example: If gap discovered "missing error type discrimination", create `learning/knowledge-base/code-quality/error-type-discrimination.md`

3. **Create/update steering doc:**
   - Location: `.ai/control-sack/grains/[category]-[pattern-name].md`
   - Content:
     - Link to learning doc
     - Summary of pattern (for fast reference)
     - Project-specific rules/constraints
     - When to apply
     - Code examples or patterns
   - Example: Create `.ai/control-sack/grains/quality-error-handling-steering.md` linking to learning doc

4. **Update INDEX.md:**
   - Add new steering doc to `.ai/control-sack/grains/INDEX.md`
   - Add to correct category
   - Ensure link references are correct

### Example Learning + Steering Creation

From gap analysis → pattern identified → docs created:

```
GAP ANALYSIS:
→ Multiple gaps: "apply_edit didn't handle specific error types"
→ Pattern discovered: "Need type-discriminated error handling"

LEARNING DOC:
learning/knowledge-base/code-quality/error-type-discrimination.md
- WHY: Different errors need different recovery strategies
- WHEN: All I/O operations
- HOW: Use std::io::ErrorKind matching
- CODE: Examples from gap fixes
- ANTI: Don't catch generic errors

STEERING DOC:
.ai/control-sack/grains/quality-error-handling-steering.md
- References: error-type-discrimination.md
- Rule 1: All I/O in edit operations MUST type-discriminate
- Rule 2: Pattern: See quality-error-handling-steering.md
- Code example: RiceGrep apply_edit implementation
```

### Completion Criteria

- [ ] At least one learning doc created/updated for gap patterns
- [ ] At least one steering doc created/updated referencing learning
- [ ] All steering docs linked to learning docs
- [ ] INDEX.md updated with new steering entries
- [ ] New steering docs follow `.ai/control-sack/grains/` naming conventions
- [ ] No duplicate docs created (verify before creating)

---

## Phase 4: Update Spec Status Files

### Trigger

All gaps fixed, learning & steering created, ready to mark spec complete.

### Workflow

1. **Update requirements.md:**
   - Mark section header: `✅ COMPLETE`
   - Add summary: "All requirements implemented and verified through gap fix workflow"
   - Reference CODE_REVIEW_GAPS.md
   - Reference GAP_FIX_IMPLEMENTATION_PLAN.md

2. **Update design.md:**
   - Mark section header: `✅ COMPLETE`
   - Add summary: "Design verified through implementation; no architecture gaps"

3. **Update tasks.md:**
   - Mark all tasks as `[x] COMPLETE`
   - Add subsection: "## Gap Fixes Completed"
   - List all GAP-XXX items with status
   - Reference CODE_REVIEW_GAPS.md

4. **Create IMPLEMENTATION_COMPLETE.md** (if not exists) with:
   - Completion date
   - Requirements: X/X met
   - Tests: Y/Y passing
   - Warnings: 0
   - Gap fixes: Z applied
   - Steering/Learning: N docs created
   - Traceability matrix: Requirements → Code → Tests

5. **Update .agent-routing.json:**
   - Set status: `"complete"`
   - Set completion_date: today's date
   - Verify all metrics filled
   - Example:
   ```json
   {
     "status": "COMPLETE",
     "completion_date": "2025-12-23",
     "completion_metrics": {
       "requirements_met": 10,
       "requirements_total": 10,
       "tests_passing": 56,
       "compilation_warnings": 0,
       "gap_fixes_applied": 3
     }
   }
   ```

### Completion Criteria

- [ ] requirements.md marked ✅ COMPLETE with summary
- [ ] design.md marked ✅ COMPLETE
- [ ] tasks.md marked ✅ COMPLETE with all tasks [x]
- [ ] IMPLEMENTATION_COMPLETE.md created with metrics
- [ ] .agent-routing.json status set to "COMPLETE"
- [ ] completion_date field updated
- [ ] All gap fix information in spec status files

---

## Phase 5: Final Verification Checklist

### Gate Check (DO NOT SKIP)

Before marking any spec as complete, verify ALL items:

- [ ] **Code Quality**
  - [ ] 100% tests passing (no skipped tests)
  - [ ] 0 compilation warnings
  - [ ] 0 code review violations
  - [ ] No TODO/FIXME left in production code

- [ ] **Gap Fixes**
  - [ ] All gaps from CODE_REVIEW_GAPS.md fixed
  - [ ] All fixes verified through tests
  - [ ] All fixes tested with edge cases
  - [ ] No regressions in existing tests

- [ ] **Documentation & Traceability**
  - [ ] CODE_REVIEW_GAPS.md complete
  - [ ] GAP_FIX_IMPLEMENTATION_PLAN.md complete
  - [ ] All gaps → fixes → tests traced
  - [ ] Requirements → Design → Code traceability verified

- [ ] **Steering & Learning**
  - [ ] At least one learning doc created for gap patterns
  - [ ] At least one steering doc created/updated
  - [ ] Steering docs linked to learning docs
  - [ ] INDEX.md updated with new entries
  - [ ] Follow naming conventions

- [ ] **Spec Status**
  - [ ] requirements.md marked ✅ COMPLETE
  - [ ] design.md marked ✅ COMPLETE
  - [ ] tasks.md marked ✅ COMPLETE
  - [ ] IMPLEMENTATION_COMPLETE.md created
  - [ ] .agent-routing.json status = "COMPLETE"

- [ ] **User Verification**
  - [ ] Spec owner/user reviewed gap fixes
  - [ ] Spec owner/user approved completion
  - [ ] No outstanding user questions

### Non-Negotiable Rule

**DO NOT mark `.agent-routing.json` status as `"complete"` if ANY checkbox is unchecked.**

If stuck on any item:
1. Mark as blocked
2. Document blocker
3. Escalate to user
4. Proceed only after user confirms fix or exception

---

## Completion Declaration

A specification is COMPLETE when:

```
All 14 verification items = ✅ CHECKED
AND
.agent-routing.json status = "COMPLETE"
AND
.agent-routing.json completion_date = today
```

---

## Reference

- **AGENTS.md** - Post-Review Gap Fix Workflow section (parent document)
- **QWEN.md** - Authority order and SSD workflow enforcement
- **workspace-spec-steering.md** - Spec archiving rules
- **learning/knowledge-base/specification-driven-development/** - SSD methodology

---

## Keywords for Loading This Document

When agent detects:
- "spec complete"
- "mark complete"
- "gap fix"
- "verification checklist"
- "post-review"
- "code review gaps"

→ Load this document immediately.
