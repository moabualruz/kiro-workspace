# Tasks: Milestone 2 - Code Modernization

## Overview

Milestone 2 modernizes the codebase to follow idiomatic Rust patterns. This milestone consolidates work from three features:

- **F5**: Rust Edition Update (COMPLETED - already on 2021 edition)
- **F6**: Dependency Updates (COMPLETED - all components implemented and tested)
- **F7**: Modern Rust Patterns (IN PROGRESS - 146 Clippy warnings remaining)

Tasks focus on completing the pattern modernization and achieving the 50% reduction in Clippy warnings (target: ≤81 warnings from baseline of 163).

## Exit Criteria

- [ ] `cargo clippy -- -D warnings` returns exit code 0
- [ ] `cargo fmt --check` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] All property-based tests pass (100+ iterations each)
- [ ] Clippy warnings reduced by minimum 50% from baseline (target: ≤81 warnings)
- [ ] Summary of modernization decisions provided
- [ ] No behavior changes verified through integration tests

## Current Status

**Completed Features**:

- ✅ F5: Rust Edition Update - Project already on 2021 edition
- ✅ F6: Dependency Updates - All components implemented and tested
- ✅ F7: Modern Patterns (Tasks 1-12) - Pattern research, error handling, ownership, iterators, pattern matching, strings, numeric operations, language features completed

**In Progress**:

- 🔄 F7: Task 13 - Final Checkpoint (146 Clippy warnings remaining, target: ≤81)

## Tasks

- [x] 1. Complete F7 Pattern Modernization - Address Remaining Clippy Warnings

  - [-] **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [x] 1.1 Run comprehensive Clippy scan to identify all remaining warnings

    - Execute `cargo clippy --all-targets --all-features 2>&1 | tee clippy-full-scan.log`
    - Categorize warnings by type (unused imports, naming, patterns, etc.)
    - Document count by category
    - Current baseline: 163 warnings, Target: ≤81 warnings (50% reduction)
    - _Requirements: M2-1, M2-3_

  - [x] 1.2 Fix unused imports across all modules

    - Scan all source files for unused imports
    - Remove or comment out unused imports
    - Focus on: `src/cli/mod.rs`, `src/core/mod.rs`, `src/infrastructure/*/mod.rs`

    - Estimated: ~50+ warnings
    - _Requirements: M2-1_
-

- [x] 1.3 Fix enum naming patterns

  - Identify enums with redundant postfixes/prefixes
  - Remove postfixes like `Error`, `Case`, `Conflict` where appropriate

  - Fix acronym casing: `Csv`, `Json`, `Pdf` instead of `CSV`, `JSON`, `PDF`
  - Focus on: `src/infrastructure/governance/`, `src/infrastructure/standards/`, `src/infrastructure/workflow/`
  - Estimated: ~15+ warnings


  --_Requirements: M2-3_


- [x] 1.4 Fix remaining pattern-based warnings


  - Fix `unnecessary_map_or` - Use `is_some_and()` instead of `map_or(false, ...)`
  - Fix `manual_contains` - Use `.contains()` instead of `.iter().any()`
  - Fix `len_zero` - Use `!is_empty()` instead of `len() > 0`
  - Fix `manual_range_contains` - Use `.contains()` for range checks
  - Fix `clone_on_copy` - Remove `.clone()` on Copy types
  - Fix `needless_borrows_for_generic_args` - Remove unnecessary borrows
  - Fix `vec_init_then_push` - Use `vec![]` macro directly
  - Fix `useless_vec` - Use array literals instead of `vec![]`

  - Fix `collapsible_else_if` - Collapse nested if-else blocks
  - Fix `empty_line_after_doc_comments` - Remove empty lines after doc comments

  - Fix `test_attr_in_doctest` - Remove `#[test]` from doc comments

  - Fix `doc_lazy_continuation` - Fix doc comment indentation
  - Estimated: ~80+ warnings
  - _Requirements: M2-1, M2-3_




- [ ] 1.5 Verify all fixes compile without errors

  - Run `cargo check --all-targets` after each category of fixes

  - Ensure no new compilation errors introduced
  - _Requirements: M2-1_




- [x] 2. Verify Code Quality and Run Final Checks

  - [x] **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [ ] 2.1 Run final Clippy scan and verify 50% reduction achieved

    - Execute `cargo clippy --all-targets --all-features -- -D warnings`
    - Capture final warning count

    - Verify count is ≤81 (50% reduction from baseline of 163)
    - Document results in `automation/docs/f7-final-report.md`
    - _Requirements: M2-1, M2-3_
  - [x] 2.2 Apply code formatting

    - Run `cargo fmt` to ensure consistent formatting
    - Verify `cargo fmt --check` passes
    - _Requirements: M2-1, M2-3_
  - [x] 2.3 Run full test suite




    - Execute `cargo test --all` and verify 100% success rate

    - Ensure no test failures or regressions from refactoring
    - Document test results


    - _Requirements: M2-1, M2-2, M2-3_

  - [ ] 2.4 Verify build succeeds without warnings

    - Run `cargo build --release` and verify no warnings
    - Confirm compilation succeeds without errors
    - _Requirements: M2-1, M2-3_

- [x] 3. Create Final Modernization Report






  - [ ] **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)
  - [x] 3.1 Document all patterns identified and refactored


    - Summarize patterns from F7 baseline report
    - Include before/after code examples for key patterns
    - Document rationale for each refactoring
    - _Requirements: M2-1, M2-2, M2-3_

  - [x] 3.2 Report metrics and improvements

    - Warning reduction: baseline (163) → final count (target: ≤81)
    - Percentage reduction achieved
    - Test success rate (100%)
    - Build status (no warnings)
    - _Requirements: M2-1, M2-3_

  - [x] 3.3 Document feature completion status

    - F5 (Rust Edition Update): COMPLETED
    - F6 (Dependency Updates): COMPLETED
    - F7 (Modern Patterns): COMPLETED
    - All exit criteria met
    - _Requirements: M2-1, M2-2, M2-3_

  - [x] 3.4 Create final report document

    - Store in `automation/docs/f7-modernization-report.md`
    - Include summary of all modernization work
    - Include metrics and validation results

    - _Requirements: M2-1, M2-2, M2-3_

- [-] 4. Checkpoint - Verify All Tests Pass




  - [ ] Ensure all tests pass, ask the user if questions arise.

## Validation Commands

After milestone completion, run:

```bash
cargo clippy -- -D warnings
cargo fmt --check
cargo test --all
```

All commands must return exit code 0.
