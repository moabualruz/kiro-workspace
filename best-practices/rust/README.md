# Rust Best Practices

This directory contains comprehensive best practices for writing idiomatic Rust code, with a focus on practical patterns and real-world applications.

## Overview

These guides cover the fundamental patterns and idioms that make Rust code effective, maintainable, and safe. Whether you're building CLI applications, libraries, or systems software, these practices will help you write code that leverages Rust's unique features.

## Core Guides

### Foundational Concepts

- **[Memory Safety](../../knowledge-base/rust/memory-model/memory-safety.md)** - Rust's core safety guarantees: no buffer overflows, null pointers, use-after-free, or data races
- **[Ownership and Borrowing](./ownership-and-borrowing.md)** - Master Rust's memory management system with practical patterns and anti-patterns
- **[Error Handling](./error-handling.md)** - Comprehensive error handling strategies for libraries and applications
- **[Pattern Matching](./pattern-matching.md)** - Powerful pattern matching techniques for expressive code

### Advanced Concepts

- **[Generics and Traits](./generics-and-traits.md)** - Generic programming and trait-based design
- **[Lifetimes](./lifetimes.md)** - Understanding and working with Rust's lifetime system
- **[Trait-Based Design](./trait-based-design.md)** - Polymorphism without inheritance
- **[Functional Programming](./functional-programming.md)** - Functional patterns in Rust
- **[Modular Design](./modular-design.md)** - Organizing large Rust projects
- **[Async/Concurrency](./async-concurrency.md)** - Async/await and concurrent programming

### Specialized Topics

- **[Performance Optimization](./performance-optimization.md)** - Profiling and optimization techniques
- **[Security](./security.md)** - Security best practices and patterns
- **[CLI Design](./cli-design.md)** - Building command-line applications
- **[CLI Argument Parsing](./cli-argument-parsing.md)** - Modern CLI argument parsing with clap v4
- **[CLI Output Formatting](./cli-output-formatting.md)** - Formatting output for CLI applications
- **[CLI Error Messages](./cli-error-messages.md)** - User-friendly error handling in CLIs
- **[CLI Interactive](./cli-interactive.md)** - Interactive CLI patterns and REPL interfaces
- **[CLI Configuration](./cli-configuration.md)** - Configuration management for CLI tools

## Quick Navigation

### By Use Case

**Building a CLI Application**:
1. Start with [CLI Design](./cli-design.md)
2. Learn [CLI Argument Parsing](./cli-argument-parsing.md)
3. Understand [Error Handling](./error-handling.md)
4. Explore [CLI Output Formatting](./cli-output-formatting.md)
5. Review [CLI Configuration](./cli-configuration.md)

**Building a Library**:
1. Understand [Memory Safety](../../knowledge-base/rust/memory-model/memory-safety.md) guarantees
2. Master [Ownership and Borrowing](./ownership-and-borrowing.md)
3. Learn [Error Handling](./error-handling.md) (library patterns)
4. Study [Trait-Based Design](./trait-based-design.md)
5. Understand [Generics and Traits](./generics-and-traits.md)
6. Review [Modular Design](./modular-design.md)

**Building Async Applications**:
1. Understand [Async/Concurrency](./async-concurrency.md)
2. Master [Error Handling](./error-handling.md)
3. Learn [Modular Design](./modular-design.md)
4. Study [Performance Optimization](./performance-optimization.md)

**Improving Code Quality**:
1. Review [Pattern Matching](./pattern-matching.md)
2. Study [Functional Programming](./functional-programming.md)
3. Learn [Performance Optimization](./performance-optimization.md)
4. Review [Security](./security.md)

## Document Structure

Each guide follows a consistent structure:

- **Overview** - Introduction and context
- **Key Concepts** - Terminology and definitions
- **Patterns and Examples** - Code examples with explanations
- **Best Practices** - Recommendations and guidelines
- **Common Pitfalls** - Anti-patterns and mistakes to avoid
- **Related Topics** - Links to related guides

## Code Examples

All code examples in these guides:

- Are syntactically correct and compile without errors
- Follow Rust 2024 edition standards
- Demonstrate idiomatic Rust patterns
- Include both correct and incorrect examples (clearly marked)
- Are production-ready or close to it

## Related Resources

- **[Rust Book](https://doc.rust-lang.org/book/)** - Official Rust language guide
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)** - Practical examples
- **[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)** - API design standards
- **[Clippy Lints](https://doc.rust-lang.org/clippy/)** - Code quality checks
- **[Cargo Book](https://doc.rust-lang.org/cargo/)** - Package management

## Contributing

When adding new guides:

1. Follow the document structure above
2. Include practical, real-world examples
3. Mark anti-patterns clearly
4. Link to related guides
5. Ensure all code examples compile
6. Reference the Rust 2024 edition

## Version

Last updated: November 2025
Rust Edition: 2024
