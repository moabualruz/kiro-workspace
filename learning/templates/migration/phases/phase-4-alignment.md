# Phase 4: Alignment Without Movement

**Phase:** 4 of 6  
**Prerequisites:** Phase 3 complete (CL exists, TS → CL → RS wired)  
**Estimated Effort:** 1 week (small), 1-2 weeks (medium), 2-3 weeks (large)  
**Next Phase:** Phase 5 (Incremental Migration - Slice-Based)

---

## Objectives

Ensure **TS runs end-to-end** using RS through CL, with full standards compliance:

1. **Verify TS compiles** with zero warnings (standards enforced)
2. **Verify behavior routes** through CL to RS (no direct calls)
3. **Run characterization tests** against TS entry points
4. **Verify test results** match RS exactly
5. **Document intentional differences** (if any)

**Key Principle:** **NO FILES HAVE MOVED YET** — TS is a standards-compliant facade over RS.

**Exit Criteria:** TS builds, all tests pass via TS → CL → RS, no code migrated yet.

---

## Tasks

### Task 4.1: Verify TS Compiles with Standards
**Owner:** Developer(s)  
**Effort:** 1-2 days

- [ ] Run linter/formatter on TS code:
  ```bash
  cargo fmt --check   # Rust
  cargo clippy -- -D warnings
  # OR
  npm run lint        # TypeScript
  prettier --check .
  ```
- [ ] Fix all warnings:
  - [ ] Unused imports
  - [ ] Unreachable code
  - [ ] Type mismatches
- [ ] Verify TS follows `05_target_standards.md`:
  - [ ] Naming conventions (snake_case, PascalCase, etc.)
  - [ ] Error handling (Result types, exception handling)
  - [ ] Logging at boundaries
  - [ ] Doc comments on public APIs
- [ ] Run build:
  ```bash
  cargo build --release   # Rust
  npm run build           # TypeScript
  ```
- [ ] **Zero warnings required** to pass this task

**Completion Check:**
- [ ] Linter reports 0 issues
- [ ] Formatter reports 0 changes needed
- [ ] Build succeeds with 0 warnings
- [ ] Standards checklist verified

---

### Task 4.2: Verify Behavior Routes Through CL to RS
**Owner:** Developer(s) + QA  
**Effort:** 1-2 days

**Goal:** Prove that TS → CL → RS dependency flow is correct.

- [ ] Add tracing/logging at each layer:
  ```rust
  // TS layer
  pub fn get_user(&self, id: UserId) -> Result<User, DomainError> {
      log::info!("TS: get_user called with id={:?}", id);
      self.user_repo.find_user(id)
  }
  
  // CL adapter
  fn find_user(&self, id: UserId) -> Result<User, DomainError> {
      log::info!("CL: find_user delegating to RS with id={:?}", id);
      let rs_user = rs_user_repo::find_user(id.into())?;
      log::info!("CL: RS returned user, converting to TS");
      Ok(User::from(rs_user))
  }
  
  // RS layer
  pub fn find_user(id: RSUserId) -> Result<RSUser, RSError> {
      log::info!("RS: find_user called with id={:?}", id);
      // RS implementation
  }
  ```

- [ ] Run TS with verbose logging:
  ```bash
  RUST_LOG=debug cargo run   # Rust
  DEBUG=* npm start          # Node.js
  ```

- [ ] Verify log output shows: `TS → CL → RS → CL → TS`
- [ ] Verify NO direct TS → RS calls in logs
- [ ] Document call flow in `docs/architecture.md`

**Completion Check:**
- [ ] Logs show correct call flow
- [ ] No direct TS → RS calls observed
- [ ] Call flow diagram created

---

### Task 4.3: Run Characterization Tests Against TS Entry Points
**Owner:** QA + Developer(s)  
**Effort:** 2-4 days

**Goal:** Verify TS behaves identically to RS.

- [ ] Adapt characterization tests from Phase 1 to call TS:
  ```rust
  // OLD (Phase 1): Test RS directly
  #[test]
  fn test_rs_process_file() {
      let output = reference_system::process_file("input.txt");
      assert_eq!(output, "expected_output");
  }
  
  // NEW (Phase 4): Test TS (which uses RS via CL)
  #[test]
  fn test_ts_process_file() {
      let app = App::new(/* inject CL adapters */);
      let output = app.process_file("input.txt");
      assert_eq!(output, "expected_output");
  }
  ```

- [ ] Run all characterization tests against TS:
  ```bash
  cargo test --package target_system
  ```

- [ ] Compare outputs:
  - [ ] Stdout matches RS golden masters
  - [ ] File outputs match RS
  - [ ] Side effects match RS (DB writes, API calls)
  - [ ] Error messages match RS (or are more informative per TS standards)

- [ ] Document test results in `04_reference_status.md`:
  ```markdown
  ## Phase 4 Verification
  
  - TS Characterization Tests: 142/142 passed
  - Test Coverage: 87% of RS public API
  - Behavioral Differences: None (or list intentional differences)
  ```

**Completion Check:**
- [ ] All characterization tests pass via TS
- [ ] Outputs match RS golden masters
- [ ] Test results documented

---

### Task 4.4: Verify Test Results Match RS Exactly
**Owner:** QA + Tech Lead  
**Effort:** 1-2 days

**Goal:** Differential analysis between RS and TS outputs.

- [ ] Run differential tests (same input to both RS and TS):
  ```rust
  #[test]
  fn test_differential_process_file() {
      let input = "tests/fixtures/input.txt";
      
      // Run RS
      let rs_output = reference_system::process_file(input);
      
      // Run TS (via CL)
      let app = App::new(/* CL adapters */);
      let ts_output = app.process_file(input);
      
      // Compare
      assert_eq!(rs_output, ts_output, "Outputs must match exactly");
  }
  ```

- [ ] Compare:
  - [ ] Output values (stdout, return values)
  - [ ] Error messages (exact match or TS more informative?)
  - [ ] Performance (TS should be similar, not 10x slower)
  - [ ] Side effects (file writes, DB records)

- [ ] Document any differences:
  - **Intentional:** TS improves error messages (document in `04_reference_status.md`)
  - **Unintentional:** Bug in adapter (fix in CL)

**Completion Check:**
- [ ] Differential tests pass (or intentional differences documented)
- [ ] No unintentional behavior changes
- [ ] Performance within acceptable range (±20% of RS)

---

### Task 4.5: Document Intentional Differences
**Owner:** Tech Lead  
**Effort:** 2-4 hours

**Goal:** Explicitly list any behavior changes from RS to TS.

- [ ] Create section in `04_reference_status.md`:
  ```markdown
  ## Intentional Behavioral Differences (TS vs RS)
  
  | Feature | RS Behavior | TS Behavior | Rationale |
  |---------|-------------|-------------|-----------|
  | Error messages | Generic "Error occurred" | Specific "User not found: ID 123" | Improved debugging |
  | Logging | Logs to stdout | Logs to structured JSON | Observability standards |
  ```

- [ ] For each difference:
  - [ ] Document rationale (why TS differs)
  - [ ] Verify stakeholders approve change
  - [ ] Update tests to expect TS behavior (not RS)

- [ ] If NO intentional differences:
  - [ ] Document: "TS behavior is 100% identical to RS"

**Completion Check:**
- [ ] All differences documented
- [ ] Rationale provided for each
- [ ] Stakeholders approve changes

---

### Task 4.6: Final Verification & Sign-Off
**Owner:** Migration Lead  
**Effort:** 1-2 hours

- [ ] Run full test suite:
  ```bash
  cargo test --all
  npm test
  ```

- [ ] Verify all Phase 4 criteria met:
  - [ ] TS compiles with 0 warnings
  - [ ] All characterization tests pass via TS
  - [ ] Standards compliance verified
  - [ ] No code moved from RS to TS yet

- [ ] Review with team:
  - [ ] TS ready for slice migration (Phase 5)?
  - [ ] Any blockers or concerns?

- [ ] Obtain sign-off:
  - [ ] Tech Lead approval
  - [ ] Architect approval

- [ ] Mark Phase 4 complete in `phases/README.md`

**Completion Check:**
- [ ] All tasks complete
- [ ] Team sign-off obtained
- [ ] Ready to begin slice migration (Phase 5)

---

## Exit Criteria (Phase 4 Complete)

- [ ] **TS builds** with zero warnings
- [ ] **All characterization tests pass** when run via TS entry points
- [ ] **Standards compliance verified** (linting, formatting, type checking)
- [ ] **CRITICAL: No code has moved** from RS to TS yet
- [ ] **TS exists purely as a standards-compliant facade** over RS via CL
- [ ] **Dependency graph correct:** TS → CL → RS (verified)

**Gate Keeper:** Migration Lead + Tech Lead must approve before Phase 5.

---

## AI Agent Rules (Phase 4)

### Allowed Actions
✅ Edit Target System (TS) code  
✅ Edit Conformance Layer (CL) code  
✅ Run tests and verify outputs  
✅ Update `04_reference_status.md`  
✅ Add logging/tracing for debugging  

### Prohibited Actions
❌ Move code from RS to TS (Phase 5 only)  
❌ Modify RS code (RS is frozen)  
❌ Bypass CL (TS must go through CL)  
❌ Skip tests to "save time"  

### Agent Prompt Template
```markdown
You are assisting with Phase 4 of a migration: Alignment Without Movement.

Your task: {{task_description}}

Context:
- TS location: system/target_system/
- CL location: system/conformance_layer/
- RS location: system/reference_system/ (FROZEN, do not modify)
- Standards: context/05_target_standards.md

Rules:
1. Verify TS builds with 0 warnings
2. Verify all tests pass via TS → CL → RS
3. Do NOT move code from RS to TS
4. Do NOT modify RS
5. Document any intentional differences in 04_reference_status.md

Output:
- Test results (all pass)
- Updated 04_reference_status.md
- Verified dependency flow (TS → CL → RS)
```

---

## Common Pitfalls

1. **Moving code too early:** Breaks safety net, Phase 5 impossible to verify
2. **Skipping differential tests:** Silent behavior drift
3. **Ignoring performance:** TS 10x slower than RS → unacceptable
4. **Not documenting differences:** Confusion in Phase 5
5. **Allowing warnings:** Technical debt accumulates

---

## Validation Checklist

```bash
# Verify TS builds with 0 warnings
cargo build --release 2>&1 | grep -i warning && echo "✗ Warnings found" || echo "✓ No warnings"

# Verify tests pass
cargo test --all && echo "✓ All tests pass" || echo "✗ Tests failed"

# Verify no direct TS → RS imports
! grep -r "use.*reference_system" system/target_system/ && echo "✓ No direct RS imports" || echo "✗ Direct RS imports found"

# Verify standards compliance
cargo fmt --check && cargo clippy -- -D warnings && echo "✓ Standards compliant" || echo "✗ Standards violations"
```

---

## Rollback Procedure

If Phase 4 cannot be completed:

1. **Identify blocker:**
   - Tests fail via TS but pass via RS?
   - Adapter bugs in CL?
   - Standards too strict?
2. **Rollback to Phase 3:**
   - Fix adapter bugs in CL
   - Revise TS standards if needed
3. **Pause migration:** Do NOT proceed to Phase 5 until all tests green

---

## Success Metrics

- **Build status:** 0 errors, 0 warnings
- **Test pass rate:** 100% (all characterization tests pass via TS)
- **Standards compliance:** 100% (linting, formatting)
- **Behavioral alignment:** 100% (or documented intentional differences)

---

## References

- **Parent Guide:** `learning/templates/migration/phases/README.md`
- **Context Files:** `context/04_reference_status.md`, `context/05_target_standards.md`
- **Characterization Testing:** `learning/best-practices/testing/characterization-tests.md`
- **Next Phase:** `phase-5-slice-migration.md`
