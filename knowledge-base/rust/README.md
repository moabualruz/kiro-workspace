# Rust Technical Knowledge Base

This knowledge base provides deep technical explanations of Rust concepts, going beyond best practices to explain the theoretical foundations and advanced patterns. Use this resource when you need to understand the "why" and "how" behind Rust's design decisions.

## Overview

The knowledge base is organized into specialized domains, each providing comprehensive coverage of advanced Rust topics:

- **Traits**: Trait system, trait objects, blanket implementations, and advanced trait patterns
- **Generics**: Generic programming, monomorphization, specialization, and constraints
- **Pattern Matching**: Pattern syntax, guards, exhaustiveness checking, and destructuring
- **Async Rust**: Futures, executors, async runtimes, and concurrency primitives
- **Memory Model**: Ownership system, borrowing rules, lifetimes, and drop semantics
- **OOP vs Traits**: Comparison of OOP patterns with Rust idioms
- **Inheritance Patterns**: Trait composition replacing inheritance hierarchies
- **Macros**: Declarative and procedural macros, derive macros, and macro patterns
- **Unsafe Rust**: Unsafe code, FFI, safety contracts, and when to use unsafe
- **CLI-Specific**: CLI-focused Rust patterns and architectures

## Quick Navigation

### Trait System
- [Trait System Fundamentals](./traits/trait-system.md) - Core trait concepts and mechanics
- [Trait Objects](./traits/trait-objects.md) - Dynamic dispatch with `dyn Trait`
- [Blanket Implementations](./traits/blanket-implementations.md) - Generic trait implementations
- [Advanced Trait Patterns](./traits/advanced-trait-patterns.md) - GATs, specialization, and more

### Generic Programming
- [Generic Programming](./generics/generic-programming.md) - Generic types and functions
- [Monomorphization](./generics/monomorphization.md) - Compile-time specialization
- [Specialization](./generics/specialization.md) - Specialized implementations
- [Generic Constraints](./generics/generic-constraints.md) - Trait bounds and where clauses

### Pattern Matching
- [Pattern Syntax](./pattern-matching/pattern-syntax.md) - All pattern types and syntax
- [Guards and Conditions](./pattern-matching/guards-and-conditions.md) - Match guards and conditions
- [Exhaustiveness Checking](./pattern-matching/exhaustiveness-checking.md) - Compiler exhaustiveness verification

### Async Rust
- [Futures and Async](./async-rust/futures-and-async.md) - Futures, async/await, and pinning
- [Executors and Runtimes](./async-rust/executors-and-runtimes.md) - Tokio and other runtimes
- [Async Patterns](./async-rust/async-patterns.md) - Common async patterns and idioms
- [Concurrency Primitives](./async-rust/concurrency-primitives.md) - Channels, locks, and atomics

### Memory Model
- [Ownership System](./memory-model/ownership-system.md) - Ownership rules and semantics
- [Borrowing Rules](./memory-model/borrowing-rules.md) - Borrowing and references
- [Lifetime System](./memory-model/lifetime-system.md) - Lifetimes and reference validity
- [Drop and Cleanup](./memory-model/drop-and-cleanup.md) - Drop trait and resource cleanup

### OOP vs Traits
- [OOP Patterns in Rust](./oop-vs-traits/oop-patterns-in-rust.md) - Implementing OOP patterns
- [Trait-Based Polymorphism](./oop-vs-traits/trait-based-polymorphism.md) - Rust's polymorphism approach
- [When to Use Each](./oop-vs-traits/when-to-use-each.md) - Decision guidance

### Inheritance Patterns
- [Composition Over Inheritance](./inheritance-patterns/composition-over-inheritance.md) - Why composition is better
- [Trait Composition](./inheritance-patterns/trait-composition.md) - Composing traits
- [Mixin Patterns](./inheritance-patterns/mixin-patterns.md) - Mixin-like patterns with traits

### Macros
- [Declarative Macros](./macros/declarative-macros.md) - `macro_rules!` and declarative macros
- [Procedural Macros](./macros/procedural-macros.md) - Procedural macro development
- [Derive Macros](./macros/derive-macros.md) - Creating derive macros
- [Macro Patterns](./macros/macro-patterns.md) - Common macro patterns and idioms

### Unsafe Rust
- [Unsafe Code](./unsafe-rust/unsafe-code.md) - Unsafe blocks and operations
- [FFI and Bindings](./unsafe-rust/ffi-and-bindings.md) - Foreign function interface
- [Safety Contracts](./unsafe-rust/safety-contracts.md) - Unsafe function contracts
- [When to Use Unsafe](./unsafe-rust/when-to-use-unsafe.md) - Decision guidance

### CLI-Specific
- [CLI Architecture](./cli-specific/cli-architecture.md) - CLI application architecture
- [Command Dispatch](./cli-specific/command-dispatch.md) - Command routing and dispatch
- [Configuration Management](./cli-specific/configuration-management.md) - CLI configuration patterns
- [Shell Integration](./cli-specific/shell-integration.md) - Shell completion and integration

## How to Use This Knowledge Base

1. **Start with Fundamentals**: If you're new to a topic, start with the main document (e.g., "Trait System Fundamentals")
2. **Follow Cross-References**: Documents link to related topics for comprehensive understanding
3. **Study Examples**: Each document includes practical code examples
4. **Understand Trade-offs**: Learn when and why to use each approach
5. **Apply to Your Code**: Use the patterns in your own projects

## Relationship to Other Resources

- **Best Practices** (`best-practices/rust/`): Practical guidance on idiomatic Rust patterns
- **Style Guide** (`style-guides/rust.md`): Naming conventions and code organization standards
- **Architecture Patterns** (`architecture-patterns/rust/`): Design patterns and architectural approaches
- **Testing** (`testing/rust/`): Testing strategies and patterns

## Document Format

All documents in this knowledge base follow a consistent structure:

- **Overview**: Brief introduction to the topic
- **Key Concepts**: Terminology and foundational ideas
- **Detailed Explanations**: In-depth coverage with examples
- **Practical Examples**: Real-world code examples
- **Common Pitfalls**: Anti-patterns and mistakes to avoid
- **Related Topics**: Links to related documents

## Contributing

When adding new documents to this knowledge base:

1. Follow the standard document format
2. Include practical code examples
3. Explain trade-offs and performance implications
4. Link to related documents
5. Ensure all code examples compile and run correctly

## Quick Reference

| Topic | Purpose | Key Documents |
|-------|---------|---------------|
| Traits | Polymorphism and abstraction | [Trait System](./traits/trait-system.md), [Trait Objects](./traits/trait-objects.md) |
| Generics | Type-safe abstractions | [Generic Programming](./generics/generic-programming.md), [Monomorphization](./generics/monomorphization.md) |
| Patterns | Control flow and destructuring | [Pattern Syntax](./pattern-matching/pattern-syntax.md), [Exhaustiveness](./pattern-matching/exhaustiveness-checking.md) |
| Async | Concurrent programming | [Futures](./async-rust/futures-and-async.md), [Executors](./async-rust/executors-and-runtimes.md) |
| Memory | Resource management | [Ownership](./memory-model/ownership-system.md), [Lifetimes](./memory-model/lifetime-system.md) |
| OOP | Object-oriented patterns | [OOP in Rust](./oop-vs-traits/oop-patterns-in-rust.md), [Traits](./oop-vs-traits/trait-based-polymorphism.md) |
| Macros | Code generation | [Declarative](./macros/declarative-macros.md), [Procedural](./macros/procedural-macros.md) |
| Unsafe | Low-level programming | [Unsafe Code](./unsafe-rust/unsafe-code.md), [FFI](./unsafe-rust/ffi-and-bindings.md) |
| CLI | Command-line tools | [Architecture](./cli-specific/cli-architecture.md), [Dispatch](./cli-specific/command-dispatch.md) |
