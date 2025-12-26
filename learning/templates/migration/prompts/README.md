# AI Task Prompt Templates for Migration

## Purpose

This directory contains **prompt templates** that enforce phase discipline during migrations. These templates ensure AI agents:

- Remain within current phase boundaries
- Read context files before acting
- Follow explicit constraints
- Verify work before completion
- Do NOT move code before Phase 5
- Do NOT apply standards to Reference System

---

## Template Files

| File | Purpose | When to Use |
|------|---------|-------------|
| **agent-control-model.md** | Master control document defining all phase constraints | Reference for all tasks |
| **task-template.md** | Fill-in-the-blank template for individual tasks | Every migration task |
| **phase-gate-enforcement.md** | Gate validation prompts for phase transitions | Before moving to next phase |
| **slice-migration-template.md** | Specialized template for Phase 5 slice work | Each vertical slice migration |

---

## How to Use These Templates

### 1. Always Start with Agent Control Model

Before creating any task prompt, read `agent-control-model.md` to understand:
- Phase constraints (what's allowed/forbidden)
- Mandatory prompt structure
- Anti-patterns that block execution

### 2. Copy Task Template for Each Task

```bash
# For general tasks
cp prompts/task-template.md prompts/current-task-prompt.md

# For Phase 5 slice work
cp prompts/slice-migration-template.md prompts/slice-{{slice_name}}-prompt.md
```

### 3. Fill Placeholders

Replace all `{{placeholders}}` with project-specific values:
- `{{phase_number}}` → Current phase (0-6)
- `{{system}}` → RS, CL, TS, or context
- `{{file_list}}` → Specific files AI may edit
- `{{task_description}}` → Concrete task

### 4. Paste Filled Template to AI

Once filled, copy the completed prompt and paste it to your AI agent. The structured format ensures:
- AI reads context files first
- AI stays within scope
- AI verifies work before marking complete

---

## Prompt Structure (Mandatory)

All task prompts MUST include these 7 sections:

1. **PHASE** - Current phase number and name
2. **SYSTEM SCOPE** - Which system (RS/CL/TS/context) and file boundaries
3. **CONTEXT REFRESH** - Files to read before acting
4. **TASK DESCRIPTION** - Specific, atomic task
5. **CONSTRAINTS** - MUST DO and MUST NOT DO lists
6. **SLICE SCOPE** - (Phase 5 only) Slice boundaries
7. **VERIFICATION** - Checklist before completion

**Without these sections, the prompt is invalid.**

---

## Phase Enforcement Rules

### What AI Agents MAY Do Per Phase

| Phase | MAY Create/Edit | MAY NOT Do |
|-------|----------------|-----------|
| **0** | Context files | Modify source, create RS/CL/TS |
| **1** | RS code, characterization tests | Apply standards to RS |
| **2** | context/05_target_standards.md | Modify RS/CL/TS code |
| **3** | CL adapters, TS interfaces | Modify RS, implement TS logic |
| **4** | CL/TS integration code | Move code from RS, modify RS |
| **5** | Native TS, delete RS slices | Touch other slices, skip differential tests |
| **6** | Cleanup (delete RS, update docs) | Add features, skip validation |

### Common Violations (STOP These)

❌ **"Just refactor the RS code to follow standards"** → RS is frozen, no refactoring  
❌ **"Move this function from RS to TS"** → Movement forbidden until Phase 5  
❌ **"I already understand this code"** → MUST read context files, no assumptions  
❌ **"Fix all the files at once"** → Phase 5 is one slice at a time

---

## Example: Proper Task Prompt

```markdown
### Phase & Scope
PHASE: 3 - Conformance Layer
SYSTEM: CL

### Context Refresh
READ BEFORE ACTING:
- context/00_identity.md
- context/05_target_standards.md
- context/06_mapping_tables.md

### Task
TASK: Create UserRepository adapter in Conformance Layer

EXPECTED OUTCOME:
- File: conformance_layer/adapters/user_repository_adapter.rs
- Adapter implements IUserRepository interface
- Adapter calls RS UserRepositoryImpl
- Type translations documented in 06_mapping_tables.md

### File Scope
MAY EDIT:
- conformance_layer/adapters/user_repository_adapter.rs
- context/06_mapping_tables.md

MAY NOT EDIT:
- reference_system/*
- target_system/domain/*

### Constraints
MUST DO:
- Read context files listed above
- Follow adapter pattern from conformance_layer/adapters/README.md
- Document type mappings

MUST NOT DO:
- Modify Reference System code
- Implement business logic in adapter
- Skip error handling

### Verification
BEFORE COMPLETING:
- [ ] Context files read
- [ ] Adapter compiles
- [ ] IUserRepository interface implemented
- [ ] Type mappings documented
```

---

## Template Versioning

| Version | Date | Changes |
|---------|------|---------|
| 1.0 | 2025-01-XX | Initial templates created |

**Update this table when modifying templates.**

---

## Anti-Patterns (DO NOT)

❌ Creating task prompts without reading agent-control-model.md  
❌ Skipping the CONTEXT REFRESH section  
❌ Using vague task descriptions ("improve the code")  
❌ Not specifying file scope boundaries  
❌ Allowing AI to work across multiple slices in Phase 5  

---

## Success Criteria

Prompts are effective when:

✅ AI reads context files before acting  
✅ AI stays within phase boundaries  
✅ AI asks clarifying questions when scope unclear  
✅ AI verifies work before marking complete  
✅ Migration phases complete without rollbacks  

---

## References

- **Parent Guide:** `learning/templates/migration/README.md`
- **Phase Details:** `learning/templates/migration/phases/README.md`
- **Context Files:** `learning/templates/migration/context/README.md`
