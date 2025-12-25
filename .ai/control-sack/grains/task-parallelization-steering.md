# Task Parallelization Steering

**Category:** Development Workflow / Task Management  
**Version:** 1.0  
**Date:** 2025-12-25  
**Authority:** AGENTS.md (Task Management section)

**Purpose:**  
Define mandatory rules for parallel task execution using background agents. This steering ensures consistent parallelization patterns, proper context delegation, and efficient resource utilization.

---

## Executive Summary

**Core Rule**: When a task has NO unmet dependencies, it MUST be delegated to a background agent for parallel execution. The main agent SHALL NOT block on independent work.

**Settings (MANDATORY in every tasks.md)**:

```markdown
## Parallelization Settings

| Setting | Value | Description |
|---------|-------|-------------|
| `max_parallel_agents` | 4 | Maximum concurrent background agents (default: 4, min: 2, max: 20) |
| `min_parallel_agents` | 2 | Minimum eligible tasks to trigger parallelization |
| `delegation_mode` | `auto` | `auto` \| `manual` \| `disabled` |
| `spec_context_required` | `true` | Agents MUST load spec folder context |
```

---

## Mandatory Task Fields

Every task in `tasks.md` MUST include these fields:

```markdown
- [ ] X.Y Task Title
  - _Dependencies: [None | Task IDs | Phase N]_
  - _Requirements: [R#, R#]_
  - _Design Sections: [Section names]_
  - [→ **DELEGATE** | ⚠️ **MAIN AGENT**]
```

### Field Definitions

| Field | Required | Values | Purpose |
|-------|----------|--------|---------|
| `_Dependencies:_` | YES | `None`, `1.1`, `1.1, 1.2`, `Phase 1` | Execution order |
| `_Requirements:_` | YES | `R1`, `R1, R2` | Traceability to requirements.md |
| `_Design Sections:_` | YES | Component names | Traceability to design.md |
| Delegation marker | YES | `→ **DELEGATE**` or `⚠️ **MAIN AGENT**` | Execution mode |

---

## Delegation Protocol (MANDATORY)

When delegating a task to a background agent, the prompt MUST include ALL 7 sections:

### Section 1: SPEC CONTEXT (Required)

```markdown
## SPEC CONTEXT
You are working on spec folder: `.ai/specs/[spec-name]/`

BEFORE starting work, you MUST:
1. Read `requirements.md` - specifically requirements: [R#, R#]
2. Read `design.md` - specifically sections: [Section names]
3. Understand how your task connects to the overall design

The task you are executing references:
- _Requirements: [X]_
- _Design Sections: [Y]_
```

### Section 2: TASK DEFINITION (Required)

```markdown
## TASK DEFINITION
- Task ID: [X.Y.Z]
- Task Title: [Full title]
- Subtasks (if any):
  - [ ] Subtask 1
  - [ ] Subtask 2
```

### Section 3: EXPECTED OUTCOMES (Required)

```markdown
## EXPECTED OUTCOMES
Upon completion, you MUST deliver:
- [ ] Specific deliverable 1
- [ ] Specific deliverable 2
- [ ] Files created/modified: [list expected files]
```

### Section 4: MUST DO (Required)

```markdown
## MUST DO (Mandatory Actions)
- [ ] Follow the standard 4-phase procedure (if crate processing)
- [ ] Run `cargo clippy` on modified files
- [ ] Update documentation (README.md, doc comments)
- [ ] Verify changes compile without errors
- [ ] Report any issues discovered
```

### Section 5: MUST NOT DO (Required)

```markdown
## MUST NOT DO (Forbidden Actions)
- Do NOT modify files outside task scope
- Do NOT skip any subtask or phase
- Do NOT leave work incomplete
- Do NOT proceed if blocked - report back instead
- Do NOT make assumptions - ask if unclear
```

### Section 6: REPORT FORMAT (Required)

```markdown
## REPORT FORMAT
Return a structured completion report:

### Task Completion Report
- **Task ID**: X.Y.Z
- **Status**: complete | failed | blocked
- **Files Modified**: 
  - path/to/file1.rs
  - path/to/file2.md
- **Files Created**:
  - path/to/new_file.rs
- **Issues Found**:
  - Issue 1 description
- **Test Results**: pass | fail | skipped
- **Notes**: Any additional context
```

### Section 7: TRACEABILITY (Required)

```markdown
## TRACEABILITY
- _Requirements: [R#]_ - from spec requirements.md
- _Design Sections: [Names]_ - from spec design.md  
- _Dependencies: [Task IDs]_ - from tasks.md
```

---

## Main Agent Orchestration Rules

### Rule 1: Parallel Dispatch

```
WHEN eligible_tasks >= min_parallel_agents AND slots_available > 0
THEN delegate up to max_parallel_agents tasks simultaneously
```

### Rule 2: Dependency Checking

```
WHEN considering task for delegation
THEN check all items in _Dependencies:_ field
IF any dependency is NOT [x] complete
THEN skip task (do not delegate)
```

### Rule 3: Result Collection

```
AFTER delegating tasks
THEN periodically call background_output() for each task_id
WHEN result received
THEN update tasks.md with completion status
```

### Rule 4: Main Agent Execution

```
WHEN task marked ⚠️ **MAIN AGENT**
THEN execute directly in main agent context
DO NOT delegate to background
```

### Rule 5: Cleanup

```
BEFORE providing final answer to user
THEN call background_cancel(all=True)
```

---

## Parallelization Markers

### Phase-Level Markers

Add at the start of each phase:

```markdown
### Phase N: [Phase Name]

> **Parallelization**: [Description of parallel opportunities]
> - Tasks [X, Y, Z] can run in parallel after [dependency]
> - Task [W] must complete before [dependent tasks]
```

### Task-Level Markers

| Marker | Meaning | Usage |
|--------|---------|-------|
| `→ **DELEGATE**` | Can run in background | Standard parallelizable task |
| `→ **DELEGATE** (parallel with X, Y)` | Explicitly parallel | When co-parallelism matters |
| `⚠️ **MAIN AGENT**` | Must run in main agent | Critical blockers, validation |
| `⚠️ **MAIN AGENT EXECUTES DIRECTLY**` | Emphatic main agent | Very critical tasks |

---

## Dependency Notation

### Task Dependencies

| Notation | Meaning | Example |
|----------|---------|---------|
| `None` | No blockers | `_Dependencies: None_` |
| Single task | Blocked by one task | `_Dependencies: 1.1_` |
| Multiple tasks | Blocked by all listed | `_Dependencies: 1.1, 1.2_` |
| Phase | Blocked by entire phase | `_Dependencies: Phase 1_` |

### Special Dependencies

| Notation | Meaning |
|----------|---------|
| `(but blocks ALL)` | Task has no deps but is critical blocker |
| `(parallel with X)` | Explicitly can run with X |

---

## Error Handling

### Agent Failure

```markdown
IF background agent returns status: "failed"
THEN:
  1. IF retry_count < 2: re-delegate with same prompt
  2. ELSE: escalate to main agent for manual handling
  3. Mark task with ⚠️ in tasks.md
```

### Agent Blocked

```markdown
IF background agent returns status: "blocked"
THEN:
  1. Extract blocking reason from report
  2. Update _Dependencies:_ if new dependency discovered
  3. Mark task as [ ] pending (not [-] in progress)
  4. Process other eligible tasks
```

### Agent Timeout

```markdown
IF background agent does not respond within reasonable time
THEN:
  1. Call background_cancel(task_id=X)
  2. Re-delegate OR escalate to main agent
```

---

## Validation Checklist

### Before Delegating

- [ ] Task has `_Dependencies:_` field
- [ ] All dependencies are marked [x] complete
- [ ] Task has `_Requirements:_` field
- [ ] Task has `_Design Sections:_` field
- [ ] Prompt includes all 7 mandatory sections
- [ ] spec_context_required is respected

### After Delegation

- [ ] Task marked [-] in progress in tasks.md
- [ ] background_task_id recorded for tracking
- [ ] Periodic background_output() calls scheduled

### After Completion

- [ ] Task marked [x] complete in tasks.md
- [ ] Agent report reviewed for issues
- [ ] Files created/modified verified
- [ ] Dependencies of other tasks may now be met

---

## Conditional Loading

**Always Load**: When tasks.md exists, when delegating work, when parallelization requested

**Load When Needed** (trigger keywords):
- **Parallel execution** (parallel, concurrent, background, delegate): This document
- **Task dependencies** (blocked, depends, waiting): This document
- **Agent orchestration** (background_task, background_output): This document

---

## Resources

**Learning Document**: `learning/best-practices/task-management/parallel-task-execution.md`
**Agent Workflow**: `.ai/control-sack/grains/agent-execution-workflow.md`
**Task Template**: `learning/templates/specification/tasks-template.md`

---

## Batch Migration Pattern (Proven Effective)

When migrating N similar items (crates, files, modules), use parallel batch processing:

### Pattern: Parallel Batch Execution

```markdown
## Batches (5 items per batch, 6 parallel agents max)

| Batch | Items | Agent |
|-------|-------|-------|
| Batch 1 | item1, item2, item3, item4, item5 | bg_agent_1 |
| Batch 2 | item6, item7, item8, item9, item10 | bg_agent_2 |
| ... | ... | ... |
```

### Delegation Prompt for Batch Migration

```markdown
TASK: Migrate batch N items: [list items]
LOCATION: [base path]

For EACH item in batch:
1. [Step 1 - same for all]
2. [Step 2 - same for all]
3. [Step 3 - same for all]

PATTERN TO FOLLOW:
[Include exact code/config template]

IMPORTANT:
- Check actual exports/types before using
- Skip items that don't exist
- Handle errors gracefully

RETURN: List of files modified and actions taken per item
```

### Real Example: DI Crate Migration

Migrated 35 crates in ~5 minutes using 6 parallel agents vs ~35 minutes sequential:

```
Batch 1 (bg_001): research, workflows, execution, mcp, tools
Batch 2 (bg_002): config, activity-log, orchestration, specs, monitoring
Batch 3 (bg_003): undo-redo, vcs, permissions, security, cache
Batch 4 (bg_004): domain, learning, industry, safety, files
Batch 5 (bg_005): themes, images, completion, modes, commands
Batch 6 (bg_006): hooks, keybinds, teams, refactoring, parsers
Batch 7 (bg_007): generation, github, domain-agents, local-models, cli
```

### Benefits

- **7x speedup**: Parallel execution dramatically reduces total time
- **Consistent pattern**: All items follow identical transformation
- **Error isolation**: One batch failure doesn't block others
- **Easy verification**: Check results batch by batch

---

## Quick Reference

### Minimum Valid Task Entry

```markdown
- [ ] X.Y Task Title
  - _Dependencies: None_ → **DELEGATE**
  - _Requirements: R1_
  - _Design Sections: Component 1_
```

### Full Task Entry

```markdown
- [ ] X.Y Task Title
  - Description of what to do
  - Subtask details
  - _Dependencies: 1.1, 1.2_ → **DELEGATE** (parallel with X.Z)
  - _Requirements: R1, R2, R3_
  - _Design Sections: Component 1, Component 2_
  - _Notes: Any special instructions_
```

### Settings Block (Copy-Paste Ready)

```markdown
## Parallelization Settings

| Setting | Value | Description |
|---------|-------|-------------|
| `max_parallel_agents` | 4 | Maximum concurrent background agents |
| `min_parallel_agents` | 2 | Minimum eligible tasks to trigger parallelization |
| `delegation_mode` | `auto` | `auto` \| `manual` \| `disabled` |
| `spec_context_required` | `true` | Agents MUST load spec folder context |
```
