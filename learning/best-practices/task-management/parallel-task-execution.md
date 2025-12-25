# Parallel Task Execution for AI Agents

**Category:** Task Management / AI Orchestration  
**Version:** 1.0  
**Date:** 2025-12-25  
**Author:** AI Architect

---

## Overview

This document defines best practices for parallel task execution when using multiple AI agents to process independent work items. The pattern significantly reduces wall-clock time for large task lists by leveraging concurrent execution.

---

## Core Principles

### 1. Independence Detection

Tasks can run in parallel **if and only if**:
- They have no data dependencies on each other
- They don't modify the same files
- Their outputs don't need to be merged
- Order of completion doesn't affect correctness

### 2. Dependency Graph

Before parallelization, construct a dependency graph:

```
Task A ──► Task C ──► Task E
            ↑
Task B ─────┘

A, B can run in parallel (no deps on each other)
C must wait for A, B
E must wait for C
```

### 3. Resource Constraints

Even independent tasks must respect:
- **Max concurrent agents**: System/cost limit (default: 4)
- **API rate limits**: Token/request limits
- **File system locks**: If accessing shared resources

---

## Task Document Settings

Every `tasks.md` file MUST include a settings block:

```markdown
## Parallelization Settings

| Setting | Value | Description |
|---------|-------|-------------|
| `max_parallel_agents` | 4 | Maximum concurrent background agents |
| `min_parallel_agents` | 2 | Minimum agents to justify parallelization |
| `delegation_mode` | `auto` | `auto`, `manual`, or `disabled` |
| `spec_context_required` | `true` | Agents must load spec context |
```

### Settings Explained

| Setting | Values | Default | Purpose |
|---------|--------|---------|---------|
| `max_parallel_agents` | 1-20 | 4 | Upper bound on concurrent agents |
| `min_parallel_agents` | 1-10 | 2 | Skip parallelization if fewer eligible tasks |
| `delegation_mode` | auto/manual/disabled | auto | How parallelization is triggered |
| `spec_context_required` | true/false | true | Force agents to load spec folder |

---

## Delegation Protocol

### Mandatory Context for Delegated Agents

When delegating to a background agent, ALWAYS include:

```markdown
## Delegation Prompt (MANDATORY SECTIONS)

### 1. SPEC CONTEXT (Required)
You are working on spec: `[spec_folder_path]`
- Read `requirements.md` for requirements [list relevant R#]
- Read `design.md` for design sections [list relevant sections]
- The task references: _Requirements: [X]_, _Design Sections: [Y]_

### 2. TASK DEFINITION
- Task ID: [X.Y.Z]
- Task Title: [title]
- Subtasks: [list]

### 3. EXPECTED OUTCOMES
- [ ] Deliverable 1
- [ ] Deliverable 2
- [ ] Files created/modified: [list]

### 4. CONSTRAINTS (MUST DO)
- Follow the 4-phase procedure for crate processing
- Run clippy on modified files
- Update crate README.md if documenting
- Report any issues found

### 5. CONSTRAINTS (MUST NOT DO)
- Do NOT modify files outside task scope
- Do NOT skip any subtask
- Do NOT leave work incomplete
- Do NOT proceed if blocked (report back instead)

### 6. REPORT FORMAT
Return a structured report:
```json
{
  "task_id": "X.Y.Z",
  "status": "complete|failed|blocked",
  "files_modified": ["path1", "path2"],
  "issues_found": ["issue1"],
  "test_results": "pass|fail|skipped",
  "notes": "any additional context"
}
```

### 7. TRACEABILITY
- _Requirements: [R#]_
- _Design Sections: [Section names]_
- _Dependencies: [Task IDs or None]_
```

---

## Main Agent Orchestration Loop

```python
# Pseudocode for main agent behavior

def execute_parallel_tasks(tasks_md, settings):
    max_agents = settings.max_parallel_agents  # default 4
    min_agents = settings.min_parallel_agents  # default 2
    active_tasks = {}  # task_id -> background_task_id
    
    while incomplete_tasks_exist(tasks_md):
        # 1. Find eligible tasks (no unmet dependencies)
        eligible = find_tasks_with_met_dependencies(tasks_md)
        
        # 2. Skip parallelization if too few eligible
        if len(eligible) < min_agents and len(active_tasks) == 0:
            # Execute sequentially in main agent
            execute_directly(eligible[0])
            continue
        
        # 3. Delegate up to max_agents
        slots_available = max_agents - len(active_tasks)
        to_delegate = eligible[:slots_available]
        
        for task in to_delegate:
            prompt = build_delegation_prompt(task, spec_folder)
            task_id = background_task(agent="general", prompt=prompt)
            active_tasks[task.id] = task_id
            mark_task_in_progress(tasks_md, task.id)
        
        # 4. Collect completed results
        for task_id, bg_id in list(active_tasks.items()):
            result = background_output(bg_id, block=False)
            if result:
                process_result(result)
                mark_task_complete(tasks_md, task_id)
                del active_tasks[task_id]
        
        # 5. Wait if all slots full
        if len(active_tasks) >= max_agents:
            wait_for_any_completion(active_tasks)
    
    # 6. Cleanup
    background_cancel(all=True)
```

---

## Dependency Notation Standards

### In tasks.md

```markdown
- [ ] 4.1 Process ricecoder-di
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 4.2, 4.3)
  - _Requirements: R6, R7_
  - _Design Sections: Component 1_
```

### Dependency Values

| Notation | Meaning |
|----------|---------|
| `_Dependencies: None_` | No blockers, eligible immediately |
| `_Dependencies: 1.1_` | Blocked until task 1.1 complete |
| `_Dependencies: 1.1, 1.2_` | Blocked until both 1.1 AND 1.2 complete |
| `_Dependencies: Phase 1_` | Blocked until entire Phase 1 complete |

### Delegation Markers

| Marker | Meaning |
|--------|---------|
| `→ **DELEGATE**` | Eligible for background agent |
| `→ **DELEGATE** (parallel with X, Y)` | Can run with specified tasks |
| `⚠️ **MAIN AGENT**` | Must execute in main agent |

---

## Parallelization Patterns

### Pattern 1: Independent Crates

```markdown
> **Parallelization**: ALL crates can run in parallel after Phase 1 completes.

- [ ] 4.1 Process crate-a
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 4.2, 4.3, 4.4)

- [ ] 4.2 Process crate-b
  - _Dependencies: 1.1_ → **DELEGATE** (parallel with 4.1, 4.3, 4.4)
```

### Pattern 2: Sequential with Parallel Subtasks

```markdown
- [ ] 17.1 Process main-crate ⚠️ **MAIN AGENT**
  - _Dependencies: 1.1_ (blocks subsequent tasks)

- [ ] 17.2 Implement views (AFTER 17.1)
  - _Dependencies: 17.1_
  
  - [ ] 17.2.1 ViewA → **DELEGATE** (parallel with 17.2.2, 17.2.3)
  - [ ] 17.2.2 ViewB → **DELEGATE** (parallel with 17.2.1, 17.2.3)
  - [ ] 17.2.3 ViewC → **DELEGATE** (parallel with 17.2.1, 17.2.2)
```

### Pattern 3: Critical Path Blocking

```markdown
- [ ] 1.1 Fix critical blocker ⚠️ **MAIN AGENT EXECUTES DIRECTLY**
  - _Dependencies: None (but blocks ALL subsequent tasks)_
```

---

## Error Handling

### Agent Failure

```python
if result.status == "failed":
    if retry_count < 2:
        re_delegate(task, retry_count + 1)
    else:
        escalate_to_main_agent(task)
        mark_task_needs_attention(tasks_md, task.id)
```

### Agent Blocked

```python
if result.status == "blocked":
    # Agent couldn't complete due to external dependency
    update_dependencies(tasks_md, task.id, result.blocking_reason)
    mark_task_pending(tasks_md, task.id)
```

---

## Performance Optimization

### Batch Size Tuning

| Scenario | Recommended max_parallel_agents |
|----------|--------------------------------|
| Simple documentation tasks | 8-10 |
| Code modification tasks | 4-6 |
| Complex refactoring | 2-4 |
| Integration with external APIs | 2-3 |

### Monitoring

Track these metrics:
- **Completion rate**: Tasks completed per hour
- **Failure rate**: Failed delegations / total delegations
- **Wait time**: Time tasks spend in queue
- **Parallelism efficiency**: Actual concurrent / max allowed

---

## Anti-Patterns

### 1. Over-Parallelization

❌ **Wrong**: Delegating 50 tasks simultaneously
✅ **Right**: Limit to max_parallel_agents (default 4)

### 2. Missing Context

❌ **Wrong**: Delegating without spec folder reference
✅ **Right**: Always include requirements.md and design.md references

### 3. Ignoring Dependencies

❌ **Wrong**: Delegating task before dependencies complete
✅ **Right**: Check dependency status before delegation

### 4. No Result Collection

❌ **Wrong**: Delegating and forgetting to collect results
✅ **Right**: Always call background_output() and update tasks.md

---

## Related Documents

- **Grain**: `.ai/control-sack/grains/task-parallelization-steering.md`
- **Task Template**: `learning/templates/specification/tasks-template.md`
- **Agent Workflow**: `.ai/control-sack/grains/agent-execution-workflow.md`
