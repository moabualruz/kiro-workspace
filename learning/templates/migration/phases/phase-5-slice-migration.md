# Phase 5: Incremental Migration (Slice-Based)

**Phase:** 5 - Slice Migration  
**Gate:** All slices migrated, RS code deleted, TS owns behavior  
**Prerequisites:** Phase 4 complete (alignment verified)

---

## Objectives

- Migrate vertical slices from RS to native TS implementation
- Validate behavioral equivalence per slice
- Progressively delete RS code
- Transfer ownership to TS

---

## Key Concepts

### What is a Slice?

A **vertical slice** is:
- **One entry point** (API endpoint, command, event handler)
- **Complete behavior path** (start → processing → result)
- **All dependencies** for that behavior path

```
Example Slice: UserLogin
├── Entry: POST /api/auth/login
├── Path: validate_input → check_credentials → generate_token → return_response
└── Dependencies: UserRepository, TokenService, PasswordHasher
```

### Dual Implementation Pattern

During migration, both paths exist simultaneously:

```
┌─────────────────┐
│  TS Interface   │ ← Entry point (unchanged)
└────────┬────────┘
         │
    ┌────┴────┐
    │ Router  │ ← Feature flag or config
    └────┬────┘
         │
   ┌─────┴─────┐
   │           │
   ▼           ▼
┌──────┐   ┌──────┐
│ OLD  │   │ NEW  │
│Path │   │ Path │
│      │   │      │
│ TS→  │   │ TS→  │
│ CL→  │   │ Native│
│ RS   │   │ TS   │
└──────┘   └──────┘
```

---

## Slice Planning

### Slice Inventory

| Slice ID | Name | Entry Point | Priority | Dependencies | Est. Effort |
|----------|------|-------------|----------|--------------|-------------|
| {{slice_id_1}} | {{name}} | {{entry_point}} | {{1-5}} | {{deps}} | {{hours}} |
| {{slice_id_2}} | {{name}} | {{entry_point}} | {{1-5}} | {{deps}} | {{hours}} |
<!-- Add all slices -->

### Prioritization Criteria

1. **Low Risk First:** Start with simple, isolated slices
2. **High Value:** Prioritize frequently used paths
3. **Dependency Order:** Migrate dependencies before dependents
4. **Team Familiarity:** Start where team has expertise

### Slice Order

```
Recommended order:
1. {{slice_1}} - Simplest, isolated
2. {{slice_2}} - Builds on slice_1
3. {{slice_3}} - Critical path
...
N. {{slice_n}} - Most complex, last
```

---

## Per-Slice Workflow

### Step 5.1: Select Slice

```
SLICE: {{slice_name}}
SLICE_ID: {{slice_id}}

Entry Point: {{file}}:{{function}}
Behavior Path:
  {{step_1}} → {{step_2}} → {{step_3}} → {{result}}

RS Implementation:
- {{rs_file_1}}
- {{rs_file_2}}

CL Adapter:
- {{cl_adapter}}

TS Interface:
- {{ts_interface}}
```

### Step 5.2: Implement Native TS

Create TS implementation following target standards:

- [ ] Create implementation files in `target_system/`
- [ ] Follow patterns from `05_target_standards.md`
- [ ] Implement all behavior paths
- [ ] Handle all error cases
- [ ] Add logging/observability

**Files Created:**
```
target_system/
├── application/{{slice}}/
│   ├── {{slice}}_handler.{{ext}}
│   └── {{slice}}_service.{{ext}}
└── domain/{{slice}}/
    └── {{slice}}_logic.{{ext}}
```

### Step 5.3: Create Differential Tests

Tests that compare OLD path vs NEW path:

```{{language}}
// Differential Test Template
test("{{slice}} - outputs match", async () => {
  const input = {{test_input}};
  
  // Old path (TS → CL → RS)
  const oldResult = await oldPath.execute(input);
  
  // New path (native TS)
  const newResult = await newPath.execute(input);
  
  // Must be identical
  expect(newResult).toEqual(oldResult);
});

// Test all scenarios:
// - Happy path
// - Error cases
// - Edge cases
// - Boundary conditions
```

**Test Coverage:**
- [ ] Happy path scenarios
- [ ] All error conditions
- [ ] Edge cases documented in `03_behavioral_contracts.md`
- [ ] Performance comparison

### Step 5.4: Run Differential Validation

Execute all differential tests:

```bash
# Run differential tests
{{test_command}} tests/migration/{{slice}}_diff_test.*

# Expected: 100% pass rate
# If any failures: DO NOT proceed to Step 5.5
```

**Validation Checklist:**
- [ ] All outputs identical
- [ ] All errors identical
- [ ] All side effects identical
- [ ] Performance within acceptable range (±{{tolerance}}%)

### Step 5.5: Ownership Flip

Route traffic to new TS implementation:

```{{language}}
// Update routing configuration
const sliceConfig = {
  "{{slice_id}}": {
    implementation: "ts_native", // Changed from "rs_via_cl"
    fallback: "rs_via_cl",       // Keep fallback temporarily
    rollbackEnabled: true
  }
};
```

**Flip Checklist:**
- [ ] Routing updated
- [ ] Monitoring in place
- [ ] Rollback procedure tested
- [ ] Team notified

### Step 5.6: Delete RS Code

Only after ownership flip is stable:

```bash
# Delete RS code for this slice
rm reference_system/{{rs_file_1}}
rm reference_system/{{rs_file_2}}

# Update reference status
# Edit context/04_reference_status.md
```

**Deletion Checklist:**
- [ ] Ownership flip stable ({{monitoring_period}})
- [ ] No rollbacks triggered
- [ ] RS files deleted
- [ ] CL adapter marked for removal (Phase 6)
- [ ] `04_reference_status.md` updated

---

## Slice Tracking Table

| Slice | Status | Native TS | Diff Tests | Routed | RS Deleted | Notes |
|-------|--------|-----------|------------|--------|------------|-------|
| {{slice_1}} | {{status}} | [ ] | [ ] | [ ] | [ ] | {{notes}} |
| {{slice_2}} | {{status}} | [ ] | [ ] | [ ] | [ ] | {{notes}} |
<!-- Track all slices -->

**Status Values:** `pending` | `in_progress` | `testing` | `routed` | `complete`

---

## Rollback Procedures

### Per-Slice Rollback

If issues detected after ownership flip:

1. **Immediate:** Switch routing back to RS path
2. **Investigate:** Review logs, compare outputs
3. **Fix:** Update TS implementation
4. **Re-test:** Run differential tests
5. **Re-flip:** Only after 100% pass

```{{language}}
// Emergency rollback
sliceConfig["{{slice_id}}"].implementation = "rs_via_cl";
sliceConfig["{{slice_id}}"].rollbackEnabled = false; // Prevent auto-flip
```

### Full Migration Rollback

If multiple slices failing:

1. **Pause:** Stop all slice migrations
2. **Assess:** Identify root cause
3. **Decide:** Fix forward or revert to Phase 4
4. **Document:** Record issues in context files

---

## Exit Criteria

### Per-Slice Exit

- [ ] Native TS implementation exists and compiles
- [ ] Differential tests pass 100%
- [ ] Traffic routed to TS implementation
- [ ] Stable for {{monitoring_period}}
- [ ] RS code for slice deleted
- [ ] Slice marked complete in tracking table

### Phase 5 Complete (All Slices)

- [ ] All slices in tracking table marked `complete`
- [ ] RS directory empty or contains only shared utilities
- [ ] All differential tests pass
- [ ] No active rollbacks
- [ ] `04_reference_status.md` shows RS decommissioned

---

## AI Agent Rules (Phase 5)

**MAY:**
- Create native TS implementations
- Create differential tests
- Edit TS and CL code
- Delete RS code for completed slices
- Update routing configuration
- Update context files

**MAY NOT:**
- Work on multiple slices simultaneously
- Skip differential validation
- Delete RS code before validation
- Modify slices not in current task scope

**One Slice Per Task:** Each AI task handles exactly ONE slice through the complete workflow.

---

## Anti-Patterns

| Anti-Pattern | Impact | Prevention |
|--------------|--------|------------|
| Multiple slices per task | Scope creep, lost context | One slice rule |
| Skip differential tests | Silent behavior changes | Mandatory validation |
| Delete before validate | No rollback possible | Strict ordering |
| Ignore performance | Degraded user experience | Performance in diff tests |
| Partial slice migration | Broken behavior paths | Complete path per slice |

---

## Next Phase Trigger

Proceed to Phase 6 when:
- [ ] ALL slices marked complete
- [ ] RS directory empty/minimal
- [ ] All tests pass against TS only
- [ ] No pending rollbacks
