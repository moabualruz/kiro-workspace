# Migration Phases Overview

## Phase Sequence & Dependencies

This playbook defines **7 phases (0-6)** for system migration with strict dependency ordering:

```
Phase 0: CCS Setup → Phase 1: RS Creation → Phase 2: Standards → 
Phase 3: Conformance → Phase 4: Alignment → Phase 5: Slice Migration → 
Phase 6: Decommission
```

---

## Phase Summary Table

| Phase | Name | Prerequisites | Key Deliverables | Exit Gate | Est. Effort |
|-------|------|---------------|------------------|-----------|-------------|
| **0** | CCS Setup | None | 7 context files created | All context files exist | 1-3 days |
| **1** | RS Creation | Phase 0 | Compiling RS, characterization tests | Tests pass, RS verified | 1-2 weeks |
| **2** | Standards | Phase 1 | Target standards documented | Standards complete, examples exist | 3-5 days |
| **3** | Conformance | Phase 2 | Conformance Layer (CL) created | TS→CL→RS wired | 1-2 weeks |
| **4** | Alignment | Phase 3 | TS builds, all tests pass via CL | No code moved yet, tests green | 1 week |
| **5** | Slice Migration | Phase 4 | Native TS implementations | All slices migrated | 4-12 weeks |
| **6** | Decommission | Phase 5 | RS removed, CL minimal | Migration complete | 3-5 days |

---

## Phase Dependencies (Critical Path)

### Cannot Start Phase N Until:

- **Phase 1:** All context files from Phase 0 complete
- **Phase 2:** RS compiles and runs (Phase 1)
- **Phase 3:** Target standards documented (Phase 2)
- **Phase 4:** Conformance Layer exists (Phase 3)
- **Phase 5:** All characterization tests pass through TS→CL→RS (Phase 4)
- **Phase 6:** ALL vertical slices migrated to native TS (Phase 5)

**Violation:** Starting Phase N without completing Phase N-1 invalidates all subsequent work.

---

## Phase Gates (What Must Be True to Exit)

### Phase 0 Exit Gate
- [ ] `context/00_identity.md` complete (no `{{placeholders}}`)
- [ ] `context/01_dependency_inventory.md` complete
- [ ] `context/02_dependency_gaps.md` initial assessment done
- [ ] `context/03_behavioral_contracts.md` outline exists
- [ ] `context/04_reference_status.md` initialized
- [ ] `context/05_target_standards.md` skeleton exists
- [ ] `context/06_mapping_tables.md` initialized

### Phase 1 Exit Gate
- [ ] Reference System (RS) compiles without errors
- [ ] RS runs and produces output
- [ ] Characterization tests exist and pass
- [ ] `04_reference_status.md` marks RS as "verified"
- [ ] Behavioral contracts documented in `03_behavioral_contracts.md`

### Phase 2 Exit Gate
- [ ] `05_target_standards.md` complete with:
  - [ ] Structural rules (architecture, layering)
  - [ ] Behavioral rules (errors, transactions, logging)
  - [ ] Code rules (naming, formatting, interfaces)
- [ ] Example code exists for each standard
- [ ] Standards reviewed and approved

### Phase 3 Exit Gate
- [ ] Conformance Layer (CL) directory exists
- [ ] All RS functionality accessible through CL adapters
- [ ] Target System (TS) can call CL (even if TS is just stubs)
- [ ] `06_mapping_tables.md` documents all translations
- [ ] Dependency graph: TS → CL → RS

### Phase 4 Exit Gate
- [ ] TS builds with zero warnings
- [ ] All characterization tests pass when run via TS entry points
- [ ] Standards compliance verified (linting, type checking)
- [ ] **CRITICAL:** No code has moved from RS to TS yet
- [ ] TS exists purely as a standards-compliant facade

### Phase 5 Exit Gate
- [ ] All vertical slices migrated to native TS
- [ ] Differential tests pass for each slice
- [ ] Traffic routed to TS implementations
- [ ] RS code for migrated slices deleted/archived
- [ ] Slice tracking table shows 100% completion

### Phase 6 Exit Gate
- [ ] `reference_system/` directory deleted or archived
- [ ] CL minimal (only third-party adapters remain, if any)
- [ ] All tests pass against TS only
- [ ] Documentation updated (no RS references)
- [ ] Migration marked complete in context files

---

## Rollback Points

| Rollback From | Rollback To | Action Required |
|---------------|-------------|-----------------|
| Phase 1 | Phase 0 | Delete RS code, restart with corrected context |
| Phase 2 | Phase 1 | Revise standards, keep RS unchanged |
| Phase 3 | Phase 2 | Delete CL, reconsider standards |
| Phase 4 | Phase 3 | Fix TS wiring, do not proceed to migration |
| Phase 5 (mid-slice) | Phase 4 | Revert slice, fix differential tests |
| Phase 6 | Phase 5 | Re-instantiate RS, re-migrate failed slices |

**Golden Rule:** If tests fail in Phase N, DO NOT proceed to Phase N+1.

---

## Effort Estimation Guidelines

### Small Migration (< 5K LOC)
- Phase 0: 1 day
- Phase 1: 3-5 days
- Phase 2: 2 days
- Phase 3: 3-5 days
- Phase 4: 2-3 days
- Phase 5: 2-4 weeks (10-20 slices)
- Phase 6: 1 day
- **Total:** 3-5 weeks

### Medium Migration (5K-20K LOC)
- Phase 0: 2-3 days
- Phase 1: 1-2 weeks
- Phase 2: 3-5 days
- Phase 3: 1-2 weeks
- Phase 4: 1 week
- Phase 5: 6-10 weeks (30-50 slices)
- Phase 6: 2-3 days
- **Total:** 10-16 weeks

### Large Migration (> 20K LOC)
- Phase 0: 1 week
- Phase 1: 2-4 weeks
- Phase 2: 1 week
- Phase 3: 2-3 weeks
- Phase 4: 1-2 weeks
- Phase 5: 12-24 weeks (50-100+ slices)
- Phase 6: 1 week
- **Total:** 20-36 weeks

**Factors affecting effort:**
- Dependency complexity
- Test coverage in source system
- Team familiarity with target language/framework
- Domain complexity
- Availability of target equivalents for source dependencies

---

## AI Agent Coordination

### Phase-Specific Agent Rules

**Phase 0-2:** Agents work in **read-only mode** on existing code
- May create context files
- May research dependencies
- **May NOT modify source code**

**Phase 3:** Agents work in **CL-only mode**
- May create conformance layer code
- May create TS interfaces
- **May NOT modify RS code**

**Phase 4:** Agents work in **TS+CL mode**
- May edit TS and CL
- **May NOT move code from RS**
- **May NOT modify RS**

**Phase 5:** Agents work in **slice migration mode**
- May create native TS implementations
- May delete RS code **for completed slices only**
- **ONE slice per task** (no batch migrations)

**Phase 6:** Agents work in **cleanup mode**
- May delete RS directory
- May simplify CL
- May update all documentation

---

## Common Pitfalls

1. **Skipping Phase 0:** Leads to ambiguous scope, missed dependencies
2. **Moving code before Phase 5:** Breaks the safety net (RS → CL → TS)
3. **Batch migrating slices:** Impossible to debug failures
4. **Not running differential tests:** Silent behavior drift
5. **Decommissioning RS too early:** No rollback path

---

## Success Metrics

Track these throughout migration:

- **Phase 0:** Context file completeness (7/7 files complete)
- **Phase 1:** Test coverage (% of RS behavior captured)
- **Phase 2:** Standards coverage (% of code rules defined)
- **Phase 3:** Adapter coverage (% of RS functions wrapped)
- **Phase 4:** Test pass rate (100% required to exit)
- **Phase 5:** Slice completion (% of slices migrated)
- **Phase 6:** Cleanup completion (RS deleted, docs updated)

---

## References

- **Parent Playbook:** `learning/templates/migration/README.md`
- **Context Files Guide:** `learning/templates/migration/context/README.md`
- **Agent Prompts:** `learning/templates/migration/prompts/README.md`
- **SSD Methodology:** `learning/knowledge-base/specification-driven-development/`
