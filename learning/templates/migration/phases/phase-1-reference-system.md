# Phase 1: Reference System (RS) Creation

**Phase:** 1 of 6  
**Prerequisites:** Phase 0 complete (all context files exist)  
**Estimated Effort:** 3-5 days (small), 1-2 weeks (medium), 2-4 weeks (large)  
**Next Phase:** Phase 2 (Target Standards Declaration)

---

## Objectives

Create a **faithful behavioral clone** of the source system in the target language:

1. **Finalize dependency inventory** from Phase 0
2. **Match target dependencies** to source dependencies
3. **Mechanically translate** source code to target (1:1, broken builds OK initially)
4. **Compile/run to green** (build succeeds, runs without crashes)
5. **Create characterization tests** to capture golden behavior

**Exit Criteria:** RS compiles, runs, and all characterization tests pass.

---

## Tasks

### Task 1.1: Dependency Inventory Finalization
**Owner:** Tech Lead  
**Effort:** 2-4 hours

- [ ] Review `context/01_dependency_inventory.md` from Phase 0
- [ ] Verify all runtime dependencies identified
- [ ] Verify all development dependencies identified
- [ ] Add any missing implicit dependencies discovered during RS setup
- [ ] Mark inventory as "finalized" in `01_dependency_inventory.md`

**Completion Check:**
- [ ] No "TBD" entries remain
- [ ] All dependencies have versions specified
- [ ] Infrastructure requirements documented

---

### Task 1.2: Target-Language Dependency Matching
**Owner:** Tech Lead + Developer  
**Effort:** 4-8 hours

- [ ] For each source dependency, identify target equivalent using `02_dependency_gaps.md`
- [ ] Install target dependencies:
  - [ ] Add to `Cargo.toml` / `package.json` / `requirements.txt` (etc.)
  - [ ] Verify installation succeeds
  - [ ] Document version constraints
- [ ] For P0 gaps (critical missing dependencies):
  - [ ] Implement minimal stub/shim to unblock RS compilation
  - [ ] Document stub location in `02_dependency_gaps.md`
  - [ ] Add TODO for proper implementation in Phase 5
- [ ] Update `02_dependency_gaps.md`:
  - [ ] Mark resolved gaps as "Resolved"
  - [ ] Mark stubbed gaps as "Stubbed (P5 implementation required)"

**Completion Check:**
- [ ] All P0 gaps resolved or stubbed
- [ ] Target project builds with dependencies installed
- [ ] Dependency resolution documented

---

### Task 1.3: Mechanical Translation (1:1, Broken Builds OK)
**Owner:** Developer(s)  
**Effort:** 2-5 days (small), 1-2 weeks (medium), 2-3 weeks (large)

**Approach:** Translate source code **line-by-line** without optimization or restructuring.

- [ ] Create `system/reference_system/` directory
- [ ] Translate source files to target language:
  - [ ] Preserve function names (convert to target naming convention if required)
  - [ ] Preserve control flow (if/else, loops, etc.)
  - [ ] Preserve data structures (use closest target equivalent)
  - [ ] Preserve comments and TODOs
- [ ] **DO NOT:**
  - ❌ Refactor code
  - ❌ Apply target language idioms
  - ❌ Optimize for performance
  - ❌ Change behavior
- [ ] Accept broken builds initially (type errors, missing functions are OK)
- [ ] Document translation decisions in comments:
  ```rust
  // TRANSLATION NOTE: Python's `dict.get(key, default)` → Rust `map.get(key).unwrap_or(default)`
  ```

**Completion Check:**
- [ ] All source files have corresponding target files
- [ ] File structure mirrors source code organization
- [ ] Translation notes document non-obvious conversions

---

### Task 1.4: Compile/Run to Green
**Owner:** Developer(s)  
**Effort:** 1-3 days

**Goal:** Get RS to compile and run without crashing.

- [ ] Fix compilation errors:
  - [ ] Resolve type mismatches
  - [ ] Implement missing functions (stubs OK)
  - [ ] Add required imports
- [ ] Fix runtime errors:
  - [ ] Handle null/undefined/None cases
  - [ ] Fix off-by-one errors in loops
  - [ ] Correct file path separators (Windows vs Unix)
- [ ] Verify RS runs:
  - [ ] Run with sample input
  - [ ] Verify output is produced (correctness checked in next task)
  - [ ] No panics/crashes/exceptions
- [ ] Update `04_reference_status.md`:
  - [ ] Mark "Compiles: ✓"
  - [ ] Mark "Runs: ✓"

**Completion Check:**
- [ ] `cargo build` / `npm run build` / `python setup.py` succeeds
- [ ] RS executes with test input
- [ ] No runtime crashes

---

### Task 1.5: Characterization Tests (Golden Behavior)
**Owner:** Developer(s) + QA  
**Effort:** 2-5 days

**Goal:** Capture RS behavior as **golden masters** for future verification.

- [ ] Identify test scenarios:
  - [ ] Happy path (normal inputs, expected outputs)
  - [ ] Edge cases (empty inputs, boundary values)
  - [ ] Error cases (invalid inputs, missing resources)
- [ ] Create characterization tests:
  - [ ] Input: Provide known input to RS
  - [ ] Output: Capture actual output (stdout, files, API responses)
  - [ ] Side effects: Capture state changes (file modifications, DB writes)
- [ ] Store golden masters:
  - [ ] Save outputs to `tests/golden/` directory
  - [ ] Include timestamps, checksums for verification
- [ ] Write test assertions:
  ```rust
  #[test]
  fn test_process_file_golden() {
      let input = "tests/fixtures/input.txt";
      let output = reference_system::process_file(input);
      let golden = fs::read_to_string("tests/golden/process_file_output.txt").unwrap();
      assert_eq!(output, golden);
  }
  ```
- [ ] Run tests against RS:
  - [ ] All tests pass (capture current behavior as correct)
- [ ] Document behavioral contracts in `03_behavioral_contracts.md`:
  - [ ] Function signatures
  - [ ] Input/output examples
  - [ ] Error cases
  - [ ] Test references

**Completion Check:**
- [ ] ≥80% of public API covered by characterization tests
- [ ] All edge cases documented
- [ ] Tests pass consistently (no flaky tests)
- [ ] `03_behavioral_contracts.md` complete

---

### Task 1.6: Verification & Sign-Off
**Owner:** Migration Lead  
**Effort:** 1-2 hours

- [ ] Run full test suite:
  ```bash
  cargo test --all
  # OR
  npm test
  # OR
  pytest
  ```
- [ ] Verify `04_reference_status.md` shows:
  - [ ] Compiles: ✓
  - [ ] Runs: ✓
  - [ ] Tests Pass: ✓
  - [ ] Contracts Documented: ✓
- [ ] Review with team:
  - [ ] RS faithfully represents source behavior
  - [ ] No intentional behavior changes made
  - [ ] All P0 dependency gaps resolved
- [ ] Mark Phase 1 complete in `phases/README.md`

**Completion Check:**
- [ ] All tasks complete
- [ ] Team sign-off obtained
- [ ] Ready to define standards (Phase 2)

---

## Exit Criteria (Phase 1 Complete)

- [ ] **RS compiles** without errors
- [ ] **RS runs** and produces output
- [ ] **Characterization tests exist** for ≥80% of public API
- [ ] **All characterization tests pass**
- [ ] **Behavioral contracts documented** in `03_behavioral_contracts.md`
- [ ] **Reference status** updated to "Verified" in `04_reference_status.md`
- [ ] **P0 dependency gaps** resolved or stubbed

**Gate Keeper:** Migration Lead + Tech Lead must approve.

---

## AI Agent Rules (Phase 1)

### Allowed Actions
✅ Read source code  
✅ Create/modify RS code in `system/reference_system/`  
✅ Create characterization tests  
✅ Update context files (03, 04)  
✅ Install dependencies  

### Prohibited Actions
❌ Apply target standards (defer to Phase 4)  
❌ Refactor RS code  
❌ Optimize for performance  
❌ Change behavior intentionally  
❌ Create conformance layer (defer to Phase 3)  

### Agent Prompt Template
```markdown
You are assisting with Phase 1 of a migration: Reference System Creation.

Your task: {{task_description}}

Context:
- Source language: {{source_language}}
- Target language: {{target_language}}
- Source code location: {{source_repository}}
- Target RS location: system/reference_system/

Rules:
1. Translate source code mechanically (1:1)
2. Preserve behavior exactly
3. Broken builds initially OK, fix in Task 1.4
4. Document translation decisions in comments
5. Create characterization tests for all public APIs

Output:
- Translated code in system/reference_system/
- Characterization tests in tests/
- Updated context/03_behavioral_contracts.md
```

---

## Common Pitfalls

1. **Over-engineering RS:** Applying target idioms too early → breaks 1:1 mapping
2. **Skipping characterization tests:** No safety net for Phase 5 migrations
3. **Ignoring P0 gaps:** Blocks compilation, delays Phase 1 exit
4. **Flaky tests:** Golden masters change between runs → unreliable verification
5. **Incomplete contracts:** Missing edge cases discovered too late in Phase 5

---

## Validation Checklist

```bash
# Verify RS compiles
cd system/reference_system
cargo build --release && echo "✓ Compiles" || echo "✗ Build failed"

# Verify RS runs
cargo run -- --version && echo "✓ Runs" || echo "✗ Execution failed"

# Verify tests pass
cargo test --all && echo "✓ Tests pass" || echo "✗ Tests failed"

# Verify contracts documented
grep -q "Function Signature" context/03_behavioral_contracts.md && echo "✓ Contracts exist" || echo "✗ No contracts"
```

---

## Rollback Procedure

If Phase 1 cannot be completed:

1. **Identify blocker:**
   - Unresolved P0 dependency gap?
   - Source code unavailable?
   - Characterization tests fail consistently?
2. **Escalate to Phase 0:**
   - Update `02_dependency_gaps.md` with new gaps
   - Revise scope in `00_identity.md`
3. **Pause migration:** Do NOT proceed to Phase 2 until RS is verified

---

## Success Metrics

- **Compilation success rate:** 100% (no errors)
- **Test coverage:** ≥80% of public API
- **Test pass rate:** 100% (all golden masters match)
- **Contract completeness:** All public functions documented

---

## References

- **Parent Guide:** `learning/templates/migration/phases/README.md`
- **Context Files:** `learning/templates/migration/context/`
- **Characterization Testing:** `learning/best-practices/testing/characterization-tests.md`
- **Next Phase:** `phase-2-target-standards.md`
