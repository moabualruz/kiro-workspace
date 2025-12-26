# Slice Migration Task Template (Phase 5)

Use this template for each vertical slice migration.

---

## SLICE TASK PROMPT

### Slice Identity
```
PHASE: 5 - Incremental Migration
SLICE: {{slice_name}}
SLICE_ID: {{unique_identifier}}
```

### Slice Definition
```
ENTRY POINT: {{file}}:{{function_or_endpoint}}
BEHAVIOR PATH:
  {{step_1}} → {{step_2}} → {{step_3}} → {{result}}

DEPENDENCIES:
- {{dependency_1}}
- {{dependency_2}}
```

### Current State
```
RS IMPLEMENTATION:
- Entry: reference_system/{{rs_entry_path}}
- Files: {{rs_file_1}}, {{rs_file_2}}

CL ADAPTER:
- Adapter: conformance_layer/{{cl_adapter_path}}

TS INTERFACE:
- Interface: target_system/{{ts_interface_path}}
```

### Task
```
TASK: Implement native TS logic for slice {{slice_name}}

STEPS:
1. Create TS implementation files
2. Implement logic following target standards
3. Wire TS implementation to existing interface
4. Create differential tests (compare TS vs RS via CL)
5. Run differential validation
6. If passing, update routing to use TS
7. Delete RS code for this slice

EXPECTED OUTCOME:
- Native TS implementation: target_system/{{ts_impl_path}}
- Differential tests: tests/migration/{{slice_name}}_diff_test.*
- RS slice code deleted
```

### Dual Implementation Pattern
```
// During migration, both paths exist:

// Old path (through CL to RS):
TS_interface → CL_adapter → RS_implementation

// New path (native TS):
TS_interface → TS_implementation (NEW)

// Differential test compares:
assert(old_path_result == new_path_result)
```

### Verification
```
DIFFERENTIAL VALIDATION:
- [ ] Same inputs produce same outputs
- [ ] Same errors for same error conditions
- [ ] Same side effects (logged, events emitted)
- [ ] Performance within acceptable range

BEFORE DELETING RS CODE:
- [ ] Differential tests pass 100%
- [ ] Routing updated to TS implementation
- [ ] Fallback mechanism tested (if applicable)

AFTER COMPLETION:
- [ ] RS code for slice deleted
- [ ] Slice marked complete in tracking table
- [ ] context/04_reference_status.md updated
```

---

## EXAMPLE: UserAuthentication Slice

```
PHASE: 5 - Incremental Migration
SLICE: UserAuthentication
SLICE_ID: auth-001

ENTRY POINT: api/auth/login
BEHAVIOR PATH:
  receive_credentials → validate_format → check_database → 
  generate_token → return_response

DEPENDENCIES:
- UserRepository
- TokenService
- PasswordHasher

RS IMPLEMENTATION:
- Entry: reference_system/src/auth/login_handler.rs
- Files: login_handler.rs, auth_service.rs, token_generator.rs

CL ADAPTER:
- Adapter: conformance_layer/adapters/auth_adapter.rs

TS INTERFACE:
- Interface: target_system/ports/auth_port.rs

TASK: Implement native TS login logic

MAY EDIT:
- target_system/application/auth/*
- target_system/domain/user/*
- tests/migration/auth_*

MAY DELETE (after validation):
- reference_system/src/auth/login_handler.rs
- reference_system/src/auth/auth_service.rs

MAY NOT EDIT:
- Other slices in reference_system/
- conformance_layer/ (keep for other slices)

DIFFERENTIAL TEST:
For inputs: [valid_creds, invalid_password, unknown_user, expired_account]
Compare: RS_result vs TS_result for each
All must match.
```

---

## Slice Tracking Table

Maintain this table in `context/04_reference_status.md`:

```markdown
## Phase 5: Slice Migration Tracking

| Slice ID | Name | Entry Point | Status | TS Impl | Diff Tests | RS Deleted | Completed Date |
|----------|------|-------------|--------|---------|------------|------------|----------------|
| auth-001 | UserAuthentication | api/auth/login | ✅ Complete | ✅ | ✅ Pass | ✅ | 2025-01-15 |
| auth-002 | UserRegistration | api/auth/register | 🟡 In Progress | ✅ | ⏳ Running | ❌ | - |
| user-001 | UserProfile | api/users/:id | ⏸️ Blocked | ❌ | ❌ | ❌ | - |
| ... | ... | ... | ... | ... | ... | ... | ... |

**Legend:**
- ✅ Complete
- 🟡 In Progress
- ⏸️ Blocked
- ❌ Not Started
- ⏳ Running
```

---

## Differential Test Pattern (Example)

```rust
// tests/migration/auth_differential_test.rs

use target_system::ports::AuthPort;
use conformance_layer::adapters::AuthAdapter;

#[test]
fn test_login_differential_valid_credentials() {
    let input = LoginRequest {
        username: "alice",
        password: "secret123",
    };

    // Old path: TS → CL → RS
    let rs_result = AuthAdapter::new().login(input.clone());

    // New path: TS native
    let ts_result = NativeAuthService::new().login(input.clone());

    // Must produce identical results
    assert_eq!(rs_result.token, ts_result.token);
    assert_eq!(rs_result.user_id, ts_result.user_id);
    assert_eq!(rs_result.expires_at, ts_result.expires_at);
}

#[test]
fn test_login_differential_invalid_password() {
    let input = LoginRequest {
        username: "alice",
        password: "wrong",
    };

    let rs_result = AuthAdapter::new().login(input.clone());
    let ts_result = NativeAuthService::new().login(input.clone());

    // Both must return same error
    assert!(rs_result.is_err());
    assert!(ts_result.is_err());
    assert_eq!(rs_result.unwrap_err().kind(), ts_result.unwrap_err().kind());
}
```

---

## Slice Dependency Resolution

If slice depends on another slice not yet migrated:

### Option 1: Migrate Dependencies First
```
Slice B depends on Slice A
→ Migrate Slice A first
→ Then migrate Slice B
```

### Option 2: Use CL for Dependencies
```
Slice B (native TS) calls Slice A (still in RS)
→ Slice B calls CL adapter for Slice A
→ After Slice A migrated, update Slice B to call native TS
```

### Option 3: Defer Slice
```
Slice B has complex dependencies on many slices
→ Defer Slice B to later in Phase 5
→ Migrate simpler slices first
```

---

## Rollback Procedure (Failed Slice)

If differential tests fail:

1. **DO NOT DELETE RS CODE**
2. **DO NOT UPDATE ROUTING**
3. **Investigate failures:**
   - Compare outputs in detail
   - Check for missed edge cases
   - Review behavioral contracts
4. **Fix TS implementation**
5. **Re-run differential tests**
6. **Only proceed if 100% pass**

**Golden Rule:** A single differential test failure = DO NOT PROCEED.

---

## Slice Completion Criteria

Mark slice complete ONLY when:

- [x] Native TS implementation exists
- [x] TS implementation follows target standards
- [x] All differential tests pass (100% match)
- [x] Routing updated to TS
- [x] RS code for slice deleted
- [x] Slice tracking table updated
- [x] No regressions in other slices

---

## Common Slice Anti-Patterns

❌ **Migrating multiple slices in one task**
→ One slice per task, always

❌ **Deleting RS code before differential tests pass**
→ Tests must pass BEFORE deletion

❌ **Skipping differential tests ("it looks right")**
→ No exceptions, tests are mandatory

❌ **Assuming TS behavior matches RS**
→ Verify with tests, do not assume

❌ **Modifying RS during slice migration**
→ RS is frozen, modifications forbidden

---

## Slice Size Guidelines

| Slice Size | LOC | Functions | Recommended? |
|------------|-----|-----------|--------------|
| Too Small | < 50 | 1-2 | ❌ Too granular, overhead > value |
| Ideal | 50-500 | 3-10 | ✅ Good balance |
| Large | 500-1500 | 10-30 | ⚠️ Acceptable if cohesive |
| Too Large | > 1500 | 30+ | ❌ Split into smaller slices |

**Cohesion > Size:** A slice should represent ONE complete behavior path, even if large.

---

## References

- **Task Template:** `prompts/task-template.md`
- **Control Model:** `prompts/agent-control-model.md`
- **Phase Guide:** `phases/README.md`
- **Context Files:** `context/README.md`
