---
inclusion: always
---

# Development: Parallel Batch Migration Pattern

**Category:** Development Workflow / Task Management  
**Version:** 1.0  
**Date:** 2025-12-25  
**Authority:** AGENTS.md, task-parallelization-steering.md

**Purpose:**  
Define the standard pattern for migrating multiple similar items (files, modules, crates, packages) using parallel background agents. This pattern dramatically reduces migration time while maintaining consistency.

---

## Executive Summary

**Core Pattern**: When migrating N similar items with identical transformation logic, batch them into groups and process each batch with a parallel background agent.

**Key Benefits**:
- **~7x speedup**: 35 items in ~5 min vs ~35 min sequential
- **Consistent transformation**: All items follow identical pattern
- **Error isolation**: One batch failure doesn't block others
- **Easy verification**: Check results batch by batch

---

## When to Use This Pattern

### Ideal Scenarios

| Scenario | Example |
|----------|---------|
| **Code migration** | Updating 30+ files to new API |
| **Pattern application** | Adding DI modules to all crates |
| **Refactoring** | Renaming across many files |
| **Configuration updates** | Updating configs in all packages |
| **Documentation** | Adding headers to all files |

### Prerequisites

- [ ] Items are independent (no cross-dependencies during migration)
- [ ] Transformation is identical for all items
- [ ] Pattern is well-defined and documented
- [ ] 5+ items to migrate (smaller counts → manual is fine)

### NOT Suitable When

- Items have complex interdependencies
- Each item requires unique handling
- Order of migration matters
- Human review needed per item

---

## Pattern Implementation

### Step 1: Define the Pattern Template

Create a clear, copy-paste ready template for the transformation:

```markdown
## Pattern Template

For EACH item:
1. [Step 1 - identical for all]
2. [Step 2 - identical for all]  
3. [Step 3 - identical for all]

Example (with actual code/config):
```
[Concrete example showing exact transformation]
```
```

### Step 2: Batch the Items

Group items into batches of 4-6 items each:

```markdown
## Batches (5 items per batch, 6 parallel agents max)

| Batch | Items |
|-------|-------|
| Batch 1 | item1, item2, item3, item4, item5 |
| Batch 2 | item6, item7, item8, item9, item10 |
| Batch 3 | item11, item12, item13, item14, item15 |
...
```

**Batch Size Guidelines**:
- 4-6 items per batch (balance parallelism vs. agent load)
- Max 6-8 parallel agents (avoid overwhelming system)
- Group related items together when possible

### Step 3: Create Delegation Prompt

Each agent receives identical prompt structure:

```markdown
TASK: Migrate batch N items: [list items]
LOCATION: [base path]

For EACH item in batch:
1. [Step 1]
2. [Step 2]
3. [Step 3]

PATTERN TO FOLLOW:
[Include exact template with code examples]

IMPORTANT:
- Check actual structure before applying pattern
- Skip items that don't exist or don't match criteria
- Handle errors gracefully (log and continue)
- Do NOT modify items outside your batch

RETURN: Summary report with:
- Items successfully migrated
- Items skipped (with reason)
- Any errors encountered
```

### Step 4: Launch Parallel Agents

```
# Fire all batch agents simultaneously
background_task(agent="general", prompt="Batch 1: ...")
background_task(agent="general", prompt="Batch 2: ...")
background_task(agent="general", prompt="Batch 3: ...")
...

# Continue with other work while agents run
# Collect results as they complete
```

### Step 5: Collect and Verify Results

As each agent completes:
1. Review the summary report
2. Spot-check a few items per batch
3. Run build/lint/test if applicable
4. Document any issues for follow-up

---

## Real-World Examples

### Example 1: DI Module Migration (Rust)

**Context**: Migrate 35 crates to factory-return DI pattern

**Batches**:
```
Batch 1: research, workflows, execution, mcp, tools
Batch 2: config, activity-log, orchestration, specs, monitoring
Batch 3: undo-redo, vcs, permissions, security, cache
Batch 4: domain, learning, industry, safety, files
Batch 5: themes, images, completion, modes, commands
Batch 6: hooks, keybinds, teams, refactoring, parsers
Batch 7: generation, github, domain-agents, local-models, cli
```

**Result**: 35 crates migrated in ~5 minutes (7 parallel agents)

### Example 2: API Version Migration (TypeScript)

**Context**: Update 50 API handlers from v1 to v2 schema

**Pattern**:
```typescript
// Before
export const handler = (req: V1Request) => ...

// After  
export const handler = (req: V2Request) => {
  const migrated = migrateV1ToV2(req);
  ...
}
```

**Batches**: 10 batches of 5 handlers each

### Example 3: License Header Addition

**Context**: Add license header to 200 source files

**Pattern**: Prepend standard header block

**Batches**: 20 batches of 10 files each

---

## Language/Framework-Specific Considerations

| Language | Notes |
|----------|-------|
| **Rust** | Check Cargo.toml deps, run `cargo check` per crate |
| **TypeScript** | Run `tsc --noEmit` after batch |
| **Python** | Check imports, run `mypy` if typed |
| **Go** | Run `go build ./...` after batch |
| **Java/Kotlin** | Gradle/Maven dependency resolution |

---

## Error Handling

### Batch Failure

```
IF batch agent returns errors:
  1. Review error report
  2. Fix blocking issues manually
  3. Re-run batch for remaining items
  4. Do NOT block other batches
```

### Partial Success

```
IF batch partially succeeds:
  1. Accept successful items
  2. Create follow-up task for failed items
  3. Document failure patterns
```

### Verification Failure

```
IF build/test fails after migration:
  1. Identify which batch caused failure
  2. Revert that batch if needed
  3. Fix and re-apply
```

---

## Investigation Triggers

**Create Task-Specific Pattern When**:
- New type of migration not covered here
- Framework-specific migration tooling exists
- Team needs documented migration playbook

**Investigation Steps**:
1. Document the transformation pattern clearly
2. Test on 2-3 items manually first
3. Batch remaining items
4. Run parallel migration
5. Document learnings in `learning/`

---

## Conditional Loading

**Always Load**: When migrating 5+ similar items

**Load When Needed** (trigger keywords):
- **Batch migration** (migrate, batch, parallel): This document
- **Multi-file update** (update all, refactor all): This document
- **Pattern application** (apply pattern, standardize): This document

---

## Related Documents

- **Task Parallelization**: `.ai/control-sack/grains/task-parallelization-steering.md`
- **Agent Workflow**: `.ai/control-sack/grains/agent-execution-workflow.md`
