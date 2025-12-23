# SSD Workflow Law (7 Phases - Sequential & Non-Negotiable)

**Category:** Workspace Governance  
**Focus:** SSD phase enforcement  
**Version:** 1.0  
**Date:** 2025-12-23

---

## Law: SSD Phases Run Sequential

The 7 phases of Specification-Driven Development MUST run in order:

1. **Requirements** - Read and validate requirements.md
2. **Design** - Read and validate design.md  
3. **Tasks** - Read tasks.md, identify next unfinished task
4. **Research** - Load steering and learning; research if missing
5. **Implementation** - Write code per steering
6. **Testing** - Run full suite; 100% passing required
7. **Trace Update** - Mark complete, refresh .agent-routing.json

**Rule:** No skipping, no reordering, no parallel phases.

---

## Law: No Phase Skipping

If ANY phase cannot be completed:

- STOP execution
- Document blocker
- Escalate to user
- Do NOT proceed to next phase

**Blocked phases:**
- Phase 1 (Requirements unclear) → STOP
- Phase 2 (Design contradicts requirements) → STOP
- Phase 3 (Task metadata missing) → STOP
- Phase 4 (No steering found) → Research or STOP
- Phase 5 (Design issues discovered) → Return to Phase 2
- Phase 6 (Tests failing) → Fix code, re-test
- Phase 7 (Traceability broken) → Add missing traces

---

## Law: Phase 1 - Requirements (Entry/Exit)

**Entry Criteria:**
- [ ] requirements.md exists
- [ ] .agent-routing.json identifies spec as entrypoint_spec
- [ ] Status NOT marked "complete"

**Exit Criteria:**
- [ ] requirements.md fully read
- [ ] All acceptance criteria understood
- [ ] No ambiguities or gaps
- [ ] Agent sign-off in requirements.md

**Deliverable:** Confirmed, validated requirements

**Failure Mode:** If requirements unclear → STOP, ask user

---

## Law: Phase 2 - Design (Entry/Exit)

**Entry Criteria:**
- [ ] Phase 1 complete with sign-off
- [ ] design.md exists
- [ ] Status NOT marked "complete"

**Exit Criteria:**
- [ ] design.md fully read
- [ ] Design validated against requirements
- [ ] Applicable steering identified
- [ ] Agent sign-off in design.md

**Deliverable:** Confirmed design with pattern identification

**Failure Mode:** If design contradicts requirements → STOP, request design review

---

## Law: Phase 3 - Tasks (Entry/Exit)

**Entry Criteria:**
- [ ] Phase 2 complete with sign-off
- [ ] tasks.md exists
- [ ] Clear task structure (1.1, 1.2, ... OR named tasks)

**Exit Criteria:**
- [ ] tasks.md fully read
- [ ] Next unfinished task identified
- [ ] All dependencies verified complete
- [ ] Task metadata present (REQ/Design refs)

**Deliverable:** Identified next task with verified metadata

**Failure Mode:** If task metadata missing → Complete metadata before proceeding

---

## Law: Phase 4 - Research (Entry/Exit)

**Entry Criteria:**
- [ ] Phase 3 complete
- [ ] Next task identified
- [ ] Task requirements and design sections known

**Exit Criteria:**
- [ ] All patterns identified
- [ ] Steering search completed
- [ ] Learning search completed (if steering missing)
- [ ] Research workflow triggered (if both missing)
- [ ] All guidance loaded or created

**Deliverable:** Loaded steering/learning OR newly created steering docs

**Failure Mode:** If research incomplete → STOP, complete research before Phase 5

---

## Law: Phase 5 - Implementation (Entry/Exit)

**Entry Criteria:**
- [ ] Phase 4 complete
- [ ] All steering/learning loaded
- [ ] Task requirements clear
- [ ] Design approach confirmed

**Exit Criteria:**
- [ ] Code written per implementation plan
- [ ] All steering rules applied
- [ ] Traceability comments added
- [ ] No untraceable code

**Deliverable:** Implemented code with traceability

**Failure Mode:** If code doesn't follow steering → Rewrite per steering

---

## Law: Phase 6 - Testing (Entry/Exit)

**Entry Criteria:**
- [ ] Phase 5 complete
- [ ] Code written and in working directory
- [ ] Traceability comments in place

**Exit Criteria:**
- [ ] 100% tests passing
- [ ] Zero compilation warnings
- [ ] Zero clippy/linter warnings
- [ ] 80%+ code coverage

**Deliverable:** Passing tests + clean compilation

**Failure Mode:** If tests fail or warnings exist → Fix until 100% passing, zero warnings

---

## Law: Phase 7 - Trace Update (Entry/Exit)

**Entry Criteria:**
- [ ] Phase 6 complete
- [ ] 100% tests passing
- [ ] Zero warnings
- [ ] Code review complete (if required)
- [ ] Gap fixes applied (if any)

**Exit Criteria:**
- [ ] Task marked complete in tasks.md
- [ ] Requirements marked in requirements.md
- [ ] Design marked in design.md
- [ ] .agent-routing.json refreshed
- [ ] All metrics updated
- [ ] Next task identified

**Deliverable:** Updated spec status + refreshed routing

**Failure Mode:** If traceability missing → Add missing traces before marking complete

---

## Law: After Phase 7 - Gap Fix Workflow

After Phase 7 completion, you are NOT done with spec.

**5 mandatory gap-fix phases:**

1. Code Review → Identify gaps
2. Gap Fixes → Implement all fixes
3. Steering & Learning → Create docs
4. Update Spec Status → Mark complete
5. Final Verification → 14-point checklist

Load: `workspace-spec-completion-gates.md` for full gap-fix workflow

---

## Law: Violations = STOP

If you detect violation:
- ❌ Task marked complete without tests
- ❌ Code without steering
- ❌ Phase skipped
- ❌ Requirements changed mid-implementation
- ❌ Design contradicted during coding

→ **STOP IMMEDIATELY**  
→ Document violation  
→ Escalate to user  
→ Do NOT proceed

---

## Keywords for Loading This Document

When you encounter:
- "SSD phases"
- "Sequential phases"
- "Which phase?"
- "Phase order"
- "Skip phase"
- "Phase blocker"

→ Load this document

---

## Reference

- **AGENTS.md** - SSD Workflow section (parent)
- **agent-execution-workflow.md** - Phase-by-phase details
- **workspace-spec-completion-gates.md** - Gap-fix workflow
