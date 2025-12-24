---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/tests/**/*.rs', '**/benches/**/*.rs']
---

# Rust Memory Safety

**Purpose**: Leveraging Rust's memory safety guarantees and ownership model.

## Core Principles

Memory safety by default (compile-time guarantees). Ownership over null pointers (`Option<T>`, `Result<T, E>`). Borrowing over moving (cheaper, compiler verification). Thread safety by type (`Send`/`Sync` traits). Explicit unsafe (exception, not rule).

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Optional Values** | `Option<T>` with `match` or `?` operator | Functions that may not return a value |
| **Error Handling** | `Result<T, E>` with explicit types, `?` propagation | All fallible operations |
| **Shared Mutable State** | `Arc<T>` + `Mutex<T>` or `RwLock<T>` | Multi-threaded code with shared state |
| **Borrowing** | Prefer `&T` over moving, `&mut T` for exclusive access | Function parameters and return values |

## Decision Criteria

**Use `Option<T>` For**: Function may/may not return value, absence not error, no error context needed

**Use `Result<T, E>` For**: Operation can fail with error, caller needs failure reason, error recovery possible

**Never**: `Option<Result<T, E>>` without justification, unwrap in library code, expect/panic for error handling

**Borrow (`&T`) For**: Function only reads value, value used after call, avoiding copies

**Move For**: Function takes ownership, value transformed to different type, ownership transfer semantically necessary

**Use `Box<T>` For**: Single ownership with heap allocation, trait objects, recursive types

**Use `Rc<T>` For**: Multiple ownership in single-threaded code, shared immutable data

**Use `Arc<T>` For**: Multiple ownership in multi-threaded code, shared data across threads

## Common Pitfalls

| Pitfall | Problem | Solution |
|---------|---------|----------|
| **Unwrap in library code** | Panics crash application | Use `Result<T, E>` and `?` operator |
| **Cloning to avoid borrowing** | Unnecessary allocations | Use `&T` or `&mut T` |
| **Ignoring compiler warnings** | Potential memory safety issues | Fix or suppress with justification |
| **`Rc<T>` in async code** | Not `Send`; compilation errors | Use `Arc<T>` for multi-threaded/async |
| **Unsafe without documentation** | Unclear safety invariants | Document all safety assumptions |
| **Circular references** | Memory leaks | Use `Weak<T>` to break cycles |

## Implementation Checklist

- [ ] All `unwrap()` calls in tests/binaries only (not library code)
- [ ] All `unsafe` blocks have explicit safety documentation
- [ ] Borrowing used instead of moving when appropriate
- [ ] `Option<T>` and `Result<T, E>` for optional/fallible operations
- [ ] No compiler warnings (or suppressed with justification)
- [ ] Thread-safe types for concurrent access
- [ ] No circular references (or `Weak<T>` used)
- [ ] Public APIs use explicit error types
- [ ] Memory safety verified by compiler

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "memory safety", "ownership", "borrowing", "unsafe", "Arc", "Mutex", "Option", "Result", "unwrap", "panic"

**Memory Safety Enforcement**:

- Prohibit unwrap() in library code
- Recommend proper ownership patterns
- Validate thread safety with Send/Sync
- Ensure explicit error handling

## Conditional Loading

**Always Load When**: Working with Rust code, reviewing memory safety patterns, implementing concurrent systems, using unsafe code

**Load When Needed** (trigger keywords in parentheses):

- **Rust Development** (rust, clippy, compiler): [rust-code-quality.md](./rust-code-quality.md)
- **Architecture Design** (architecture, patterns): [architecture-standards.md](./architecture-standards.md)
- **Quality Assurance** (quality, testing): [quality-standards.md](./quality-standards.md)
- **Concurrent Programming** (concurrency, threading, async): ../../learning/best-practices/rust/concurrency.md

## See Also

**Knowledge Base**: Always follow learning/knowledge-base/rust/memory-model/memory-safety.md for memory safety guide, learning/knowledge-base/rust/memory-model/ownership-borrowing.md for ownership and borrowing. For concurrency patterns, follow the files in learning/knowledge-base/rust/async-rust/. For unsafe Rust guide, follow the files in learning/knowledge-base/rust/unsafe-rust/

**Best Practices**: Always follow learning/best-practices/rust/memory-management.md for memory management, learning/best-practices/rust/error-handling.md for error handling patterns, learning/best-practices/rust/concurrency.md for concurrent programming

**Style Guides**: Always follow learning/style-guides/rust.md for Rust style guide

**Checklists**: Always follow learning/checklists/rust-security-checklist.md for Rust security, learning/checklists/rust-performance-checklist.md for Rust performance

**Related Standards**: [Rust Code Quality](./rust-code-quality.md) | [Architecture Standards](./architecture-standards.md) | [Quality Standards](./quality-standards.md) | [Language Steering](./language-steering.md)
