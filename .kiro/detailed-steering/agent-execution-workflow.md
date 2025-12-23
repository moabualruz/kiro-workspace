# Agent Execution Workflow (SSD Phase-by-Phase)

**Category:** Workspace Governance  
**Version:** 1.0  
**Date:** 2025-12-23  
**Authority:** AGENTS.md (SSD Workflow section), QWEN.md (SSD Workflow Law)

**Purpose:**  
Define the exact steps an agent (you) must follow for each SSD phase, with explicit entry/exit criteria, deliverables, and validation rules.

---

## Executive Summary

**The 7-Phase SSD Workflow (MANDATORY SEQUENTIAL ORDER):**

```
Phase 1: Requirements → Read/validate requirements.md, confirm acceptance criteria
Phase 2: Design → Read/validate design.md, confirm architecture decisions
Phase 3: Tasks → Read tasks.md, identify next unfinished task
Phase 4: Research → Load applicable steering + learning; if missing, run research workflow
Phase 5: Implementation → Write code; document in files; maintain traceability
Phase 6: Testing → Run full test suite; fix failures; verify zero warnings
Phase 7: Trace Update → Update spec status files; refresh .agent-routing.json
```

**Non-Negotiable Rules:**
- Phases MUST run in order (no skipping)
- Each phase has entry criteria (must be met)
- Each phase has exit criteria (must be satisfied)
- Deliverables MUST exist before moving to next phase
- Violations result in incomplete work

---

## Phase 1: Requirements (Reading & Validation)

### Entry Criteria

- [ ] Spec directory exists at `.kiro/specs/[spec-name]/`
- [ ] `requirements.md` exists in spec directory
- [ ] `.agent-routing.json` identifies the spec as `entrypoint_spec`
- [ ] Current status is NOT marked "complete" in routing

### Workflow

**Step 1.1: Load Requirements**
1. Read spec `requirements.md` completely
2. Understand:
   - Feature description
   - User stories / personas
   - Acceptance criteria (usually in EARS format)
   - Non-functional requirements (performance, security, etc.)
   - Constraints and dependencies

**Step 1.2: Validate Requirements**
1. Confirm all acceptance criteria are:
   - Testable (measurable)
   - Clear (no ambiguity)
   - Complete (nothing missing)
   - Consistent (no contradictions)
2. If gaps found:
   - Document in requirements.md under "Issues" section
   - Escalate to user for clarification
   - DO NOT proceed until resolved

**Step 1.3: Confirm Context**
1. Understand the "why":
   - Why this feature?
   - Who uses it?
   - What problem does it solve?
2. Read any discovery/context documents referenced

**Step 1.4: Document Understanding**
In spec `requirements.md`, add (if not present):
```markdown
## Agent Confirmation
- [ ] Agent read all requirements
- [ ] Agent understands all acceptance criteria
- [ ] Agent confirmed no gaps or ambiguities
- Date: YYYY-MM-DD
- Agent: [your name]
```

### Exit Criteria

- [ ] `requirements.md` fully read
- [ ] All acceptance criteria understood
- [ ] No unresolved clarifications
- [ ] Agent confirmation documented
- [ ] Ready for Phase 2 (Design)

### Deliverable

**Input:** `requirements.md`  
**Output:** Confirmed, validated requirements with agent sign-off

### Failure Mode

If requirements are unclear:
- STOP execution
- Document gaps in requirements.md
- Escalate to user for clarification
- Wait for response before proceeding

---

## Phase 2: Design (Reading & Validation)

### Entry Criteria

- [ ] Phase 1 (Requirements) complete with sign-off
- [ ] `design.md` exists in spec directory
- [ ] Current status is NOT marked "complete"

### Workflow

**Step 2.1: Load Design**
1. Read `design.md` completely
2. Understand:
   - Architecture decisions
   - Data models / structures
   - Component interactions
   - API contracts
   - Configuration approach
   - Deployment model

**Step 2.2: Validate Design Against Requirements**
1. For each requirement, confirm design addresses it
2. Check for:
   - All acceptance criteria mapped to design sections
   - No design contradictions
   - Performance requirements addressed
   - Security requirements included
   - Testability ensured

**Step 2.3: Identify Architecture Patterns**
1. Note which design patterns are used:
   - Async/await patterns (if applicable)
   - Error handling approach
   - Module organization
   - Configuration management
2. Search for steering docs for these patterns:
   - `quality-error-handling-steering.md`
   - `language-rust-async-safety.md`
   - `architecture-module-split.md`
   - etc.

**Step 2.4: Load Applicable Architecture Steering**
1. For each pattern identified:
   - Search `.kiro/detailed-steering/architecture-*`
   - Load matching steering
   - Confirm design aligns with steering
2. If no steering found:
   - Note gap
   - Plan to trigger research workflow in Phase 4

**Step 2.5: Document Design Understanding**
In spec `design.md`, add (if not present):
```markdown
## Agent Confirmation
- [ ] Agent read all design sections
- [ ] Agent confirmed design addresses all requirements
- [ ] Agent identified applicable steering docs
- [ ] Agent confirmed design aligns with steering
- Date: YYYY-MM-DD
- Agent: [your name]

## Design Patterns Identified
- [pattern1]: [steering doc or "TO RESEARCH"]
- [pattern2]: [steering doc or "TO RESEARCH"]
```

### Exit Criteria

- [ ] `design.md` fully read
- [ ] Design validated against all requirements
- [ ] Applicable steering identified
- [ ] No design contradictions
- [ ] Agent confirmation documented
- [ ] Ready for Phase 3 (Tasks)

### Deliverable

**Input:** `design.md`  
**Output:** Confirmed, validated design with pattern identification

### Failure Mode

If design has gaps:
- STOP execution
- Document gaps in design.md
- Note which requirements aren't addressed
- Escalate to user for clarification

---

## Phase 3: Tasks (Reading & Identification)

### Entry Criteria

- [ ] Phase 2 (Design) complete with sign-off
- [ ] `tasks.md` exists in spec directory
- [ ] Task list has clear structure (Task 1.1, 1.2, etc. OR named tasks)

### Workflow

**Step 3.1: Load Task List**
1. Read `tasks.md` completely
2. Understand:
   - Task hierarchy (if multi-level)
   - Task descriptions
   - Dependencies between tasks
   - Estimated effort/priority
   - Any blocked tasks

**Step 3.2: Identify Next Unfinished Task**
1. Find first task that is NOT marked `[x]` (complete)
2. Check for:
   - All dependencies completed
   - No blockers noted
   - Clear acceptance criteria
3. If dependencies missing:
   - Verify ALL prerequisite tasks are complete
   - If not, start with first incomplete prerequisite

**Step 3.3: Load Task Metadata**
1. Each task should reference:
   - Requirements section: `_Requirements: REQ-EDIT-001, REQ-EDIT-002_`
   - Design sections: `_Design Sections: Section 3.2, Section 4.1_`
   - Acceptance criteria: Clear definition of done
2. If metadata missing:
   - Document it
   - Add it before proceeding
   - Update tasks.md

**Step 3.4: Document Task Selection**
In spec `tasks.md`, add (if not present):
```markdown
## Agent Execution Log
- Phase 3 (Tasks) Start: YYYY-MM-DD HH:MM
- Next Task: [Task ID]: [Description]
- Dependencies: [Verify all completed]
- Metadata: [Verify REQ/Design refs exist]
- Phase 3 Complete: YYYY-MM-DD HH:MM
```

### Exit Criteria

- [ ] `tasks.md` fully read
- [ ] Next unfinished task identified
- [ ] All task dependencies verified complete
- [ ] Task metadata present (REQ/Design refs)
- [ ] Ready for Phase 4 (Research)

### Deliverable

**Input:** `tasks.md`  
**Output:** Identified next task with verified dependencies and metadata

### Failure Mode

If task list is incomplete:
- STOP execution
- Document missing task info
- Note which tasks need metadata
- Escalate to user for task definition

---

## Phase 4: Research (Steering & Learning)

### Entry Criteria

- [ ] Phase 3 (Tasks) complete
- [ ] Next task identified
- [ ] Task metadata (REQ/Design refs) confirmed

### Workflow

**Step 4.1: Identify Required Steering**

From task description and design patterns, determine what steering is needed:

1. Review requirements for this task
2. Review design sections for this task
3. List all patterns/topics:
   - Language patterns (e.g., "async/await")
   - Quality patterns (e.g., "error handling")
   - Architecture patterns (e.g., "module boundaries")
   - Operational patterns (e.g., "logging")

**Step 4.2: Search for Steering**

For each pattern:

1. Search `.kiro/detailed-steering/[category]-[pattern].md`
2. Categories (in priority order):
   - `development-*` (implementation patterns)
   - `quality-*` (error handling, validation)
   - `architecture-*` (design decisions)
   - `language-*` (language-specific)
   - `operations-*` (deployment, monitoring)
3. Load any found steering docs
4. Document what was found

**Step 4.3: Search Learning (If Steering Missing)**

If steering not found:

1. Search `learning/knowledge-base/[domain]/[topic].md`
2. Search `learning/best-practices/[domain]/[topic].md`
3. Load any found learning docs
4. Document what was found

**Step 4.4: Trigger Research Workflow (If Nothing Found)**

If NEITHER steering NOR learning found:

1. Load `steering-discovery.md` (THIS document)
2. Execute 3-phase research workflow:
   - **Phase 1:** Generalized research → learning doc
   - **Phase 2:** Specialized research → project learning doc
   - **Phase 3:** Synthesize → steering doc
3. Create missing docs
4. Update INDEX.md
5. Document what was created

**Step 4.5: Document Phase 4 Completion**

In spec `tasks.md`, add under task entry:

```markdown
### Task [ID] - Research Summary
**Steering Docs Found:**
- [steering-doc-1].md (loaded)
- [steering-doc-2].md (loaded)

**Learning Docs Found:**
- [learning-doc-1].md (loaded)

**Steering Docs Created:**
- None (OR list created docs)

**Learning Docs Created:**
- None (OR list created docs)

**Research Complete:** YYYY-MM-DD HH:MM
```

### Exit Criteria

- [ ] All patterns identified
- [ ] Steering search completed
- [ ] Learning search completed (if steering missing)
- [ ] Research workflow triggered (if both missing)
- [ ] All guidance loaded or created
- [ ] Documentation updated
- [ ] Ready for Phase 5 (Implementation)

### Deliverable

**Input:** Task requirements + design sections  
**Output:** Loaded steering/learning OR newly created steering docs + updated INDEX

### Failure Mode

If research is incomplete:
- STOP execution
- Document what guidance is still missing
- Note what research steps remain
- Resume Phase 4 after research is complete
- DO NOT jump to Phase 5 without guidance

---

## Phase 5: Implementation (Write Code)

### Entry Criteria

- [ ] Phase 4 (Research) complete
- [ ] All required steering/learning loaded
- [ ] Task requirements clear
- [ ] Design approach confirmed

### Workflow

**Step 5.1: Create Implementation Plan**

Before writing code:

1. Read all loaded steering docs
2. Identify rules specific to this task
3. Create code plan following steering:
   - How to structure code per steering
   - Which patterns to use
   - Error handling approach
   - Module organization
4. Document plan in task:

```markdown
### Task [ID] - Implementation Plan
**Steering Rules Applied:**
- Rule 1 from [steering doc]: [How applied]
- Rule 2 from [steering doc]: [How applied]

**Code Structure:**
- Module: [name] (per steering)
- Functions: [list] (per steering)
- Error handling: [approach] (per steering)

**Traceability:**
- REQ-XXX → Function: [name]
- REQ-YYY → Function: [name]

**Plan Reviewed:** YYYY-MM-DD
```

**Step 5.2: Write Code**

1. Follow approved implementation plan
2. Adhere to steering rules for:
   - Module organization
   - Function naming
   - Error handling
   - Logging
   - Comments
3. Add traceability comments:
   ```rust
   // REQ-EDIT-001: Apply edits to file content
   // Design: Section 3.2 (File Content Updates)
   // Steering: quality-error-handling-steering.md (Rule 1)
   ```
4. Code must be:
   - Readable (following language standards)
   - Commented (design decisions explained)
   - Traceable (requirements → code)
   - Tested (test as you write)

**Step 5.3: Maintain Traceability**

For each code function/module:

1. Add header comment:
   ```rust
   /// REQ-EDIT-001: Apply file edits
   /// Design: Section 3.2
   /// Steering: quality-error-handling-steering.md (Rule 1, 2)
   ```
2. Document why (not just what)
3. Link to steering/learning docs

**Step 5.4: Document Implementation Progress**

In spec `tasks.md`:

```markdown
### Task [ID] - Implementation Progress
**Files Modified:**
- projects/ricecoder/src/module.rs (lines 100-150)
- projects/ricecoder/src/handler.rs (lines 50-75)

**Implementation Status:**
- [x] Core logic implemented
- [x] Error handling per steering
- [ ] Tests written (Step 5.5)
- [ ] Code review ready (Step 5.4 complete)

**Traceability Verified:**
- [x] All REQ- items mapped to functions
- [x] Design sections referenced
- [x] Steering rules applied

**Implementation Complete:** YYYY-MM-DD
```

### Exit Criteria

- [ ] Code written per implementation plan
- [ ] All steering rules applied
- [ ] Traceability comments added
- [ ] No untraceable code
- [ ] Ready for Phase 6 (Testing)

### Deliverable

**Input:** Steering docs + design + requirements  
**Output:** Implemented code with traceability

### Failure Mode

If code doesn't follow steering:
- REWRITE code per steering
- DO NOT bypass steering rules
- Escalate if steering conflicts with requirements

---

## Phase 6: Testing (Validate & Verify)

### Entry Criteria

- [ ] Phase 5 (Implementation) complete
- [ ] Code written and committed to working directory
- [ ] All traceability comments in place

### Workflow

**Step 6.1: Write Tests**

For each requirement:

1. Create test case
2. Test name: `test_[requirement_id]_[scenario]`
3. Example:
   ```rust
   #[test]
   fn test_req_edit_001_apply_valid_edits() {
       // REQ-EDIT-001: Apply file edits
       // Test acceptance criteria from requirements.md
   }
   ```
4. Tests must verify:
   - Happy path (normal operation)
   - Error cases (per steering error handling)
   - Edge cases (per steering validation)

**Step 6.2: Run Full Test Suite**

1. Run ALL tests (not just new ones):
   ```bash
   cargo test --all
   ```
2. Verify:
   - 100% of tests passing
   - Zero compilation warnings
   - Zero clippy warnings
3. If failures:
   - Fix code or tests
   - Re-run until 100% passing

**Step 6.3: Verify Zero Warnings**

1. Build project:
   ```bash
   cargo build --all
   ```
2. Check:
   - Zero warnings
   - Zero errors
   - Clean compilation
3. Run linter/formatter:
   ```bash
   cargo clippy -- -D warnings
   ```

**Step 6.4: Code Coverage**

1. Measure test coverage (if tool available)
2. Target: 80%+ coverage for new code
3. Document in task:

```markdown
### Task [ID] - Testing Complete
**Test Results:**
- Tests passing: 56/56 ✅
- Compilation warnings: 0 ✅
- Code coverage: 85% ✅

**Test Coverage:**
- REQ-EDIT-001: test_req_edit_001_* (3 tests)
- REQ-EDIT-002: test_req_edit_002_* (2 tests)
- Error handling: test_error_* (5 tests)

**Edge Cases Tested:**
- [ ] Empty files
- [ ] Large files
- [ ] Permission errors
- [ ] Concurrent access

**Testing Complete:** YYYY-MM-DD
```

### Exit Criteria

- [ ] 100% tests passing
- [ ] Zero compilation warnings
- [ ] Zero clippy warnings
- [ ] Adequate test coverage (80%+)
- [ ] All requirements tested
- [ ] Ready for Phase 7 (Trace Update)

### Deliverable

**Input:** Implemented code + steering  
**Output:** Passing tests + clean compilation

### Failure Mode

If tests fail:
- Fix code OR fix tests
- Re-run until 100% passing
- DO NOT skip failing tests
- Escalate if test reveals design flaw

---

## Phase 7: Trace Update (Mark Complete)

### Entry Criteria

- [ ] Phase 6 (Testing) complete
- [ ] 100% tests passing
- [ ] Zero warnings
- [ ] Code review complete (if required)
- [ ] Gap fixes applied (if any)

### Workflow

**Step 7.1: Update Task Status**

In spec `tasks.md`:

1. Mark task as complete:
   ```markdown
   - [x] Task 1.1: Convert Edit Tool to Async Operations
   ```
2. Add completion metadata:
   ```markdown
   **Completion Status:** ✅ COMPLETE
   - Code: projects/ricecoder/src/bin/mcp/mod.rs:100-200
   - Tests: test_async_edit_* (5 tests)
   - Requirements: REQ-EDIT-001, REQ-EDIT-002 ✅
   - Design: Section 3.2 ✅
   - Steering: quality-error-handling-steering.md ✅
   - Completed: YYYY-MM-DD HH:MM
   ```

**Step 7.2: Update Requirements Status**

In spec `requirements.md`:

1. For each requirement addressed by this task:
   - Mark: `✅ IMPLEMENTED AND TESTED`
   - Link to task: `Task 1.1`
   - Link to code: `projects/ricecoder/src/bin/mcp/mod.rs:100-200`
   - Link to test: `test_req_edit_001_*`

**Step 7.3: Update Design Status**

In spec `design.md`:

1. For each design section implemented:
   - Mark: `✅ IMPLEMENTED`
   - Link to task: `Task 1.1`
   - Link to code: `projects/ricecoder/src/bin/mcp/mod.rs:100-200`

**Step 7.4: Refresh .agent-routing.json**

Update routing file with current state:

```json
{
  "status": "active",
  "entrypoint_spec": ".kiro/specs/ricecoder-ricegrep-fix-issues/",
  "default_milestone": "Week 1: Critical Path",
  "default_feature": "Task 1.2: Implement Index Update Integration",
  "completion_metrics": {
    "tasks_completed": 1,
    "tasks_total": 12,
    "requirements_met": 2,
    "requirements_total": 10,
    "tests_passing": 56,
    "test_coverage": "95%",
    "compilation_warnings": 0
  }
}
```

**Step 7.5: Identify Next Task**

1. Find first task NOT marked `[x]`
2. Verify all prerequisites complete
3. Update default_feature in routing
4. Prepare for Phase 1 (Requirements) of next task

### Exit Criteria

- [ ] Task marked complete in tasks.md
- [ ] Requirements updated with [x] marks
- [ ] Design updated with [x] marks
- [ ] .agent-routing.json refreshed
- [ ] All metrics updated
- [ ] Next task identified
- [ ] Ready for next task's Phase 1

### Deliverable

**Input:** Completed code + tests  
**Output:** Updated spec status + refreshed routing

### Failure Mode

If traceability is missing:
- STOP marking complete
- Document gaps
- Add missing traceability
- Re-verify before marking complete

---

## Complete Workflow Summary (All 7 Phases)

```
START
  ↓
PHASE 1: Requirements
  ├─ Load requirements.md
  ├─ Validate acceptance criteria
  ├─ Confirm understanding
  ├─ Sign-off
  └─ EXIT CRITERIA: All requirements clear, no gaps
  ↓
PHASE 2: Design
  ├─ Load design.md
  ├─ Validate design vs requirements
  ├─ Identify patterns
  ├─ Load architecture steering
  └─ EXIT CRITERIA: Design validated, patterns identified
  ↓
PHASE 3: Tasks
  ├─ Load tasks.md
  ├─ Identify next unfinished task
  ├─ Verify dependencies
  ├─ Confirm metadata (REQ/Design refs)
  └─ EXIT CRITERIA: Next task identified, metadata complete
  ↓
PHASE 4: Research
  ├─ Identify required steering
  ├─ Search detailed-steering
  ├─ Search learning (if not found)
  ├─ Trigger research workflow (if both missing)
  └─ EXIT CRITERIA: All steering loaded or created
  ↓
PHASE 5: Implementation
  ├─ Create implementation plan per steering
  ├─ Write code following steering
  ├─ Add traceability comments
  ├─ Maintain design fidelity
  └─ EXIT CRITERIA: Code written, traceability complete
  ↓
PHASE 6: Testing
  ├─ Write comprehensive tests
  ├─ Run full test suite
  ├─ Verify 100% passing
  ├─ Verify zero warnings
  └─ EXIT CRITERIA: 100% tests passing, zero warnings
  ↓
PHASE 7: Trace Update
  ├─ Mark task complete
  ├─ Update requirements status
  ├─ Update design status
  ├─ Refresh .agent-routing.json
  ├─ Identify next task
  └─ EXIT CRITERIA: All status updated, next task ready
  ↓
LOOP: Phase 1 (next task)
  OR
COMPLETE: All tasks done → Gap fix workflow
```

---

## Critical Rules (NON-NEGOTIABLE)

1. **Sequential:** Phases MUST run in order (1→2→3→4→5→6→7)
2. **No Skipping:** Every phase MUST be completed
3. **Exit Criteria:** ALL exit criteria MUST be satisfied
4. **Deliverables:** Output from each phase MUST exist
5. **No Guessing:** Phase 4 research MUST be completed before code
6. **Traceability:** Every line of code MUST trace to requirement + design + steering
7. **Testing:** Phase 6 MUST result in 100% passing, zero warnings
8. **Status Update:** Phase 7 MUST refresh ALL routing fields
9. **Stop on Failure:** If any exit criterion not met, STOP and escalate

---

## Reference

- **AGENTS.md** - SSD Workflow section (parent)
- **QWEN.md** - SSD Workflow Law (enforcement)
- **steering-discovery.md** - Phase 4 research workflow details
- **workspace-spec-completion-gates.md** - Post-implementation gap fixes
- **workspace-spec-steering.md** - Spec completion and archiving
