# Design: Milestone 2 - Code Modernization

## Overview

Milestone 2 applies idiomatic Rust patterns and modernizes code style while preserving all behavior. The modernization focuses on three key areas: error handling using industry-standard libraries (thiserror/anyhow), trait-based design patterns for better flexibility, and Rust 2021 edition idioms for cleaner code.

**Design Philosophy**: Leverage Rust's type system and ownership model to achieve better compile-time safety and runtime performance while maintaining backward compatibility.

## Architecture

### Error Handling Modernization

**Approach**: Transition from custom error implementations to thiserror/anyhow ecosystem.

- **Libraries**: Use `thiserror` derive macro for custom error types with minimal boilerplate
- **Applications**: Use `anyhow::Result<T>` for flexible error handling with context
- **Error Propagation**: Apply `.context()` to attach contextual information at each layer
- **Elimination**: Remove all `unwrap()` and `expect()` calls from production code
- **Testing**: Verify error handling with property-based tests for error conditions

**Benefits**:
- Reduced boilerplate compared to manual `Error` trait implementations
- Better error context for debugging
- Alignment with Rust ecosystem best practices
- Improved error messages for end users

### Trait-Based Design

**Approach**: Replace OOP inheritance patterns with Rust's trait composition model.

- **Trait Composition**: Build functionality by combining multiple traits rather than inheritance hierarchies
- **Trait Objects**: Use `dyn Trait` for runtime polymorphism when needed; prefer generics for compile-time polymorphism
- **Blanket Implementations**: Implement traits for generic types to reduce code duplication
- **Test Doubles**: Use trait-based mocking for testing dependencies
- **Flexibility**: Enable easier testing and future extensions without modifying existing code

**Benefits**:
- More idiomatic Rust code
- Better compile-time safety through generics
- Improved runtime performance with monomorphization
- Easier to test with trait-based mocking

### Rust 2021 Idioms

**Approach**: Modernize code to follow Rust 2021 edition conventions.

- **Module System**: Remove obsolete `extern crate` statements (not needed in Rust 2021)
- **Lifetimes**: Remove unnecessary lifetime annotations where Rust's lifetime elision rules apply
- **Iteration**: Replace manual index-based loops with iterator patterns (`.iter()`, `.map()`, `.filter()`, etc.)
- **Visibility**: Minimize unnecessary `pub` exposure following the principle of least privilege
- **Syntax**: Adopt modern Rust syntax and conventions

**Benefits**:
- Cleaner, more readable code
- Reduced boilerplate
- Better compiler optimizations with iterator patterns
- Alignment with modern Rust conventions

## Components and Interfaces

### 1. Error Handling System

**Responsibility**: Provide consistent, idiomatic error handling across the codebase.

**Key Changes**:
- Replace custom error types with `thiserror` derive macros
- Use `anyhow::Result<T>` in application code
- Apply `.context()` for error propagation
- Remove all `unwrap()` and `expect()` calls

**Integration Points**:
- All modules that currently define custom error types
- All functions that currently use `unwrap()` or `expect()`
- Error handling in CLI, core, and infrastructure modules

### 2. Trait-Based Abstractions

**Responsibility**: Provide flexible, testable abstractions using trait composition.

**Key Changes**:
- Identify OOP-like patterns and refactor to traits
- Use trait objects where runtime polymorphism is needed
- Implement blanket implementations for generic types
- Update tests to use trait-based mocking

**Integration Points**:
- Core abstractions (generators, validators, processors)
- Infrastructure layer (repositories, adapters)
- Test infrastructure (mocks, test doubles)

### 3. Modern Imports and Syntax

**Responsibility**: Ensure code follows Rust 2021 edition conventions.

**Key Changes**:
- Remove `extern crate` declarations
- Remove unnecessary lifetime annotations
- Replace manual loops with iterator patterns
- Minimize public visibility

**Integration Points**:
- All module declarations
- All function signatures
- All loop constructs
- All visibility modifiers

## Data Models

### Error Types

**Before** (Custom implementation):
```rust
pub enum CustomError {
    IoError(io::Error),
    ParseError(String),
}

impl std::error::Error for CustomError { ... }
impl Display for CustomError { ... }
```

**After** (thiserror):
```rust
#[derive(thiserror::Error, Debug)]
pub enum CustomError {
    #[error("IO error: {0}")]
    IoError(#[from] io::Error),
    #[error("Parse error: {0}")]
    ParseError(String),
}
```

### Trait-Based Abstractions

**Before** (OOP-like):
```rust
pub struct ConcreteProcessor { ... }
impl ConcreteProcessor {
    pub fn process(&self) { ... }
}
```

**After** (Trait-based):
```rust
pub trait Processor {
    fn process(&self) -> Result<()>;
}

pub struct ConcreteProcessor { ... }
impl Processor for ConcreteProcessor {
    fn process(&self) -> Result<()> { ... }
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Error Context Preservation

*For any* error that occurs during processing, when `.context()` is applied, the resulting error SHALL contain both the original error and the contextual information.

**Validates: Requirements M2-1**

### Property 2: Trait Composition Flexibility

*For any* component that implements a trait, the component SHALL be usable wherever that trait is required, enabling polymorphic behavior without inheritance.

**Validates: Requirements M2-2**

### Property 3: Idiomatic Code Equivalence

*For any* code refactored to use Rust 2021 idioms, the refactored code SHALL produce identical behavior to the original code while being more concise and readable.

**Validates: Requirements M2-3**

### Property 4: No Unwrap in Production

*For any* production code path, there SHALL be no `unwrap()` or `expect()` calls; all error cases SHALL be handled explicitly.

**Validates: Requirements M2-1**

## Error Handling

### Error Propagation Strategy

- Use `Result<T, E>` for all fallible operations
- Apply `.context()` to add contextual information at each layer
- Never silently swallow errors; always propagate or handle explicitly
- Provide clear error messages for end users

### Error Recovery

- Implement retry logic for transient errors (network, temporary resource unavailability)
- Provide fallback mechanisms where appropriate
- Log errors with full context for debugging
- Distinguish between recoverable and unrecoverable errors

## Testing Strategy

### Unit Testing

- Test error handling paths with custom error types
- Verify error context is preserved through propagation
- Test trait implementations with concrete types
- Verify iterator patterns produce correct results

### Property-Based Testing

- **Property 1**: Error context preservation (M2-1)
- **Property 2**: Trait composition flexibility (M2-2)
- **Property 3**: Idiomatic code equivalence (M2-3)
- **Property 4**: No unwrap in production (M2-1)

### Integration Testing

- Verify error handling across module boundaries
- Test trait-based abstractions with multiple implementations
- Verify Rust 2021 idioms work correctly in context

## Implementation Sequence

The modernization should follow this sequence to minimize conflicts and ensure stability:

1. **Error Handling Modernization** (Phase 1)
   - Replace custom error types with thiserror
   - Update error propagation to use anyhow and `.context()`
   - Remove all unwrap/expect calls
   - Validate with clippy

2. **Trait-Based Design** (Phase 2)
   - Identify and refactor OOP-like patterns to traits
   - Update tests to use trait-based mocking
   - Validate with cargo test

3. **Rust 2021 Idioms** (Phase 3)
   - Remove extern crate statements
   - Remove unnecessary lifetime annotations
   - Replace manual loops with iterators
   - Minimize public visibility
   - Validate with cargo fmt and clippy

## Exit Criteria

- [ ] `cargo clippy -- -D warnings` returns exit code 0
- [ ] `cargo fmt --check` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] All property-based tests pass (100+ iterations each)
- [ ] Summary of modernization decisions provided
- [ ] No behavior changes verified through integration tests

## Related Context Files

- [style-guides/rust.md](../../../../learning/style-guides/rust.md) - Rust naming conventions and style guidelines
- [knowledge-base/rust/](../../../../learning/knowledge-base/rust/) - Rust language patterns and best practices
- [.kiro/steering/rust-code-quality.md](../../../../.kiro/steering/rust-code-quality.md) - Rust code quality standards
