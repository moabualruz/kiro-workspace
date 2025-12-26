---
inclusion: fileMatch
fileMatchPattern: ['**/migration/**', '**/port/**']
---

# Phase 6: Decommission & Cleanup Checklist

**Category:** Migration / Checklist
**Phase:** 6 - Decommission & Cleanup (Final Cleanup)
**Gate:** RS deleted, CL removed, TS owns all, context archived

---

## Prerequisites
- [ ] Phase 5 complete (all slices migrated)
- [ ] RS completely deleted
- [ ] All tests pass against TS

---

## Task Checklist

### 6.1 Reference System Cleanup
- [ ] Verified: RS directory empty or deleted
- [ ] Verified: RS build files removed
- [ ] Verified: RS dependencies removed
- [ ] Verified: RS tests removed
- [ ] Updated: 04_reference_status.md (status: "Decommissioned")

### 6.2 Conformance Layer Removal
- [ ] Evaluated: Is CL still needed?
  - **If NO**: Remove CL (most common)
  - **If YES**: Document why (rare cases: long-term adapter)

#### If Removing CL:
- [ ] Updated: TS to call native implementations directly
- [ ] Deleted: CL adapter files
- [ ] Deleted: CL type conversions (now in TS)
- [ ] Deleted: CL error mappings (now in TS)
- [ ] Verified: All tests still pass

#### If Keeping CL:
- [ ] Documented: Reason for keeping CL
- [ ] Documented: Long-term maintenance plan
- [ ] Verified: CL is standards-compliant

### 6.3 Test Consolidation
- [ ] Removed: Differential tests (no longer needed)
- [ ] Removed: Alignment tests (no longer needed)
- [ ] Kept: TS unit tests
- [ ] Kept: TS integration tests
- [ ] Verified: Test coverage ≥ original RS coverage

### 6.4 Documentation Update
- [ ] Updated: Project README
- [ ] Updated: API documentation
- [ ] Updated: Architecture diagrams
- [ ] Removed: RS references
- [ ] Removed: CL references (if removed)

### 6.5 Context Archival
- [ ] Created: context/MIGRATION_COMPLETE.md
  - [ ] Migration start date
  - [ ] Migration end date
  - [ ] Final status
  - [ ] Key metrics
  - [ ] Lessons learned
- [ ] Archived: context/ directory (move to docs/migration-archive/)
- [ ] Optional: Delete context/ if archival complete

### 6.6 Final Validation
- [ ] All tests pass
- [ ] Zero build warnings
- [ ] Performance meets requirements
- [ ] All standards applied
- [ ] Documentation complete

### 6.7 Release Preparation
- [ ] Updated: CHANGELOG.md
- [ ] Updated: Version number
- [ ] Created: Migration release notes
- [ ] Tagged: Git release

---

## Exit Criteria

| Criterion | Status |
|-----------|--------|
| RS deleted | [ ] |
| CL removed (or documented) | [ ] |
| All differential tests removed | [ ] |
| TS owns all functionality | [ ] |
| All tests pass | [ ] |
| Zero warnings | [ ] |
| Documentation updated | [ ] |
| Context archived | [ ] |

---

## AI Agent Rules (Phase 6)

**MAY:**
- Delete RS files
- Delete CL files (if approved)
- Delete differential tests
- Update documentation
- Archive context files

**MAY NOT:**
- Delete TS code
- Skip final validation
- Skip documentation updates

---

## Validation Questions

Before marking migration complete, answer:

- [ ] Is ALL RS code deleted?
- [ ] Is CL removed (or intentionally kept)?
- [ ] Do ALL tests pass?
- [ ] Is test coverage ≥ original?
- [ ] Is performance acceptable?
- [ ] Are ALL standards applied?
- [ ] Is documentation complete?
- [ ] Can I deploy to production?

**If ANY answer is "no" → Phase 6 NOT complete**

---

## Lessons Learned (Required)

Document in MIGRATION_COMPLETE.md:

### What Went Well
- [ ] List 3-5 successes

### What Went Poorly
- [ ] List 3-5 challenges

### What to Do Differently Next Time
- [ ] List 3-5 improvements

### Metrics
- [ ] Migration duration
- [ ] Lines of code migrated
- [ ] Test count (before/after)
- [ ] Performance change (%)
- [ ] Bug count during migration

---

## Anti-Patterns (BLOCKING)

| Anti-Pattern | Why It's Wrong |
|--------------|----------------|
| Kept RS "just in case" | Increases maintenance burden |
| Skipped CL removal | Unnecessary complexity |
| No lessons learned | Can't improve next time |
| Incomplete documentation | Knowledge loss |
| Skipped final validation | Quality issues |

---

## Migration Complete Criteria

Mark migration as **COMPLETE** only when:

- [ ] ALL Phase 6 tasks complete
- [ ] ALL exit criteria checked
- [ ] Human review complete
- [ ] Ready for production deployment

---

## Post-Migration

After migration complete:

1. **Monitor**: Watch for behavior regressions
2. **Iterate**: Apply lessons learned to next migration
3. **Document**: Update methodology based on experience
4. **Archive**: Store context/ for future reference

**Congratulations on completing the migration!**
