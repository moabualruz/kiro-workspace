# Tasks: RiceCoder Alpha Architecture Consolidation

## Document Information

- **Feature Name**: RiceCoder Alpha Architecture Consolidation
- **Version**: 1.0
- **Date**: 2025-12-25
- **Author**: AI (Principal Rust Architect)
- **Related Documents**: 
  - Requirements: `requirements.md`
  - Design: `design.md`
  - Context: `context/findings.md`
  - Original Draft: `context/req-draft-1.md`
  - **Parallelization Grain**: `.ai/control-sack/grains/task-parallelization-steering.md`
  - **Parallelization Learning**: `learning/best-practices/task-management/parallel-task-execution.md`

## Implementation Overview

This task list provides a systematic approach to consolidate RiceCoder's 55 crates. Tasks are organized in phases that respect DDD layer dependencies and address known issues from Alpha.

### Implementation Strategy

- Process crates in DDD layer order (Domain → Application → Infrastructure → Presentation)
- Apply 4-phase procedure per crate (Discover → Standardize → Issues → Gaps)
- Fix workspace-level issues before crate-specific work
- Complete TUI alignment after infrastructure crates

### Development Approach

- **Testing Strategy**: Tests in `tests/` directories, property tests for domain
- **Integration Strategy**: Validate each crate before proceeding to dependents
- **Deployment Strategy**: CI validation on each phase completion

---

## Parallelization Settings

| Setting | Value | Description |
|---------|-------|-------------|
| `max_parallel_agents` | 4 | Maximum concurrent background agents |
| `min_parallel_agents` | 2 | Minimum eligible tasks to trigger parallelization |
| `delegation_mode` | `auto` | `auto` \| `manual` \| `disabled` |
| `spec_context_required` | `true` | Agents MUST load spec folder context |

**Steering Reference**: `.ai/control-sack/grains/task-parallelization-steering.md`
**Learning Reference**: `learning/best-practices/task-management/parallel-task-execution.md`

---

## Parallel Execution Strategy (MANDATORY)

### Core Principle: Maximize Parallelism

**Rule**: When a task has NO dependencies on incomplete tasks, it MUST be delegated to a background agent (Sisyphus) for parallel execution. The main agent SHALL NOT block on independent work.

### Execution Model

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           MAIN AGENT (Orchestrator)                          │
│  ┌─────────────────────────────────────────────────────────────────────────┐│
│  │  1. Read tasks.md → Identify tasks with status [ ] (pending)            ││
│  │  2. For each pending task:                                               ││
│  │     IF task.dependencies are ALL complete → DELEGATE to background      ││
│  │     ELSE → SKIP (wait for dependencies)                                 ││
│  │  3. Track delegated tasks → Collect results when complete               ││
│  │  4. Update tasks.md with completion status                              ││
│  │  5. Repeat until all tasks complete                                     ││
│  └─────────────────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────────────────┘
                                     │
              ┌──────────────────────┼──────────────────────┐
              ▼                      ▼                      ▼
┌─────────────────────┐ ┌─────────────────────┐ ┌─────────────────────┐
│  SISYPHUS AGENT 1   │ │  SISYPHUS AGENT 2   │ │  SISYPHUS AGENT N   │
│  Task 4.1 (no deps) │ │  Task 4.2 (no deps) │ │  Task 4.N (no deps) │
│  ricecoder-di       │ │  ricecoder-persist  │ │  ricecoder-storage  │
└─────────────────────┘ └─────────────────────┘ └─────────────────────┘
```

### Task Dependency Notation

Each task now includes a `_Dependencies:_` field:

| Notation | Meaning | Action |
|----------|---------|--------|
| `_Dependencies: None_` | No blockers | **DELEGATE immediately** |
| `_Dependencies: 1.1, 1.2_` | Blocked by tasks 1.1 and 1.2 | **WAIT** until those complete |
| `_Dependencies: Phase 1_` | Blocked by entire phase | **WAIT** until phase complete |

### Delegation Protocol (7 MANDATORY SECTIONS)

When delegating to a Sisyphus background agent, the prompt MUST include ALL 7 sections:

```markdown
## Delegation Prompt Template

### 1. SPEC CONTEXT (REQUIRED - Agent Must Read Before Starting)
You are working on spec folder: `.ai/specs/ricecoder-alpha-architecture/`

BEFORE starting work, you MUST:
1. Read `requirements.md` - specifically requirements: [R#, R#]
2. Read `design.md` - specifically sections: [Section names]
3. Understand how your task connects to the overall design

The task you are executing references:
- _Requirements: [X]_
- _Design Sections: [Y]_

### 2. TASK DEFINITION
- Task ID: [X.Y.Z]
- Task Title: [title]
- Subtasks (if any):
  - [ ] Subtask 1
  - [ ] Subtask 2

### 3. EXPECTED OUTCOMES
Upon completion, you MUST deliver:
- [ ] Specific deliverable 1
- [ ] Specific deliverable 2
- [ ] Files created/modified: [list expected files]

### 4. MUST DO (Mandatory Actions)
- [ ] Read spec requirements.md and design.md first
- [ ] Follow 4-phase procedure exactly (if crate processing)
- [ ] Update crate README.md
- [ ] Run clippy on modified files
- [ ] Document any issues found
- [ ] Return structured completion report

### 5. MUST NOT DO (Forbidden Actions)
- Do NOT modify files outside task scope
- Do NOT skip any phase or subtask
- Do NOT leave work incomplete
- Do NOT proceed if blocked - report back instead
- Do NOT make assumptions about requirements - check spec

### 6. REPORT FORMAT
Return a structured completion report:

**Task Completion Report**
- **Task ID**: X.Y.Z
- **Status**: complete | failed | blocked
- **Files Modified**: [list]
- **Files Created**: [list]
- **Issues Found**: [list]
- **Test Results**: pass | fail | skipped
- **Notes**: [any additional context]

### 7. TRACEABILITY
- _Requirements: [R#]_ - from spec requirements.md
- _Design Sections: [Names]_ - from spec design.md
- _Dependencies: [Task IDs]_ - from tasks.md
```

### Main Agent Behavior

```
WHILE tasks remain incomplete:
    1. READ tasks.md current state
    2. IDENTIFY all tasks where:
       - status = [ ] (pending)
       - all dependencies are [x] (complete)
    3. FOR EACH eligible task:
       - DELEGATE via background_task(agent="general", prompt=delegation_prompt)
       - RECORD task_id
       - MARK task as [-] (in progress) in tasks.md
    4. COLLECT completed background tasks via background_output()
    5. UPDATE tasks.md with [x] for completed tasks
    6. IF no eligible tasks AND background tasks running:
       - WAIT for at least one to complete
    7. IF no eligible tasks AND no background tasks:
       - All remaining tasks have unmet dependencies
       - EXECUTE blocking task directly (main agent does it)
    8. REPEAT
```

### Parallelization Rules

| Scenario | Action |
|----------|--------|
| Multiple crates in same phase, no cross-deps | Delegate ALL in parallel |
| Crate depends on another crate in same phase | Wait for dependency, then delegate |
| Phase N+1 depends on Phase N completion | Wait for ALL Phase N tasks |
| Task has `_Dependencies: None_` | Delegate immediately |
| Task has unmet dependencies | Skip until dependencies complete |

### Example: Phase 4 Parallel Execution

```
Phase 4 Tasks:
- 4.1 ricecoder-di        [Dependencies: Phase 1]     → Delegate ✓
- 4.2 ricecoder-persist   [Dependencies: Phase 1]     → Delegate ✓  (parallel)
- 4.3 ricecoder-storage   [Dependencies: Phase 1]     → Delegate ✓  (parallel)
- 4.4 ricecoder-config    [Dependencies: Phase 1]     → Delegate ✓  (parallel)

All 4 tasks run simultaneously via 4 background agents.
Main agent monitors and collects results.
```

### Synchronization Points (Main Agent MUST Execute Directly)

| Task | Reason |
|------|--------|
| 1.1 Fix hanging tests | Blocks ALL subsequent testing |
| 17.1.2 Fix TUI image crate | Blocks TUI compilation |
| 20.x Final validation | Requires all prior work complete |

### Tracking Dashboard (Main Agent Maintains)

```markdown
## Current Execution State (Updated: 2025-12-25 03:15)

### Active Background Tasks
| Task ID | Crate | Agent Task ID | Started | Status |
|---------|-------|---------------|---------|--------|
| 1.1 | workspace | bg_19b29c37 | 03:10 | Running - test isolation |

### Completed This Session
| Task ID | Crate | Duration | Result |
|---------|-------|----------|--------|
| 1.2 | workspace | 1m 52s | ✅ TESTING.md created |
| 1.3 | workspace | 2m 36s | ✅ 4 vulns, 8 warnings documented |
| 1.4 | workspace | 2m 13s | ✅ 0 clippy warnings |

### Blocked (Waiting for Dependencies)
| Task ID | Waiting For |
|---------|-------------|
| 2.x - 16.x | 1.1 completion |
| 17.1 | Phases 4-16 |
```

---

## Implementation Plan

### Phase 1: Workspace-Level Issue Resolution

> **Parallelization**: Tasks 1.2, 1.3, 1.4 can run in parallel. Task 1.1 is critical blocker.

- [-] 1.1 Fix hanging workspace tests ⚠️ **MAIN AGENT EXECUTES DIRECTLY**
  - Identify hanging test(s) using `cargo test --workspace -- --test-threads=1`
  - Add `#[timeout]` or fix async test issues
  - Verify `cargo test --workspace` completes within 10 minutes
  - _Requirements: R1_
  - _Design Sections: Component 2 (Test Infrastructure)_
  - _Dependencies: None (but blocks all subsequent testing)_
  - **Status**: 🔄 INVESTIGATING (2025-12-25)
  - **Findings**:
    - Doctests: 1 fail (fixed), NO HANG (19s)
    - Integration tests: 7 fail, NO HANG (1m 22s)  
    - Lib tests: Running (~5min)
    - Hang may occur during full `cargo test --workspace` or compilation
  - **Fixed**: Doctest in `ricecoder-activity-log` (async context issue)

- [x] 1.2 Establish test organization policy ✅ COMPLETE (2025-12-25)
  - Create `TESTING.md` policy document
  - Define migration plan for inline tests
  - Document exceptions process
  - _Requirements: R2_
  - _Design Sections: Component 2 (Test Infrastructure)_
  - _Dependencies: None_ → **DELEGATE**
  - **Status**: ✅ DONE
  - **Files Created**: `projects/ricecoder/TESTING.md`
  - **Details**: Policy defines tests in `tests/` dirs, 5-phase migration plan, coverage targets by layer

- [x] 1.3 Run security audit baseline ✅ COMPLETE (2025-12-25)
  - Execute `cargo audit` and document findings
  - Execute `cargo deny check` and document findings
  - Create remediation plan if vulnerabilities found
  - _Requirements: R10_
  - _Design Sections: Security Considerations_
  - _Dependencies: None_ → **DELEGATE**
  - **Status**: ✅ DONE
  - **Files Created**: `reports/security-audit-baseline-2025-12-25.md`
  - **Findings**:
    - 4 vulnerabilities found (ring, rsa, sqlx, time)
    - 8 warnings (unmaintained crates)
    - cargo-deny not installed (blocked)
    - Remediation plan documented

- [x] 1.4 Verify clippy compliance ✅ COMPLETE (2025-12-25)
  - Run `cargo clippy --workspace`
  - Document any warnings (should be zero from Alpha)
  - Create clippy.toml if missing
  - _Requirements: R10_
  - _Design Sections: Quality Gates_
  - _Dependencies: None_ → **DELEGATE**
  - **Status**: ✅ PASSED - 0 warnings
  - **clippy.toml**: Already exists with enterprise security rules
  - **R10 AC3**: SATISFIED

---

### Phase 2: Domain Layer Consolidation

> **Parallelization**: Single crate, subtasks are sequential within the crate.

- [ ] 2.1 Process ricecoder-domain
  - _Dependencies: 1.1_ → **DELEGATE after 1.1 completes**
  - [ ] 2.1.1 Phase 1: Discover & Document
    - Analyze public API in `lib.rs`
    - Document purpose, responsibilities, key types
    - Create/update README.md
    - Add entry to wiki Crate-Index.md
    - _Requirements: R6_
    - _Design Sections: Component 1 Phase 1, Component 4_

  - [ ] 2.1.2 Phase 2: Apply Global Upgrades
    - Verify DDD layer (should have zero dependencies)
    - Run SOLID compliance checklist
    - Verify tests in `tests/` directory
    - Check module declaration consistency
    - Check naming neutrality
    - _Requirements: R3, R7_
    - _Design Sections: Component 1 Phase 2_

  - [ ] 2.1.3 Phase 3: Address Crate Issues
    - Review findings.md for domain-related issues
    - Check for TODOs/FIXMEs in source
    - Document any deferred items
    - _Requirements: Context findings_
    - _Design Sections: Component 1 Phase 3_

  - [ ] 2.1.4 Phase 4: Local Gap Analysis
    - Identify missing tests for public APIs
    - Identify missing doc comments
    - Document gaps with acceptance criteria
    - _Requirements: R2, R9_
    - _Design Sections: Component 1 Phase 4, Component 5_

---

### Phase 3: Application Layer Consolidation

> **Parallelization**: Depends on Phase 2 (Domain). Single crate.

- [ ] 3.1 Process ricecoder-application
  - _Dependencies: 2.1_ → **DELEGATE after 2.1 completes**
  - [ ] 3.1.1 Phase 1: Discover & Document
    - Analyze public API and use cases
    - Document orchestration patterns
    - Create/update README.md
    - Add entry to wiki Crate-Index.md
    - _Requirements: R6_
    - _Design Sections: Component 1 Phase 1, Component 4_

  - [ ] 3.1.2 Phase 2: Apply Global Upgrades
    - Verify only depends on ricecoder-domain
    - Run SOLID compliance checklist
    - Verify tests in `tests/` directory
    - Check naming neutrality
    - _Requirements: R3, R7_
    - _Design Sections: Component 1 Phase 2_

  - [ ] 3.1.3 Phase 3: Address Crate Issues
    - Review for application-layer issues
    - Check for TODOs/FIXMEs
    - _Requirements: Context findings_
    - _Design Sections: Component 1 Phase 3_

  - [ ] 3.1.4 Phase 4: Local Gap Analysis
    - Compare with OpenCode application patterns
    - Document feature/implementation gaps
    - _Requirements: R9_
    - _Design Sections: Component 5_

---

### Phase 4: Core Infrastructure Consolidation

> **Parallelization**: ALL 4 crates can run in parallel after Phase 1 completes. No cross-dependencies.

- [ ] 4.1 Process ricecoder-di
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 4.2, 4.3, 4.4)
  - [ ] 4.1.1 Discover & Document
  - [ ] 4.1.2 Apply Global Upgrades
  - [ ] 4.1.3 Address Crate Issues
  - [ ] 4.1.4 Local Gap Analysis
  - _Requirements: R6, R7_
  - _Design Sections: Component 1_

- [ ] 4.2 Process ricecoder-persistence
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 4.1, 4.3, 4.4)
  - [ ] 4.2.1 Discover & Document
  - [ ] 4.2.2 Apply Global Upgrades
  - [ ] 4.2.3 Address Crate Issues
  - [ ] 4.2.4 Local Gap Analysis
  - _Requirements: R6, R7_
  - _Design Sections: Component 1_

- [ ] 4.3 Process ricecoder-storage
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 4.1, 4.2, 4.4)
  - [ ] 4.3.1 Discover & Document
  - [ ] 4.3.2 Apply Global Upgrades
  - [ ] 4.3.3 Address Crate Issues
  - [ ] 4.3.4 Local Gap Analysis
  - _Requirements: R6, R7_
  - _Design Sections: Component 1_

- [ ] 4.4 Process ricecoder-config
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 4.1, 4.2, 4.3)
  - [ ] 4.4.1 Discover & Document
  - [ ] 4.4.2 Apply Global Upgrades
  - [ ] 4.4.3 Address Crate Issues
  - [ ] 4.4.4 Local Gap Analysis
  - _Requirements: R6, R7_
  - _Design Sections: Component 1_

---

### Phase 5: Feature Infrastructure Consolidation (Batch 1)

> **Parallelization**: ALL 3 crates can run in parallel after Phase 1 completes.

- [ ] 5.1 Process ricecoder-providers
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 5.2, 5.3)
  - [ ] 5.1.1 Discover & Document
  - [ ] 5.1.2 Apply Global Upgrades
  - [ ] 5.1.3 Address Crate Issues (Fix compilation in tests/)
  - [ ] 5.1.4 Local Gap Analysis
  - _Requirements: R2, R6, R7_
  - _Design Sections: Component 1_
  - _Notes: Task 2.2.8 from Alpha - provider integration tests need fixing_

- [ ] 5.2 Process ricecoder-mcp
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 5.1, 5.3)
  - [ ] 5.2.1 Discover & Document
  - [ ] 5.2.2 Apply Global Upgrades
  - [ ] 5.2.3 Address Crate Issues
  - [ ] 5.2.4 Local Gap Analysis
  - _Requirements: R6, R7_
  - _Design Sections: Component 1_

- [ ] 5.3 Process ricecoder-local-models
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 5.1, 5.2)
  - [ ] 5.3.1 Discover & Document
  - [ ] 5.3.2 Apply Global Upgrades
  - [ ] 5.3.3 Address Crate Issues
  - [ ] 5.3.4 Local Gap Analysis
  - _Requirements: R6, R7_
  - _Design Sections: Component 1_

---

### Phase 6: Feature Infrastructure Consolidation (Batch 2 - Files/VCS)

> **Parallelization**: ALL 3 crates can run in parallel after Phase 1 completes.

- [ ] 6.1 Process ricecoder-files
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 6.2, 6.3)
  - [ ] 6.1.1-6.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 6.2 Process ricecoder-vcs
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 6.1, 6.3)
  - [ ] 6.2.1-6.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 6.3 Process ricecoder-github
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 6.1, 6.2)
  - [ ] 6.3.1-6.3.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 7: Feature Infrastructure Consolidation (Batch 3 - Intelligence)

> **Parallelization**: ALL 4 crates can run in parallel after Phase 1 completes.

- [ ] 7.1 Process ricecoder-lsp
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 7.2, 7.3, 7.4)
  - [ ] 7.1.1-7.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 7.2 Process ricecoder-external-lsp
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 7.1, 7.3, 7.4)
  - [ ] 7.2.1-7.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 7.3 Process ricecoder-completion
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 7.1, 7.2, 7.4)
  - [ ] 7.3.1-7.3.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 7.4 Process ricecoder-parsers
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 7.1, 7.2, 7.3)
  - [ ] 7.4.1-7.4.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 8: Feature Infrastructure Consolidation (Batch 4 - Security/Monitoring)

> **Parallelization**: ALL 3 crates can run in parallel after Phase 1 completes.

- [ ] 8.1 Process ricecoder-security
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 8.2, 8.3)
  - [ ] 8.1.1-8.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7, R10_

- [ ] 8.2 Process ricecoder-monitoring
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 8.1, 8.3)
  - [ ] 8.2.1-8.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 8.3 Process ricecoder-permissions
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 8.1, 8.2)
  - [ ] 8.3.1-8.3.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 9: Feature Infrastructure Consolidation (Batch 5 - Agents/Workflows)

> **Parallelization**: ALL 4 crates can run in parallel after Phase 1 completes.

- [ ] 9.1 Process ricecoder-agents
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 9.2, 9.3, 9.4)
  - [ ] 9.1.1-9.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 9.2 Process ricecoder-domain-agents
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 9.1, 9.3, 9.4)
  - [ ] 9.2.1-9.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 9.3 Process ricecoder-workflows
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 9.1, 9.2, 9.4)
  - [ ] 9.3.1-9.3.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 9.4 Process ricecoder-execution
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 9.1, 9.2, 9.3)
  - [ ] 9.4.1-9.4.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 10: Feature Infrastructure Consolidation (Batch 6 - Sessions/Modes)

> **Parallelization**: Both crates can run in parallel after Phase 1 completes.

- [ ] 10.1 Process ricecoder-sessions
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 10.2)
  - [ ] 10.1.1-10.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 10.2 Process ricecoder-modes
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 10.1)
  - [ ] 10.2.1-10.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 11: Feature Infrastructure Consolidation (Batch 7 - Code Intelligence)

> **Parallelization**: Both crates can run in parallel after Phase 1 completes.

- [ ] 11.1 Process ricecoder-refactoring
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 11.2)
  - [ ] 11.1.1-11.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 11.2 Process ricecoder-patterns
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 11.1)
  - [ ] 11.2.1-11.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 12: Feature Infrastructure Consolidation (Batch 8 - Specs/Generation)

> **Parallelization**: ALL 3 crates can run in parallel after Phase 1 completes.

- [ ] 12.1 Process ricecoder-specs
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 12.2, 12.3)
  - [ ] 12.1.1-12.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 12.2 Process ricecoder-generation
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 12.1, 12.3)
  - [ ] 12.2.1-12.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 12.3 Process ricecoder-research
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 12.1, 12.2)
  - [ ] 12.3.1-12.3.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 13: Feature Infrastructure Consolidation (Batch 9 - Tools/Commands)

> **Parallelization**: ALL 3 crates can run in parallel after Phase 1 completes.

- [ ] 13.1 Process ricecoder-tools
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 13.2, 13.3)
  - [ ] 13.1.1-13.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 13.2 Process ricecoder-commands
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 13.1, 13.3)
  - [ ] 13.2.1-13.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 13.3 Process ricecoder-hooks
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 13.1, 13.2)
  - [ ] 13.3.1-13.3.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 14: Feature Infrastructure Consolidation (Batch 10 - Remaining)

> **Parallelization**: ALL 15 crates can run in parallel after Phase 1 completes. Maximum parallelism opportunity.

- [ ] 14.1 Process ricecoder-cache
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.1.1-14.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.2 Process ricecoder-api
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.2.1-14.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.3 Process ricecoder-benchmark
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.3.1-14.3.4 Standard 4-phase procedure
  - [ ] 14.3.5 Fix module declaration inconsistencies (Issue #3)
  - _Requirements: R3, R6, R7_

- [ ] 14.4 Process ricecoder-beta
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.4.1-14.4.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.5 Process ricecoder-continuous-improvement
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.5.1-14.5.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.6 Process ricecoder-teams
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.6.1-14.6.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.7 Process ricecoder-ide
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.7.1-14.7.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.8 Process ricecoder-learning
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.8.1-14.8.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.9 Process ricecoder-safety
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.9.1-14.9.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.10 Process ricecoder-orchestration
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.10.1-14.10.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.11 Process ricecoder-industry
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.11.1-14.11.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.12 Process ricecoder-activity-log
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.12.1-14.12.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.13 Process ricecoder-undo-redo
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.13.1-14.13.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.14 Process ricecoder-updates
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.14.1-14.14.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 14.15 Process ricecoder-performance
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 14.15.1-14.15.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 15: RiceGrep Subsystem Consolidation

> **Parallelization**: ricegrep-core first (15.1), then ricegrep (15.2) depends on 15.1.

- [ ] 15.1 Process ricegrep-core
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 15.1.1 Discover & Document
  - [ ] 15.1.2 Apply Global Upgrades
  - [ ] 15.1.3 Address Crate Issues
  - [ ] 15.1.4 Local Gap Analysis (compare with mgrep, zed search)
  - _Requirements: R6, R7, R9_
  - _Design Sections: Component 1, Component 5_

- [ ] 15.2 Process ricegrep
  - _Dependencies: 15.1_ → **DELEGATE after 15.1 completes**
  - [ ] 15.2.1 Discover & Document
  - [ ] 15.2.2 Apply Global Upgrades
  - [ ] 15.2.3 Address Crate Issues (investigate hanging tests - Issue #1)
  - [ ] 15.2.4 Local Gap Analysis
  - _Requirements: R1, R6, R7_
  - _Design Sections: Component 1, Component 2_

---

### Phase 16: Presentation Layer Consolidation

> **Parallelization**: ALL 4 crates can run in parallel after Phase 1 completes.

- [ ] 16.1 Process ricecoder-help
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 16.2, 16.3, 16.4)
  - [ ] 16.1.1-16.1.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 16.2 Process ricecoder-themes
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 16.1, 16.3, 16.4)
  - [ ] 16.2.1-16.2.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

- [ ] 16.3 Process ricecoder-keybinds
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 16.1, 16.2, 16.4)
  - [ ] 16.3.1-16.3.4 Standard 4-phase procedure
  - _Requirements: R6, R7, R8_

- [ ] 16.4 Process ricecoder-images
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 16.1, 16.2, 16.3)
  - [ ] 16.4.1-16.4.4 Standard 4-phase procedure
  - _Requirements: R6, R7_

---

### Phase 17: TUI Consolidation & OpenCode Alignment

> **Parallelization**: 17.1 must complete first (image fix blocks compilation). Then 17.2.x views can run in parallel. 17.3 and 17.4 depend on 17.2.

- [ ] 17.1 Process ricecoder-tui ⚠️ **MAIN AGENT MAY EXECUTE DIRECTLY** (blocks TUI compilation)
  - _Dependencies: 1.1_
  - [ ] 17.1.1 Discover & Document
    - Analyze current TUI architecture
    - Document widget inventory
    - _Requirements: R6_
    - _Design Sections: Component 3_

  - [ ] 17.1.2 Fix image crate version mismatch (Issue #6) ⚠️ **CRITICAL BLOCKER**
    - Update `image_widget.rs` to image 0.25.x API
    - Verify `cargo build --all-features` succeeds
    - _Requirements: R4_
    - _Design Sections: Component 3_

  - [ ] 17.1.3 Apply Global Upgrades
    - Run SOLID compliance checklist
    - Check naming neutrality
    - Migrate inline tests if any
    - _Requirements: R7_
    - _Design Sections: Component 1 Phase 2_

  - [ ] 17.1.4 Gap Analysis vs OpenCode
    - Compare with `projects/opencode/packages/opencode/src/`
    - Document missing views/widgets
    - Create Rust pseudocode for key patterns
    - _Requirements: R8, R9_
    - _Design Sections: Component 3, Component 5_

- [ ] 17.2 Implement TUI Alpha Views
  - _Dependencies: 17.1_ → **Views can run in parallel after 17.1**

  - [ ] 17.2.1 ChatView (P0)
    - _Dependencies: 17.1_ → **DELEGATE**
    - Message history display
    - Streaming response rendering
    - _Requirements: R8 (AC 1-2)_
    - _Design Sections: Component 3 (Views)_

  - [ ] 17.2.2 InputArea (P0)
    - _Dependencies: 17.1_ → **DELEGATE** (parallel with 17.2.1)
    - Multi-line input handling
    - Enter/Shift+Enter behavior
    - _Requirements: R8 (AC 5-7)_
    - _Design Sections: Component 3 (Views)_

  - [ ] 17.2.3 ToolOutput (P0)
    - _Dependencies: 17.1_ → **DELEGATE** (parallel with 17.2.1, 17.2.2)
    - Collapsible tool results
    - Error display
    - _Requirements: R8 (AC 2, 8)_
    - _Design Sections: Component 3 (Views)_

  - [ ] 17.2.4 AgentBar (P1)
    - _Dependencies: 17.1_ → **DELEGATE** (parallel with P0 views)
    - Current agent indicator
    - Tab switching
    - _Requirements: R8 (AC 3-4)_
    - _Design Sections: Component 3 (Views)_

  - [ ] 17.2.5 HelpView (P1)
    - _Dependencies: 17.1_ → **DELEGATE** (parallel with other views)
    - Keybinding reference
    - Overlay display
    - _Requirements: R8 (Keybindings)_
    - _Design Sections: Component 3 (Views)_

  - [ ] 17.2.6 FileDiff (P1)
    - _Dependencies: 17.1_ → **DELEGATE** (parallel with other views)
    - Inline diff display
    - Edit highlighting
    - _Requirements: R8 (Views)_
    - _Design Sections: Component 3 (Views)_

- [ ] 17.3 Implement TUI Keybindings
  - _Dependencies: 17.2_ → **DELEGATE after all views complete**
  - Tab, Ctrl+C, Ctrl+D, Enter, Shift+Enter, Ctrl+L, ?
  - Match OpenCode behavior exactly
  - _Requirements: R8 (Keybindings)_
  - _Design Sections: Component 3 (Event Handler)_

- [ ] 17.4 Rebuild TUI Tests
  - _Dependencies: 17.2, 17.3_ → **DELEGATE after implementation complete**
  - Migrate/fix tests in `tests/` directory
  - Add widget unit tests
  - Add integration tests for key flows
  - _Requirements: R2_
  - _Design Sections: Component 2_
  - _Notes: Task 4.2.8 from Alpha - TUI interaction tests need rebuilding_

---

### Phase 18: CLI Consolidation

> **Parallelization**: Can run in parallel with other Presentation crates after Phase 1.

- [ ] 18.1 Process ricecoder-cli
  - _Dependencies: 1.1_ → **DELEGATE**
  - [ ] 18.1.1 Discover & Document
    - Document current dependency structure (20+ infra deps)
    - Explain DDD violation in README
    - _Requirements: R5, R6_
    - _Design Sections: Component 1, Architecture (Known Violation)_

  - [ ] 18.1.2 Apply Global Upgrades
    - Check naming neutrality
    - Verify test organization
    - _Requirements: R7_
    - _Design Sections: Component 1 Phase 2_

  - [ ] 18.1.3 Document CLI DDD Violation for Beta
    - Create wiki page with migration plan
    - Document which infra deps should move to application facades
    - Estimate refactoring effort
    - _Requirements: R5_
    - _Design Sections: Architecture (Known Violation)_

  - [ ] 18.1.4 Rebuild CLI Tests
    - Fix compilation issues in test files
    - Add integration tests for commands
    - _Requirements: R2_
    - _Design Sections: Component 2_
    - _Notes: Task 4.1.7 from Alpha - CLI integration tests need rebuilding_

---

### Phase 19: Wiki & Documentation Finalization

> **Parallelization**: ALL wiki pages can be written in parallel after relevant crates processed. Depends on Phases 4-18 for complete crate information.

- [ ] 19.1 Create/Update Required Wiki Pages
  - _Dependencies: Phases 4-18 (crate processing must complete for accurate docs)_

  - [ ] 19.1.1 Architecture-Overview.md
    - _Dependencies: All crate phases_ → **DELEGATE**
    - System architecture diagram
    - Layer descriptions
    - _Requirements: R6_
    - _Design Sections: Architecture, Component 4_

  - [ ] 19.1.2 Crate-Index.md
    - _Dependencies: All crate phases_ → **DELEGATE** (parallel with 19.1.1)
    - All 55 crates listed
    - Brief description per crate
    - _Requirements: R6_
    - _Design Sections: Component 4_

  - [ ] 19.1.3 DDD-Layering-and-Boundaries.md
    - _Dependencies: 18.1.3_ → **DELEGATE** (parallel with other wiki pages)
    - Layer rules
    - Known violations (CLI)
    - Migration plans
    - _Requirements: R5, R6_
    - _Design Sections: Architecture_

  - [ ] 19.1.4 Testing-Strategy-and-Policy.md
    - _Dependencies: 1.2_ → **DELEGATE** (parallel with other wiki pages)
    - Test organization rules
    - Coverage targets by layer
    - _Requirements: R2, R6_
    - _Design Sections: Component 2, Testing Strategy_

  - [ ] 19.1.5 Ricecoder-TUI-Design.md
    - _Dependencies: 17.1.4_ → **DELEGATE** (parallel with other wiki pages)
    - TUI architecture
    - OpenCode alignment notes
    - Widget inventory
    - _Requirements: R6, R8_
    - _Design Sections: Component 3_

  - [ ] 19.1.6 Product-Integrations-and-Adapters.md
    - _Dependencies: All crate naming reviews_ → **DELEGATE** (parallel with other wiki pages)
    - Where external products are supported
    - Adapter naming conventions
    - _Requirements: R6, R7_
    - _Design Sections: Component 4_

- [ ] 19.2 Create Gap Analysis Wiki Page
  - [ ] 19.2.1 Alpha-Full-Gap-Analysis.md
    - _Dependencies: All crate Phase 4 (gap analysis) tasks_ → **DELEGATE**
    - Aggregate gaps from all crates
    - Cross-cutting recommendations
    - Input for next spec
    - _Requirements: R9_
    - _Design Sections: Component 5_

---

### Phase 20: Final Validation & Cleanup

> **Parallelization**: ⚠️ **MAIN AGENT EXECUTES DIRECTLY** - Final validation requires ALL prior work complete. No delegation.

- [ ] 20.1 Workspace Validation ⚠️ **MAIN AGENT EXECUTES DIRECTLY**
  - _Dependencies: ALL Phases 1-19_
  - [ ] 20.1.1 Run full test suite
    - `cargo test --workspace` - must complete <10 min
    - Zero failures
    - _Requirements: R1_
    - _Design Sections: Quality Gates_

  - [ ] 20.1.2 Run clippy validation
    - `cargo clippy --workspace` - zero warnings
    - _Requirements: R10_
    - _Design Sections: Quality Gates_

  - [ ] 20.1.3 Run security audit
    - `cargo audit` - zero vulnerabilities
    - `cargo deny check` - pass
    - _Requirements: R10_
    - _Design Sections: Security Considerations_

- [ ] 20.2 TUI Alpha Validation ⚠️ **MAIN AGENT EXECUTES DIRECTLY**
  - _Dependencies: Phase 17_
  - [ ] 20.2.1 Verify chat flow parity with OpenCode
  - [ ] 20.2.2 Verify agent switching works
  - [ ] 20.2.3 Verify keybindings match
  - [ ] 20.2.4 Verify `--all-features` build succeeds
  - _Requirements: R8_
  - _Design Sections: Component 3_

- [ ] 20.3 Documentation Validation ⚠️ **MAIN AGENT EXECUTES DIRECTLY**
  - _Dependencies: Phase 19_
  - [ ] 20.3.1 Verify all 55 crates have README
  - [ ] 20.3.2 Verify Crate-Index.md complete
  - [ ] 20.3.3 Verify required wiki pages exist
  - [ ] 20.3.4 Verify reality-first rule applied (docs match code)
  - _Requirements: R6_
  - _Design Sections: Component 4_

- [ ] 20.4 Spec Completion ⚠️ **MAIN AGENT EXECUTES DIRECTLY**
  - _Dependencies: 20.1, 20.2, 20.3_
  - [ ] 20.4.1 Update `.agent-routing.json` status
  - [ ] 20.4.2 Archive spec to `.ai/archived-specs/` if complete
  - [ ] 20.4.3 Create summary document with lessons learned
  - _Requirements: All_
  - _Design Sections: All_

---

## Task Dependencies Summary

### Sequential Dependencies (Must Wait)

```
Phase 1.1 (Fix hanging tests) ──► ALL OTHER TASKS (critical blocker)

Phase 2 (Domain) ──► Phase 3 (Application)

Phase 15.1 (ricegrep-core) ──► Phase 15.2 (ricegrep)

Phase 17.1 (TUI fix) ──► Phase 17.2.x (Views) ──► Phase 17.3, 17.4

ALL Phases 1-19 ──► Phase 20 (Final Validation)
```

### Parallel Execution Opportunities

```
AFTER Phase 1.1 completes, these can ALL run in parallel:
┌─────────────────────────────────────────────────────────────────────────┐
│ Phase 4:  4.1, 4.2, 4.3, 4.4           (4 agents)                       │
│ Phase 5:  5.1, 5.2, 5.3                (3 agents)                       │
│ Phase 6:  6.1, 6.2, 6.3                (3 agents)                       │
│ Phase 7:  7.1, 7.2, 7.3, 7.4           (4 agents)                       │
│ Phase 8:  8.1, 8.2, 8.3                (3 agents)                       │
│ Phase 9:  9.1, 9.2, 9.3, 9.4           (4 agents)                       │
│ Phase 10: 10.1, 10.2                   (2 agents)                       │
│ Phase 11: 11.1, 11.2                   (2 agents)                       │
│ Phase 12: 12.1, 12.2, 12.3             (3 agents)                       │
│ Phase 13: 13.1, 13.2, 13.3             (3 agents)                       │
│ Phase 14: 14.1-14.15                   (15 agents)                      │
│ Phase 15: 15.1                         (1 agent, then 15.2)             │
│ Phase 16: 16.1, 16.2, 16.3, 16.4       (4 agents)                       │
│ Phase 18: 18.1                         (1 agent)                        │
│                                                                         │
│ TOTAL POTENTIAL PARALLEL AGENTS: ~50 simultaneous                       │
└─────────────────────────────────────────────────────────────────────────┘

AFTER Phase 17.1 completes:
┌─────────────────────────────────────────────────────────────────────────┐
│ Phase 17.2: 17.2.1, 17.2.2, 17.2.3, 17.2.4, 17.2.5, 17.2.6 (6 agents)  │
└─────────────────────────────────────────────────────────────────────────┘

AFTER all crate processing completes:
┌─────────────────────────────────────────────────────────────────────────┐
│ Phase 19: 19.1.1-19.1.6, 19.2.1        (7 agents for wiki pages)       │
└─────────────────────────────────────────────────────────────────────────┘
```

### Execution Timeline (Optimized)

```
Time ──────────────────────────────────────────────────────────────────►

T0: Phase 1.1 (MAIN AGENT - fix hanging tests)
    Phase 1.2, 1.3, 1.4 (DELEGATE in parallel)

T1: Phase 2 (DELEGATE - domain)
    Phases 4-16, 18 (DELEGATE ALL ~50 crates in parallel)

T2: Phase 3 (DELEGATE - after Phase 2)
    Phase 15.2 (DELEGATE - after 15.1)
    Phase 17.1 (MAIN AGENT or DELEGATE - TUI fix)

T3: Phase 17.2.x (DELEGATE 6 views in parallel)

T4: Phase 17.3, 17.4 (DELEGATE after views)

T5: Phase 19 (DELEGATE 7 wiki pages in parallel)

T6: Phase 20 (MAIN AGENT - final validation)
```

---

## Requirements Traceability Matrix

| Requirement | Tasks |
|-------------|-------|
| R1: Workspace Test Reliability | 1.1, 15.2.3, 20.1.1 |
| R2: Test Suite Reconstruction | 1.2, 5.1.3, 17.4, 18.1.4, 20.1.1 |
| R3: Module Declaration Consistency | 14.3.5, All Phase 2 tasks |
| R4: TUI Image Crate Compatibility | 17.1.2 |
| R5: CLI Architecture Documentation | 18.1.1, 18.1.3, 19.1.3 |
| R6: Crate Documentation Standardization | All crate Phase 1 tasks, Phase 19 |
| R7: Product Naming Neutrality | All crate Phase 2 tasks |
| R8: TUI OpenCode Alignment | 16.3, 17.1-17.4, 20.2 |
| R9: Cross-Project Gap Analysis | All crate Phase 4 tasks, 19.2 |
| R10: Security and Quality Audit | 1.3, 1.4, 8.1, 20.1.2, 20.1.3 |

---

## Estimation Guidelines

### Sequential Execution (Old Model)

| Phase | Estimated Duration | Complexity |
|-------|-------------------|------------|
| Phase 1: Workspace Issues | 1-2 days | Medium |
| Phases 2-3: Domain/Application | 2-3 days | Low |
| Phases 4-14: Infrastructure | 2-3 weeks | Medium |
| Phase 15: RiceGrep | 2-3 days | Medium |
| Phases 16-18: Presentation | 1-2 weeks | High |
| Phase 19: Wiki | 2-3 days | Low |
| Phase 20: Validation | 1-2 days | Low |
| **Total (Sequential)** | **4-6 weeks** | |

### Parallel Execution (New Model)

| Phase | Wall Clock Time | Agents Used | Notes |
|-------|-----------------|-------------|-------|
| Phase 1.1 | 2-4 hours | 1 (main) | Critical blocker |
| Phase 1.2-1.4 | 2-4 hours | 3 (parallel) | Runs with 1.1 |
| Phases 2-18 (crates) | 1-2 days | ~50 (parallel) | All crates simultaneously |
| Phase 17.2.x (views) | 4-8 hours | 6 (parallel) | After TUI fix |
| Phase 19 (wiki) | 2-4 hours | 7 (parallel) | After crate processing |
| Phase 20 (validation) | 2-4 hours | 1 (main) | Final checks |
| **Total (Parallel)** | **3-5 days** | | **~10x faster** |

### Resource Requirements

| Execution Model | Peak Agents | Total Agent-Hours | Wall Clock |
|-----------------|-------------|-------------------|------------|
| Sequential | 1 | ~200 hours | 4-6 weeks |
| Parallel | ~50 | ~200 hours | 3-5 days |

**Note**: Parallel execution requires sufficient compute resources to run multiple background agents simultaneously.

---

## Quality Gates

### During Parallel Execution

- [ ] Main agent monitors all background task_ids
- [ ] Background agent results collected via `background_output()`
- [ ] Failed tasks are retried or escalated to main agent
- [ ] tasks.md updated with completion status after each result
- [ ] `background_cancel(all=true)` called before final answer

### Before Moving to Dependent Phase

- [ ] All dependency tasks marked [x] (complete)
- [ ] Background agents for dependencies have returned results
- [ ] No blocking errors in dependency outputs
- [ ] Documentation for dependencies is complete

### Before Spec Completion

- [ ] All 20 phases complete
- [ ] All requirements (R1-R10) satisfied
- [ ] All design components implemented
- [ ] Validation phase passed (Phase 20)
- [ ] Gap analysis documented
- [ ] All background tasks cancelled or complete

### Main Agent Checkpoints (⚠️ Cannot Delegate)

| Checkpoint | Trigger | Action |
|------------|---------|--------|
| Phase 1.1 | Start of spec | Fix hanging tests directly |
| Phase 17.1.2 | TUI blocked | Fix image crate directly (if delegation fails) |
| Phase 20.x | All prior complete | Run final validation directly |
| Stuck | 3+ delegation failures | Take over and execute directly |
