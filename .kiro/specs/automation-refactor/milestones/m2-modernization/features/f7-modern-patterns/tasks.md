# Tasks: M2.F7 - Modern Rust Patterns

## Overview

Feature F7 systematically identifies and applies modern Rust patterns and idioms throughout the automation codebase. Tasks focus on pattern identification, idiom application, new language feature adoption, and quality verification.

## Exit Criteria

- [ ] Clippy scan completed with all warnings documented and categorized
- [ ] All identified outdated patterns refactored to modern idioms
- [ ] New Rust edition features identified and applied where applicable
- [ ] Clippy warnings reduced by minimum 50% from baseline
- [ ] `cargo build --release` succeeds without warnings
- [ ] `cargo test --all` passes with 100% success rate
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes
- [ ] Modernization report provided with metrics and rationale

## Tasks

- [x] 1. Research and Plan Pattern Modernization

  - Establish baseline metrics and research modern Rust patterns
  - _Requirements: F7-1, F7-2, F7-3_

  - [x] 1.1 Establish Clippy Baseline

    - Run `cargo clippy --all-targets --all-features` and capture baseline warning count
    - Document all warnings with file locations and line numbers
    - Categorize warnings by type (error handling, ownership, iterators, naming, etc.)
    - Create baseline report in `automation/docs/f7-baseline-report.md`
    - _Requirements: F7-1.1, F7-1.2_

  - [x] 1.2 Research Modern Rust Patterns (Online Research)

    - Research online: Rust idioms guide (<https://doc.rust-lang.org/book/>), Clippy lint documentation, Rust API guidelines
    - Study error handling patterns: Result types, ? operator, custom error types (thiserror, anyhow crates)
    - Study ownership patterns: borrowing, references, Cow<T>, move semantics
    - Study iterator patterns: functional composition, lazy evaluation, performance characteristics
    - Study pattern matching: exhaustive matching, guards, destructuring
    - Study type system patterns: newtype pattern, phantom types, trait bounds
    - Document modern equivalents for each pattern category identified
    - Create pattern migration guide with before/after code examples
    - Reference Rust idioms and best practices from workspace steering
    - Store research in `automation/docs/f7-pattern-research.md`
    - _Requirements: F7-1.4_

  - [x] 1.3 Prioritize Pattern Categories

    - Rank pattern categories by frequency and impact
    - Identify high-impact patterns (error handling, ownership, iterators)
    - Create implementation priority list
    - _Requirements: F7-1.2, F7-1.3_

- [ ] 2. Fix Compilation Errors and Refactor Error Handling Patterns

  - Fix compilation errors and apply modern error handling idioms throughout the codebase
  - _Requirements: F7-2, F7-2.1, F7-2.2, F7-2.3_

  - [ ] 2.1 Fix Compilation Errors in dataset_builder Module

    - Fix undefined `verbose` variable in `automation/src/commands/dataset_builder/mod.rs`
    - Verify all compilation errors are resolved
    - Run `cargo check --all-targets` to confirm no errors remain
    - _Requirements: F7-2.2_

  - [ ] 2.2 Replace Manual Error Handling with `?` Operator

    - Identify all `unwrap()` and `expect()` calls in error paths
    - Replace with `?` operator where appropriate
    - Update function signatures to return `Result` types
    - Focus on: `automation/src/commands/`, `automation/src/infrastructure/`
    - _Requirements: F7-2.1_

  - [ ] 2.3 Modernize Result Type Usage

    - Replace manual `match` statements on `Result` with iterator methods
    - Use `map()`, `and_then()`, `or_else()` for Result transformations
    - Apply to: error handling chains, result propagation

    - _Requirements: F7-2.1, F7-2.3_

  - [ ] 2.4 Verify Error Handling Tests Pass
    - Run `cargo test --all` to ensure error handling changes don't break tests

    - Verify all error paths are still covered

    - _Requirements: F7-2.2_

- [ ] 3. Refactor Ownership and Borrowing Patterns
  - Eliminate unnecessary clones and improve reference usage
  - _Requirements: F7-2, F7-2.1, F7-2.3_

  - [ ] 3.1 Eliminate Unnecessary Clone Operations
    - Identify all `clone()` calls in the codebase
    - Replace with references where semantically appropriate
    - Use `Cow<T>` for conditional cloning scenarios

    - Focus on: hot paths, frequently called functions
    - _Requirements: F7-2.1_

  - [ ] 3.2 Optimize Reference Usage
    - Replace owned parameters with references where appropriate

    - Update function signatures to use `&T` instead of `T` where suitable
    - Apply to: utility functions, infrastructure modules
    - _Requirements: F7-2.1, F7-2.3_

  - [ ] 3.3 Verify Ownership Changes Compile

    - Run `cargo check --all-targets` to verify no borrow checker errors

    - Run `cargo test --all` to ensure semantics are preserved

    - _Requirements: F7-2.2, F7-2.3_

- [ ] 4. Refactor Iterator and Loop Patterns

  - Replace manual loops with iterator chains and functional patterns
  - _Requirements: F7-2, F7-2.1, F7-2.3_

  - [ ] 4.1 Convert Manual Loops to Iterator Chains

    - Identify all `for` loops that can be expressed as iterator chains
    - Replace with `map()`, `filter()`, `fold()`, `collect()` patterns
    - Focus on: data transformation, filtering, aggregation

    - Apply to: `automation/src/infrastructure/`, `automation/src/commands/`
    - _Requirements: F7-2.1_

  - [ ] 4.2 Apply Iterator Adapters

    - Use `take()`, `skip()`, `zip()`, `chain()` for complex iterations

    - Replace nested loops with iterator composition
    - _Requirements: F7-2.1, F7-2.3_

  - [ ] 4.3 Verify Iterator Refactoring

    - Run `cargo test --all` to ensure iterator changes preserve semantics
    - Verify performance is not degraded
    - _Requirements: F7-2.2_

- [ ] 5. Refactor Pattern Matching and Type System Usage

  - Improve pattern matching and leverage Rust's type system
  - _Requirements: F7-2, F7-2.1, F7-2.3_

  - [ ] 5.1 Enhance Pattern Matching

    - Replace if-else chains with exhaustive pattern matching
    - Use `match` expressions instead of if-else for enum handling
    - Apply guard patterns where appropriate
    - Focus on: command routing, error handling, state management

    - _Requirements: F7-2.1_

  - [ ] 5.2 Leverage Type System

    - Use newtype pattern for type safety
    - Apply phantom types where appropriate
    - Use trait bounds to express constraints
    - _Requirements: F7-2.1, F7-2.3_

  - [ ] 5.3 Verify Pattern Matching Changes

    - Run `cargo clippy --all-targets --all-features` to verify patterns are idiomatic
    - Run `cargo test --all` to ensure behavior is preserved

    - _Requirements: F7-2.2, F7-2.3_

- [ ] 6. Apply Naming Convention Improvements

- [ ] 6. Apply Naming Convention Improvements

  - Ensure consistent naming conventions across the codebase
  - _Requirements: F7-2, F7-2.1, F7-2.3_

  - [ ] 6.1 Standardize Function and Variable Naming

    - Apply `snake_case` to all functions and variables
    - Apply `PascalCase` to all types and structs
    - Apply `SCREAMING_SNAKE_CASE` to all constants
    - Focus on: public APIs, commonly used functions
    - _Requirements: F7-2.1_

  - [ ] 6.2 Apply Boolean Naming Patterns

    - Prefix boolean variables with `is_`, `has_`, `can_`, `should_`, `will_`
    - Apply to: all boolean fields, function parameters, return values
    - _Requirements: F7-2.1_

  - [ ] 6.3 Verify Naming Convention Compliance

    - Run `cargo clippy --all-targets --all-features` to check naming
    - Verify no clippy warnings for naming conventions
    - _Requirements: F7-2.3_

- [ ] 7. Adopt New Rust Language Features

  - Identify and apply new Rust edition features where applicable
  - _Requirements: F7-3, F7-3.1, F7-3.2, F7-3.3_

  - [ ] 7.1 Identify Applicable New Features (Online Research)

    - Research online: Rust 2021 edition release notes, RFC discussions, blog posts on new features
    - Study const generics: compile-time optimization opportunities, use cases
    - Study async/await improvements: cancellation safety, performance enhancements
    - Study pattern matching enhancements: or-patterns, match ergonomics
    - Study trait improvements: associated type defaults, trait aliases
    - Study module system improvements: visibility modifiers, re-exports
    - Review Rust 2021 edition features available
    - Identify features applicable to automation codebase
    - Document feature adoption rationale
    - Create feature adoption plan in `automation/docs/f7-feature-adoption.md`
    - _Requirements: F7-3.1, F7-3.2_

  - [ ] 7.2 Apply Selected Language Features

    - Apply const generics where beneficial for compile-time optimization
    - Use improved async/await patterns if applicable
    - Apply enhanced pattern matching features
    - Maintain MSRV compatibility
    - _Requirements: F7-3.2, F7-3.3_

  - [ ] 7.3 Verify Feature Compatibility

    - Run `cargo build --release` to verify features compile
    - Run `cargo test --all` to ensure behavior is correct
    - Verify MSRV compatibility is maintained
    - _Requirements: F7-3.3_

- [ ] 8. Verify Code Quality Improvements
  - Measure and verify all modernization improvements
  - _Requirements: F7-4, F7-4.1, F7-4.2, F7-4.3, F7-4.4_

  - [ ] 8.1 Run Final Clippy Scan
    - Run `cargo clippy --all-targets --all-features -- -D warnings`
    - Capture final warning count
    - Compare against baseline to verify 50%+ reduction
    - Document results in `automation/docs/f7-final-report.md`
    - _Requirements: F7-4.1_

  - [ ] 8.2 Verify All Tests Pass
    - Run `cargo test --all` and verify 100% success rate
    - Run `cargo build --release` and verify no warnings
    - Verify no regressions in functionality
    - _Requirements: F7-4.3_

  - [ ] 8.3 Measure Code Quality Metrics
    - Calculate cyclomatic complexity change (should not increase)
    - Assess readability improvements
    - Document metrics in modernization report
    - _Requirements: F7-4.2_

  - [ ] 8.4 Create Modernization Report
    - Document all patterns identified and refactored
    - Include before/after code examples
    - Report metrics: warning reduction, test success, quality improvements
    - Include feature adoption rationale
    - Store in `automation/docs/f7-modernization-report.md`
    - _Requirements: F7-4.1, F7-4.2, F7-4.3, F7-4.4_

- [ ] 9. Checkpoint - Verify All Tests Pass
  - Ensure all tests pass, ask the user if questions arise.

## Validation Commands

After feature completion, run:

```bash
cargo build --release
cargo test --all
cargo clippy --all-targets --all-features -- -D warnings
```
