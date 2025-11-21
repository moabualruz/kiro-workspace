# Tasks: Milestone 2 - Code Modernization

## Overview

Milestone 2 tasks for modernizing code to idiomatic Rust patterns.

## Exit Criteria

- [ ] `cargo clippy -- -D warnings` returns exit code 0
- [ ] `cargo fmt --check` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] Summary of modernization decisions provided

## Tasks

### 2.1: Modernize Error Handling (10 hours)

- [ ] **Adheres to**: [best-practices/rust/error-handling.md](../../../../best-practices/rust/error-handling.md)
- [ ] Replace custom error types with thiserror
- [ ] Apply `.context()` for error propagation
- [ ] Remove `unwrap()` and `expect()` from production code
- [ ] Update error handling tests

### 2.2: Apply Trait-Based Design (10 hours)

- [ ] **Adheres to**: [architecture-patterns/rust/trait-based-polymorphism.md](../../../../architecture-patterns/rust/trait-based-polymorphism.md)
- [ ] Replace OOP patterns with trait composition
- [ ] Apply trait objects vs generics appropriately
- [ ] Update tests to use trait-based mocking

### 2.3: Modernize Rust Idioms (10 hours)

- [ ] **Adheres to**: [rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)
- [ ] Remove obsolete `extern crate` patterns
- [ ] Remove unnecessary lifetimes
- [ ] Apply iterator patterns instead of manual loops
- [ ] Minimize unnecessary `pub` exposure

### 2.4: Address Code Quality Issues (10 hours)

- [ ] **Adheres to**: [style-guides/rust.md](../../../../style-guides/rust.md)
- [ ] Run `cargo clippy` and address all warnings
- [ ] Apply consistent naming conventions
- [ ] Ensure proper documentation comments
- [ ] Apply formatting with `cargo fmt`

## Validation Commands

After milestone completion, run:

```bash
cargo clippy -- -D warnings
cargo fmt --check
cargo test --all
```
