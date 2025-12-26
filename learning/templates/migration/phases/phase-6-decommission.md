# Phase 6: Reference System Decommission

**Phase:** 6 - Decommission  
**Gate:** RS removed, CL minimized, TS owns everything, migration complete  
**Prerequisites:** Phase 5 complete (all slices migrated)

---

## Objectives

- Remove Reference System completely
- Clean up Conformance Layer
- Consolidate test suites
- Update all documentation
- Archive migration artifacts
- Capture lessons learned

---

## Prerequisites Verification

Before starting Phase 6, verify Phase 5 completion:

- [ ] All slices in tracking table marked `complete`
- [ ] RS directory empty or near-empty
- [ ] All traffic routes to TS implementations
- [ ] No active rollbacks in past {{stability_period}}
- [ ] All differential tests passing

---

## Tasks

### 6.1 Reference System Cleanup

#### Inventory Remaining RS Code

```bash
# List remaining RS files
find reference_system/ -type f -name "*.{{ext}}"

# Should return empty or only shared utilities
```

| Remaining File | Reason | Action |
|----------------|--------|--------|
| {{file_1}} | {{reason}} | {{delete/move/keep}} |
| {{file_2}} | {{reason}} | {{delete/move/keep}} |

#### Delete or Archive RS

**Option A: Delete (Recommended)**
```bash
# Verify no dependencies
grep -r "reference_system" target_system/ conformance_layer/
# Should return empty

# Delete
rm -rf reference_system/

# Remove from build config
# Edit {{build_config_file}}
```

**Option B: Archive (If historical reference needed)**
```bash
# Create archive
tar -czf archive/reference_system_{{date}}.tar.gz reference_system/

# Delete original
rm -rf reference_system/
```

**Checklist:**
- [ ] No remaining dependencies on RS
- [ ] RS deleted or archived
- [ ] Build config updated
- [ ] CI/CD pipeline updated

### 6.2 Conformance Layer Cleanup

#### Evaluate CL Retention

| CL Component | Purpose | Decision | Rationale |
|--------------|---------|----------|-----------|
| {{adapter_1}} | RS wrapper | Delete | No longer needed |
| {{adapter_2}} | Third-party integration | Keep | Still needed for external API |
| {{mapper_1}} | Type translation | Evaluate | May be useful for TS |

#### Delete Obsolete CL Code

```bash
# Remove RS-specific adapters
rm conformance_layer/adapters/{{rs_adapter_1}}.{{ext}}
rm conformance_layer/adapters/{{rs_adapter_2}}.{{ext}}

# Keep external integration adapters if needed
# conformance_layer/adapters/{{external_adapter}}.{{ext}} → KEEP
```

#### Migrate Useful CL Code

If any CL code is useful long-term, migrate to TS:

```bash
# Move to appropriate TS location
mv conformance_layer/{{useful_component}} target_system/infrastructure/{{component}}

# Update imports
# Update tests
```

**Checklist:**
- [ ] All RS adapters deleted
- [ ] Useful adapters migrated to TS
- [ ] External integration adapters documented
- [ ] CL directory minimal or deleted

### 6.3 Test Suite Consolidation

#### Remove Differential Tests

Differential tests are no longer needed (no dual paths):

```bash
# Archive differential tests
mv tests/migration/diff_* archive/tests/

# Or delete if not needed for reference
rm -rf tests/migration/diff_*
```

#### Consolidate to Standard Tests

Ensure standard tests cover all behavior:

| Slice | Diff Test | Standard Test | Coverage |
|-------|-----------|---------------|----------|
| {{slice_1}} | ✓ Archived | ✓ Created | {{%}} |
| {{slice_2}} | ✓ Archived | ✓ Created | {{%}} |

**Checklist:**
- [ ] Differential tests archived/deleted
- [ ] Standard unit tests exist for all slices
- [ ] Integration tests cover all entry points
- [ ] End-to-end tests verify critical paths
- [ ] Test coverage meets target ({{target_coverage}}%)

### 6.4 Documentation Update

#### Remove RS References

Search and update all documentation:

```bash
# Find RS references
grep -r "reference_system\|RS\|Reference System" docs/ README.md

# Update each reference
```

**Files to Update:**
- [ ] README.md
- [ ] Architecture documentation
- [ ] API documentation
- [ ] Developer guides
- [ ] Runbooks

#### Update Architecture Diagrams

```
Before (Phase 4):
┌────┐   ┌────┐   ┌────┐
│ TS │ → │ CL │ → │ RS │
└────┘   └────┘   └────┘

After (Phase 6):
┌────────────────┐
│      TS        │
│ (owns all)     │
└────────────────┘
```

### 6.5 Context File Archival

#### Update Context Files

Mark migration complete in all context files:

**00_identity.md:**
```markdown
## Migration Status
- Status: COMPLETE
- Completion Date: {{date}}
- Final Owner: Target System
```

**04_reference_status.md:**
```markdown
## Reference System Status
- Status: DECOMMISSIONED
- Decommission Date: {{date}}
- Archive Location: {{archive_path}} (if archived)
- Archive Location: N/A - Deleted (if deleted)
```

#### Archive Context Directory

```bash
# Create migration archive
mkdir -p archive/migrations/{{project_name}}_{{date}}/
cp -r context/ archive/migrations/{{project_name}}_{{date}}/

# Optionally remove from active project
# rm -rf context/  # Only if no longer needed
```

### 6.6 Lessons Learned

Document what worked and what didn't:

#### What Went Well

| Phase | Success | Reusable Pattern |
|-------|---------|------------------|
| {{phase}} | {{success}} | {{pattern}} |

#### Challenges Encountered

| Phase | Challenge | Resolution | Prevention |
|-------|-----------|------------|------------|
| {{phase}} | {{challenge}} | {{resolution}} | {{prevention}} |

#### Recommendations for Future Migrations

1. {{recommendation_1}}
2. {{recommendation_2}}
3. {{recommendation_3}}

#### Time Analysis

| Phase | Estimated | Actual | Variance | Notes |
|-------|-----------|--------|----------|-------|
| Phase 0 | {{est}} | {{actual}} | {{var}} | {{notes}} |
| Phase 1 | {{est}} | {{actual}} | {{var}} | {{notes}} |
| Phase 2 | {{est}} | {{actual}} | {{var}} | {{notes}} |
| Phase 3 | {{est}} | {{actual}} | {{var}} | {{notes}} |
| Phase 4 | {{est}} | {{actual}} | {{var}} | {{notes}} |
| Phase 5 | {{est}} | {{actual}} | {{var}} | {{notes}} |
| Phase 6 | {{est}} | {{actual}} | {{var}} | {{notes}} |
| **Total** | {{total_est}} | {{total_actual}} | {{total_var}} | |

---

## Exit Criteria

### Phase 6 Complete

- [ ] `reference_system/` directory deleted or archived
- [ ] `conformance_layer/` minimal (only external integrations, if any)
- [ ] All tests pass against TS only
- [ ] Documentation updated (no RS references)
- [ ] Context files marked complete
- [ ] Lessons learned documented
- [ ] Archive created (if applicable)

### Migration Complete

**Final Verification:**

- [ ] TS owns all behavior
- [ ] No RS dependencies remain
- [ ] No CL workarounds remain
- [ ] All tests pass
- [ ] Performance meets requirements
- [ ] Documentation is current
- [ ] Team trained on new system

---

## Final Checklist

```
MIGRATION COMPLETE CHECKLIST

[ ] Phase 0: Context files created
[ ] Phase 1: RS created and tested
[ ] Phase 2: Standards defined
[ ] Phase 3: CL implemented
[ ] Phase 4: Alignment verified
[ ] Phase 5: All slices migrated
[ ] Phase 6: RS decommissioned

[ ] No behavior regressions
[ ] All tests pass
[ ] Documentation current
[ ] Team sign-off obtained

Signed: _______________________
Date:   _______________________
```

---

## AI Agent Rules (Phase 6)

**MAY:**
- Delete RS directory
- Delete/simplify CL code
- Archive migration artifacts
- Update all documentation
- Update context files
- Create lessons learned document

**MAY NOT:**
- Add new features
- Skip final validation
- Delete tests without replacement
- Leave documentation outdated

---

## Post-Migration

### Monitoring Period

For {{post_migration_period}} after completion:

- [ ] Monitor error rates
- [ ] Monitor performance metrics
- [ ] Monitor user feedback
- [ ] Keep rollback capability (full RS restore from archive)

### Rollback (Emergency Only)

If critical issues discovered post-migration:

1. Restore RS from archive
2. Restore CL adapters
3. Route traffic back to RS path
4. Investigate and fix TS
5. Re-migrate affected slices

```bash
# Emergency restore
tar -xzf archive/reference_system_{{date}}.tar.gz
# Restore routing
# Contact on-call team
```

---

## Celebration! 🎉

Migration complete. The Target System now owns all behavior.

**Next Steps:**
1. Remove migration tooling
2. Update team documentation
3. Share lessons learned
4. Archive this playbook for future reference
