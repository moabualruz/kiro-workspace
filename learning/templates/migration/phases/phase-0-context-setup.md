# Phase 0: Canonical Context System (CCS) Setup

**Phase:** 0 of 6  
**Prerequisites:** None (this is the foundation)  
**Estimated Effort:** 1-3 days (small), 2-5 days (medium), 1 week (large)  
**Next Phase:** Phase 1 (Reference System Creation)

---

## Objectives

Establish the **single source of truth** for migration context:

1. **Identity:** Define what is being migrated and why
2. **Dependencies:** Inventory all dependencies (runtime, dev, implicit)
3. **Gaps:** Identify missing equivalents in target ecosystem
4. **Contracts:** Outline behavioral contracts (detailed in Phase 1)
5. **Status:** Initialize reference system tracking
6. **Standards:** Define skeleton for target standards
7. **Mappings:** Initialize mapping tables for types, errors, APIs

**Exit Criteria:** All 7 context files exist with no `{{placeholders}}` in critical sections.

---

## Tasks

### Task 0.1: Create Directory Structure
**Owner:** {{migration_owner}}  
**Effort:** 15 minutes

- [ ] Create `context/` directory in migration root
- [ ] Verify parent directory exists: `.ai/specs/{{project_name}}-migration/`
- [ ] Create `phases/` directory (for tracking this work)
- [ ] Create `prompts/` directory (for AI agent templates)

**Completion Check:**
```bash
ls -la {{migration_root}}/context/
ls -la {{migration_root}}/phases/
ls -la {{migration_root}}/prompts/
```

---

### Task 0.2: Complete Identity Document
**Owner:** {{migration_owner}}  
**Effort:** 2-4 hours

- [ ] Copy template: `learning/templates/migration/context/00_identity.md`
- [ ] Fill all `{{placeholders}}`:
  - `{{project_name}}`
  - `{{source_language}}` / `{{target_language}}`
  - `{{source_framework}}` / `{{target_framework}}`
  - `{{source_repository}}` / `{{target_repository}}`
  - `{{migration_owner}}`
  - `{{start_date}}` / `{{target_completion_date}}`
- [ ] Define migration scope (in-scope / out-of-scope)
- [ ] List stakeholders and decision-makers
- [ ] Document business justification

**Completion Check:**
- [ ] No `{{placeholders}}` remain in 00_identity.md
- [ ] Scope boundaries are explicit
- [ ] Success criteria defined

---

### Task 0.3: Complete Dependency Inventory
**Owner:** {{migration_owner}} + Tech Lead  
**Effort:** 4-8 hours (small), 1-2 days (medium), 2-3 days (large)

- [ ] Copy template: `learning/templates/migration/context/01_dependency_inventory.md`
- [ ] List **runtime dependencies**:
  - [ ] Libraries/packages
  - [ ] Frameworks
  - [ ] System libraries (OS-specific)
- [ ] List **development dependencies**:
  - [ ] Build tools
  - [ ] Test frameworks
  - [ ] Linters, formatters
- [ ] List **implicit dependencies**:
  - [ ] Environment variables
  - [ ] External services (databases, APIs)
  - [ ] File system expectations (paths, permissions)
- [ ] Mark **critical dependencies** (system cannot function without)
- [ ] Document infrastructure requirements:
  - [ ] OS/platform requirements
  - [ ] Hardware requirements (CPU, memory, disk)
  - [ ] Network requirements (ports, protocols)

**Completion Check:**
- [ ] All dependencies categorized
- [ ] No "TBD" entries in critical sections
- [ ] At least 90% of dependencies identified

---

### Task 0.4: Complete Dependency Gap Analysis (Initial)
**Owner:** Tech Lead  
**Effort:** 4-6 hours

- [ ] Copy template: `learning/templates/migration/context/02_dependency_gaps.md`
- [ ] For each source dependency, identify target equivalent:
  - **Exact Match:** Target has identical library
  - **Partial Match:** Target has similar library (document differences)
  - **No Match:** Target has no equivalent (flag for custom implementation)
- [ ] Create gap resolution priority table:
  - **P0 (Critical):** Must resolve before Phase 1 starts
  - **P1 (High):** Must resolve before Phase 3 starts
  - **P2 (Medium):** Must resolve before Phase 5 starts
  - **P3 (Low):** Can defer or accept as limitation
- [ ] Document mitigation strategies for unresolved gaps

**Completion Check:**
- [ ] All source dependencies have target equivalents OR gap documented
- [ ] P0 gaps have resolution plans
- [ ] Gap resolution timeline aligns with phase schedule

---

### Task 0.5: Define Behavioral Contracts Outline
**Owner:** Tech Lead  
**Effort:** 2-3 hours

- [ ] Copy template: `learning/templates/migration/context/03_behavioral_contracts.md`
- [ ] Create section outline for:
  - [ ] Public API contracts (entry points, signatures)
  - [ ] Internal module contracts (key functions)
  - [ ] Error handling contracts (what errors are thrown/returned)
  - [ ] Side effect contracts (file I/O, network, state mutations)
- [ ] Add placeholders for:
  - Function signatures (to be filled in Phase 1)
  - Characterization test references (to be filled in Phase 1)
  - Edge case documentation (to be filled in Phase 1)

**Completion Check:**
- [ ] Outline exists for all subsystems
- [ ] Section headers match source code structure
- [ ] Placeholder text guides Phase 1 work

**Note:** Full contract details are completed in Phase 1 after RS is running.

---

### Task 0.6: Document Reference System Status (Initialize)
**Owner:** Migration Lead  
**Effort:** 30 minutes

- [ ] Copy template: `learning/templates/migration/context/04_reference_status.md`
- [ ] Set initial status: "Not Started"
- [ ] Define verification checklist (to be used in Phase 1):
  - [ ] RS compiles
  - [ ] RS runs without crashes
  - [ ] RS produces expected output
  - [ ] Characterization tests exist
  - [ ] Characterization tests pass

**Completion Check:**
- [ ] Status tracking table exists
- [ ] Verification checklist defined

---

### Task 0.7: Define Target Standards (Skeleton)
**Owner:** Architect + Tech Lead  
**Effort:** 1-2 hours

- [ ] Copy template: `learning/templates/migration/context/05_target_standards.md`
- [ ] Create section outlines for:
  - [ ] **Structural Rules** (architecture, layering, module boundaries)
  - [ ] **Behavioral Rules** (error handling, logging, transactions)
  - [ ] **Code Rules** (naming, formatting, interfaces)
- [ ] Add placeholders for:
  - Architecture diagrams (to be filled in Phase 2)
  - Code examples (to be filled in Phase 2)
  - Rationale for each standard (to be filled in Phase 2)

**Completion Check:**
- [ ] Skeleton structure exists
- [ ] Section headers align with target language/framework best practices
- [ ] Placeholder text guides Phase 2 work

**Note:** Full standards are defined in Phase 2 after RS behavior is verified.

---

### Task 0.8: Initialize Mapping Tables
**Owner:** Tech Lead  
**Effort:** 1-2 hours

- [ ] Copy template: `learning/templates/migration/context/06_mapping_tables.md`
- [ ] Create empty tables for:
  - [ ] Type mappings (source type → target type)
  - [ ] Error mappings (source errors → target errors)
  - [ ] Event/callback mappings
  - [ ] API endpoint mappings (if applicable)
  - [ ] State/data structure mappings
- [ ] Add placeholder rows with examples from source code

**Completion Check:**
- [ ] All mapping table skeletons exist
- [ ] Column headers defined
- [ ] Example rows provide guidance for Phase 3 work

**Note:** Mappings are populated in Phase 3 when building the Conformance Layer.

---

## Exit Criteria (Phase 0 Complete)

- [ ] **All context files exist** in `context/` directory
- [ ] **No critical `{{placeholders}}`** remain unfilled
- [ ] **Dependency inventory ≥90% complete**
- [ ] **P0 dependency gaps** have resolution plans
- [ ] **Context files reviewed** by migration team
- [ ] **Phase 0 checklist** verified by migration lead

**Gate Keeper:** Migration Lead must sign off before Phase 1 begins.

---

## AI Agent Rules (Phase 0)

### Allowed Actions
✅ Read source code (for inventory purposes)  
✅ Create context files  
✅ Research dependencies and target equivalents  
✅ Populate templates with project-specific data  

### Prohibited Actions
❌ Modify source code  
❌ Create reference system code  
❌ Implement any migration logic  
❌ Make architectural decisions (defer to Phase 2)  

### Agent Prompt Template
```markdown
You are assisting with Phase 0 of a migration from {{source_language}} to {{target_language}}.

Your task: {{task_description}}

Rules:
1. Read source code in READ-ONLY mode
2. Create/update context file: {{context_file_path}}
3. Do NOT modify source code
4. Document findings, do not implement solutions

Context files to reference:
- 00_identity.md (migration scope)
- 01_dependency_inventory.md (dependency list)

Output format:
- Updated {{context_file_path}} with findings
- List of blockers or open questions
```

---

## Validation Checklist

Run this checklist before marking Phase 0 complete:

```bash
# Verify all context files exist
test -f context/00_identity.md && echo "✓ Identity" || echo "✗ Identity"
test -f context/01_dependency_inventory.md && echo "✓ Inventory" || echo "✗ Inventory"
test -f context/02_dependency_gaps.md && echo "✓ Gaps" || echo "✗ Gaps"
test -f context/03_behavioral_contracts.md && echo "✓ Contracts" || echo "✗ Contracts"
test -f context/04_reference_status.md && echo "✓ Status" || echo "✗ Status"
test -f context/05_target_standards.md && echo "✓ Standards" || echo "✗ Standards"
test -f context/06_mapping_tables.md && echo "✓ Mappings" || echo "✗ Mappings"

# Verify no critical placeholders remain
grep -r "{{project_name}}" context/ && echo "✗ Placeholders found" || echo "✓ No placeholders"
```

---

## Rollback Procedure

If Phase 0 cannot be completed:

1. **Identify blocker:** Missing information? Unclear scope? Dependency gaps?
2. **Escalate:** Notify stakeholders, request clarification
3. **Document decision:** Update `context/00_identity.md` with blocker details
4. **Pause migration:** Do NOT proceed to Phase 1 until resolved

**Common Blockers:**
- Incomplete source code access
- Undocumented dependencies
- Unclear business requirements
- Missing stakeholder buy-in

---

## References

- **Parent Guide:** `learning/templates/migration/phases/README.md`
- **Context Templates:** `learning/templates/migration/context/`
- **Next Phase:** `phase-1-reference-system.md`
