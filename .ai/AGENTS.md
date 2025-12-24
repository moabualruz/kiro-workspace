# AI SSD Agent Guide

> **Scope:** Specification-Driven Development workflows, spec management, routing, and gap fix processes.
> **Parent:** See root `AGENTS.md` for core agent identity and operating rules.

---

## Agent Routing & Spec Coordination

### `.agent-routing.json` – Single Source of Truth

This JSON file tells you:
- **What spec you're working on** (`entrypoint_spec`)
- **Which milestone/feature is active** (`default_milestone`, `default_feature`)
- **Where code goes** (`code_target_folder`, `tests_target_folder`)
- **What contexts matter** (`context_folders` - load these for spec understanding)
- **Current status** (`status`: active|paused|complete)

**Structure:**
```json
{
  "entrypoint_spec": ".ai/specs/ricecoder-ricegrep-fix-issues",
  "default_milestone": "gap-fixes-phase-2",
  "default_feature": "index-update-integration",
  "parent_project": "ricecoder",
  "target_project": "ricecoder/crates/ricegrep",
  "code_target_folder": "projects/ricecoder/crates/ricegrep/src/bin/mcp",
  "tests_target_folder": "projects/ricecoder/crates/ricegrep/tests",
  "context_folders": ["spec-context/", "architecture-context/"],
  "status": "active"
}
```

### Synchronization Rules (Non-Negotiable)

- **Before starting work:** Read entire routing file
- **After each completed task:** Refresh ALL fields (never partial updates)
- **Context changes:** If `code_target_folder` changes → update `context_folders` immediately
- **Status transitions:** `active` → `paused` (blocked) OR `active` → `complete` (after gap fixes)
- **Only clear routing:** When spec is FULLY delivered AND post-review gap fixes are COMPLETE

---

## Spec File Synchronization (MANDATORY)

**ALWAYS keep `tasks.md` in sync with progress. Update IMMEDIATELY after completing any subtask or task.**

| When | Action |
|------|--------|
| **Subtask started** | Mark `[-]` in tasks.md (in progress) |
| **Subtask completed** | Mark `[x]` in tasks.md, add status note |
| **Task completed** | Update task status to `✅ COMPLETE`, add completion date |
| **Phase completed** | Update phase summary section |
| **Tests added** | Update test counts in task notes |
| **Files created/modified** | Document in "Files Modified" section |

**Checkbox Convention:**
- `[ ]` = Not started (pending)
- `[-]` = In progress (started but incomplete)
- `[x]` = Complete (done)

**Update Pattern:**
```markdown
- [-] 2.2.1: Create FileRepository trait  ← IN PROGRESS
  - **Status:** 🔄 Working - started `src/application/ports.rs`
  
- [x] 2.2.1: Create FileRepository trait  ← COMPLETE
  - **Status:** ✅ DONE - `src/application/ports.rs`
  - Methods: `read`, `write`, `exists`, `delete`
```

**Failure to sync = broken spec state. Do NOT proceed to next task until tasks.md reflects current reality.**

### Task Execution Order

- **Always sequential:** Work through spec tasks by ID (1.1, 1.2, 1.3...) or alphabetical
- **No cherry-picking:** Complete current task before moving to next
- **Check routing first:** Next unfinished task in spec BEFORE new plan work
- **Documented divergence only:** Jump to another task only if current is blocked + blocking is documented

---

## SSD Workflow (Sequential Phases)

Follow these phases IN ORDER for each spec:

1. **Requirements** → Read/validate requirements.md, confirm acceptance criteria
2. **Design** → Read/validate design.md, confirm architecture decisions
3. **Tasks** → Read tasks.md, identify next unfinished task
4. **Research** → Load applicable steering + learning; if missing, run research workflow
5. **Implementation** → Write code; document in files; maintain traceability
6. **Testing** → Run full test suite; fix failures; verify zero warnings
7. **Sync tasks.md** → Mark subtasks `[x]`, update status, document files created/modified
8. **Trace Update** → Update spec status files; refresh `.agent-routing.json`

**⚠️ CRITICAL:** Step 7 (Sync tasks.md) must happen IMMEDIATELY after each subtask/task completion, not batched at the end.

---

## Post-Review Gap Fix Workflow (MANDATORY)

**NO SPECIFICATION IS COMPLETE WITHOUT THIS WORKFLOW.**

See `.ai/detailed-steering/workspace-spec-completion-gates.md` for full details.

### Quick Summary (5 Phases)

1. **Code Review** → Identify gaps between code and requirements
2. **Gap Fixes** → Implement all gaps; test; verify zero failures
3. **Steering & Learning** → Create docs; update steering; link to learning
4. **Update Spec Status** → Mark complete in all spec files
5. **Final Verification** → Complete verification checklist

### Completion Gate

Do NOT mark `.agent-routing.json` status as `"complete"` until:
- [ ] All gap fixes implemented
- [ ] 100% tests passing
- [ ] Steering updated for gap patterns
- [ ] Learning updated for future prevention
- [ ] Traceability complete (gaps → fixes → tests)
- [ ] All verification items checked

**If ANY item unchecked → spec is NOT complete.**

---

## Steering Category Discovery

Search `.ai/detailed-steering/` using these categories:

| Category | When to Search | Example Queries |
|----------|----------------|-----------------|
| **development-** | Implementing features, writing code | `development-async-patterns.md` |
| **architecture-** | System design, module organization | `architecture-module-split.md` |
| **quality-** | Error handling, logging, validation | `quality-error-handling-steering.md` |
| **security-** | Auth, encryption, permissions | `security-audit-logging.md` |
| **operations-** | Deployment, monitoring, releases | `operations-monitoring.md` |
| **language-** | Language-specific patterns | `language-rust-async-safety.md` |
| **workspace-** | Governance, specs, metadata | `workspace-spec-completion-gates.md` |

**Action:** Before starting ANY work, search for `[category]-[topic].md`. If found → load it. If NOT found → trigger research workflow (see `learning/AGENTS.md`).

---

## Common Workflows

### Starting a new spec
1. Load `.agent-routing.json`
2. Read spec files (requirements, design, tasks)
3. Load applicable steering for domain
4. Check latest learning for domain
5. Identify first unfinished task
6. Begin Task 1.1

### Implementing a feature
1. Load task from tasks.md
2. Search steering for `[category]-[feature].md`
3. Load learning for supporting knowledge
4. Implement with traceability comments
5. Test until 100% passing
6. **Update tasks.md IMMEDIATELY** (mark `[x]`, add status, files modified)
7. Refresh `.agent-routing.json`

### When stuck (no steering found)
1. Search `learning/` for related topics
2. Trigger research workflow (see `learning/AGENTS.md`)
3. Create learning + steering
4. Resume implementation with new steering
5. Document research time in task.md

---

## Session Restart Checklist

Start every session with:

- [ ] Read `.agent-routing.json` → confirm entrypoint spec
- [ ] Load spec files → understand current work
- [ ] Search `.ai/detailed-steering/` → load applicable rules
- [ ] Search `learning/` → load domain knowledge
- [ ] Identify next task → confirm task status
- [ ] Load research if needed → steering missing
- [ ] Resume work → maintain traceability
- [ ] Update routing → mark progress

---

## Logs & Historical Artifacts

### `.ai/logs/` - Session & Completion Records

| Type | Examples | Purpose |
|------|----------|---------|
| **Session summaries** | `SESSION_*.md` | Session continuation context |
| **Task completions** | `TASK_*_COMPLETION_SUMMARY.md` | Task completion records |
| **Phase reports** | `PHASE_*_COMPLETION_REPORT.md` | Milestone completion records |
| **Update summaries** | `*_UPDATE_SUMMARY.md` | Batch update records |
| **Temp files** | `temp_*.md`, `New_*.md` | Temporary/scratch files |

### `.ai/preparation/` - Analysis & Investigation

| Type | Examples | Purpose |
|------|----------|---------|
| **Analysis docs** | `*_ANALYSIS.md` | Deep-dive analysis artifacts |
| **Investigation** | `*_INVESTIGATION.md` | Root cause investigations |
| **Debug logs** | `*_DEBUG.md` | Debug session artifacts |
| **Research notes** | `*_FLOWS.md`, `*_INDEX.md` | Pre-implementation research |

**Rules:**
- Move completed session/task summaries to `logs/`
- Move analysis/investigation artifacts to `preparation/`
- Keep root folder clean (only active docs + core config)
- Reference these folders for historical context, not active work

---

## Reference

- **Root AGENTS.md** - Core identity, operating rules, examples
- **learning/AGENTS.md** - Research workflow, knowledge management
- **detailed-steering/INDEX.md** - Full steering catalog
- **detailed-steering/agent-execution-workflow.md** - Detailed 7-phase workflow
- **logs/** - Historical session artifacts and completion reports
