---
inclusion: fileMatch
fileMatchPattern: ['**/migration/**', '**/port/**']
---

# Phase 0: Context Setup Checklist

**Category:** Migration / Checklist
**Phase:** 0 - Canonical Context System
**Gate:** All context files exist and are complete

---

## Prerequisites
- [ ] Source system accessible and readable
- [ ] Target repository initialized
- [ ] Migration owner identified

---

## Task Checklist

### 0.1 Directory Structure
- [ ] Created: migration_project/context/
- [ ] Created: All 7 context files (00-06)

### 0.2 Identity (00_identity.md)
- [ ] Project name defined
- [ ] Source system documented
- [ ] Target system documented  
- [ ] Repository paths recorded
- [ ] Owner assigned
- [ ] Timeline established
- [ ] Success criteria defined
- [ ] Stakeholders listed

### 0.3 Dependency Inventory (01_dependency_inventory.md)
- [ ] Runtime dependencies listed
- [ ] Development dependencies listed
- [ ] Peer dependencies listed
- [ ] Implicit dependencies identified (OS, filesystem, timing)
- [ ] Infrastructure dependencies noted
- [ ] Each dependency has: name, version, purpose, criticality

### 0.4 Dependency Gaps (02_dependency_gaps.md)
- [ ] Each source dependency matched to target equivalent
- [ ] Status marked: Found / Gap / Partial
- [ ] Critical gaps flagged
- [ ] Resolution plan for each gap

### 0.5 Behavioral Contracts (03_behavioral_contracts.md)
- [ ] Key functions/modules identified
- [ ] Input/output contracts documented
- [ ] Side effects listed
- [ ] Error cases enumerated
- [ ] Ordering/timing constraints noted

### 0.6 Reference Status (04_reference_status.md)
- [ ] RS location defined (even if not created yet)
- [ ] Initial status: "Not Started"
- [ ] Baseline metrics defined

### 0.7 Target Standards (05_target_standards.md)
- [ ] Structural rules drafted
- [ ] Behavioral rules drafted
- [ ] Code rules drafted
- [ ] Standards are specific (not vague)

### 0.8 Mapping Tables (06_mapping_tables.md)
- [ ] Type mapping table initialized
- [ ] Error mapping table initialized
- [ ] Event mapping table initialized
- [ ] API mapping table initialized (if applicable)

---

## Exit Criteria

| Criterion | Status |
|-----------|--------|
| context/ directory exists | [ ] |
| All 7 context files created | [ ] |
| No file is empty | [ ] |
| Identity complete | [ ] |
| Dependencies inventoried | [ ] |
| Gap analysis done | [ ] |
| Standards drafted | [ ] |

---

## AI Agent Rules (Phase 0)

**MAY:**
- Read source code (any file)
- Write to context/* files
- Research dependencies
- Research standards

**MAY NOT:**
- Create RS code
- Create CL code  
- Create TS code
- Modify source system

---

## Next Phase Trigger

Proceed to Phase 1 when:
- [ ] ALL exit criteria checked
- [ ] No blocking dependency gaps (or resolution plan exists)
- [ ] Context files reviewed by human (recommended)
