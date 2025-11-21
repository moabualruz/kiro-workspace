# Design: Milestone 2 - Code Modernization

## Overview

Milestone 2 applies idiomatic Rust patterns and modernizes code style while preserving all behavior.

## Architecture

### Error Handling Modernization

- Replace custom error types with thiserror for libraries
- Use anyhow for applications
- Apply `.context()` for error propagation
- Remove `unwrap()` and `expect()` from production code

### Trait-Based Design

- Replace OOP patterns with trait composition
- Use trait objects vs generics appropriately
- Implement blanket implementations where suitable
- Update tests to use trait-based mocking

### Rust 2021 Idioms

- Remove obsolete `extern crate` patterns
- Remove unnecessary lifetimes
- Apply iterator patterns instead of manual loops
- Minimize unnecessary `pub` exposure

## Components

1. **Error Handling System** - thiserror/anyhow integration
2. **Trait-Based Abstractions** - Polymorphism without inheritance
3. **Modern Imports** - Rust 2021 edition patterns
4. **Code Quality** - Clippy compliance and formatting

## Exit Criteria

- [ ] `cargo clippy -- -D warnings` returns exit code 0
- [ ] `cargo fmt --check` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] Summary of modernization decisions provided
- [ ] No behavior changes verified

## Related Context Files

- [best-practices/rust/error-handling.md](../../../../best-practices/rust/error-handling.md)
- [architecture-patterns/rust/trait-based-polymorphism.md](../../../../architecture-patterns/rust/trait-based-polymorphism.md)
- [rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md)
