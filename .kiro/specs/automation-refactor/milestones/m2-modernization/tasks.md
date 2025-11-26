# Tasks: Milestone 2 - Code Modernization

## Overview

Milestone 2 modernizes the codebase to follow idiomatic Rust patterns. This milestone consolidates work from three features:

- **F5**: Rust Edition Update (COMPLETED - already on 2021 edition)
- **F6**: Dependency Updates (COMPLETED - all components implemented and tested)
- **F7**: Modern Rust Patterns (IN PROGRESS - Compilation errors blocking, ~163 Clippy warnings to address)

Tasks focus on fixing compilation errors, then systematically applying idiomatic Rust patterns to achieve the 50% reduction in Clippy warnings (target: ≤81 warnings from baseline of 163).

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
- ✅ F7: Modern Patterns (Research & Documentation) - 20+ patterns identified and documented

**In Progress**:

- 🔄 F7: Implementation Phase - Fix compilation errors, then apply patterns systematically

## Tasks

- [x] 1. Fix Compilation Errors (BLOCKING)
  - **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [x] 1.1 Fix char_indices_as_byte_indices error in validator.rs
    - File: `src/infrastructure/standards/validator.rs:75`
    - Issue: Using `chars().enumerate()` with byte indexing (char position ≠ byte index)
    - Fix: Replace `chars().enumerate()` with `char_indices()`
    - Verify: `cargo check` succeeds
    - _Requirements: M2-1, M2-3_

  - [ ] 1.2 Fix invalid_regex error in validator_factory.rs
    - File: `src/infrastructure/standards/validator_factory.rs:324`
    - Issue: Regex uses unsupported look-ahead assertion `(?!...)`
    - Fix: Rewrite regex without look-ahead or use alternative validation logic
    - Verify: `cargo check` succeeds
    - _Requirements: M2-1, M2-3_

  - [ ] 1.3 Verify compilation succeeds
    - Run `cargo check --all-targets`
    - Ensure no compilation errors remain
    - Document any warnings found
    - _Requirements: M2-1_

- [ ] 2. Apply High-Priority Patterns (Error Handling & Ownership)
  - **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [ ] 2.1 Apply error handling patterns (M2-1)
    - Replace `unwrap()` and `expect()` with `?` operator where appropriate
    - Use `.context()` for error propagation in application code
    - Verify error types use `thiserror` derive macro
    - Estimated warnings addressed: ~8
    - _Requirements: M2-1_

  - [ ] 2.2 Apply ownership and cloning patterns (M2-1)
    - Replace `.map(|x| x.clone())` with `.cloned()`
    - Remove `.clone()` on Copy types
    - Use `&Path` instead of `&PathBuf` in function signatures
    - Estimated warnings addressed: ~23
    - _Requirements: M2-1_

  - [x] 2.3 Apply iterator patterns (M2-3)
    - Replace manual range loops with iterator chains
    - Use `.into_values()` instead of `.into_iter().map(|(_, v)| v)`
    - Use `next_back()` instead of `last()` where appropriate
    - Estimated warnings addressed: ~17
    - _Requirements: M2-3_

  - [ ] 2.4 Verify high-priority patterns compile
    - Run `cargo check --all-targets`
    - Run `cargo clippy --all-targets --all-features` and document warning count
    - Ensure no new compilation errors introduced
    - _Requirements: M2-1, M2-3_

- [ ] 3. Apply Medium-Priority Patterns (Collections & Strings)
  - **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [x] 3.1 Apply collection operation patterns (M2-3)
    - Use `.or_default()` instead of `.or_insert_with(Vec::new)` or `.or_insert_with(HashMap::new)`
    - Use `.contains()` instead of `.iter().any()`
    - Use `!is_empty()` instead of `len() > 0`
    - Estimated warnings addressed: ~28
    - _Requirements: M2-3_

  - [x] 3.2 Apply string operation patterns (M2-3)
    - Use `.push('\n')` instead of `.push_str("\n")` for single characters
    - Use `strip_prefix()` instead of manual slicing
    - Estimated warnings addressed: ~18
    - _Requirements: M2-3_

  - [ ] 3.3 Apply pattern matching patterns (M2-2)
    - Use `is_some_and()` instead of `map_or(false, ...)`
    - Collapse nested if blocks with `&&` operator
    - Estimated warnings addressed: ~11
    - _Requirements: M2-2_

  - [ ] 3.4 Verify medium-priority patterns compile
    - Run `cargo check --all-targets`
    - Run `cargo clippy --all-targets --all-features` and document warning count
    - Ensure no new compilation errors introduced
    - _Requirements: M2-1, M2-2, M2-3_

- [ ] 4. Apply Low-Priority Patterns (Defaults, Types, Numerics)
  - **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [ ] 4.1 Apply Default trait patterns (M2-2)
    - Implement `Default` trait for types with `new()` methods
    - Use `.unwrap_or_default()` where appropriate
    - Estimated warnings addressed: ~13
    - _Requirements: M2-2_

  - [ ] 4.2 Apply type system patterns (M2-2)
    - Create type aliases for complex types
    - Use array literals instead of `vec![]` for static data
    - Remove unnecessary borrows in generic arguments
    - Estimated warnings addressed: ~20
    - _Requirements: M2-2_

  - [ ] 4.3 Apply numeric operation patterns (M2-3)
    - Use `.div_ceil()` instead of manual ceiling division
    - Use `.clamp()` instead of `.max().min()`
    - Estimated warnings addressed: ~4
    - _Requirements: M2-3_

  - [ ] 4.4 Verify low-priority patterns compile
    - Run `cargo check --all-targets`
    - Run `cargo clippy --all-targets --all-features` and document warning count
    - Ensure no new compilation errors introduced
    - _Requirements: M2-1, M2-2, M2-3_

- [ ] 5. Verify Code Quality and Run Final Checks
  - **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [x] 5.1 Run final Clippy scan and verify 50% reduction achieved

    - Execute `cargo clippy --all-targets --all-features -- -D warnings`
    - Capture final warning count
    - Verify count is ≤81 (50% reduction from baseline of 163)
    - Document results in `automation/docs/f7-final-report.md`
    - _Requirements: M2-1, M2-3_



  - [ ] 5.2 Apply code formatting
    - Run `cargo fmt` to ensure consistent formatting
    - Verify `cargo fmt --check` passes


    - _Requirements: M2-1, M2-3_

  - [ ] 5.3 Run full test suite
    - Execute `cargo test --all` and verify 100% success rate

    - Ensure no test failures or regressions from refactoring
    - Document test results
    - _Requirements: M2-1, M2-2, M2-3_

  - [ ] 5.4 Verify build succeeds without warnings
    - Run `cargo build --release` and verify no warnings
    - Confirm compilation succeeds without errors
    - _Requirements: M2-1, M2-3_

- [ ] 6. Create Final Modernization Report
  - **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md), [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)

  - [ ] 6.1 Document all patterns applied
    - Summarize patterns from F7 baseline report
    - Include before/after code examples for key patterns
    - Document rationale for each refactoring
    - _Requirements: M2-1, M2-2, M2-3_

  - [ ] 6.2 Report metrics and improvements
    - Warning reduction: baseline (163) → final count (target: ≤81)
    - Percentage reduction achieved
    - Test success rate (100%)
    - Build status (no warnings)
    - _Requirements: M2-1, M2-3_

  - [ ] 6.3 Document feature completion status
    - F5 (Rust Edition Update): COMPLETED
    - F6 (Dependency Updates): COMPLETED
    - F7 (Modern Patterns): COMPLETED
    - All exit criteria met
    - _Requirements: M2-1, M2-2, M2-3_

  - [ ] 6.4 Update final report document
    - Update `automation/docs/f7-modernization-report.md` with completion status
    - Include summary of all modernization work
    - Include metrics and validation results
    - _Requirements: M2-1, M2-2, M2-3_

- [ ] 7. Checkpoint - Verify All Tests Pass
  - [ ] 7.1 Ensure all tests pass, ask the user if questions arise.

## Validation Commands

After milestone completion, run:

```bash
cargo clippy -- -D warnings
cargo fmt --check
cargo test --all
```

All commands must return exit code 0.
