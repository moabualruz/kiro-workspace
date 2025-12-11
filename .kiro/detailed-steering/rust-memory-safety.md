---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/tests/**/*.rs', '**/benches/**/*.rs']
---

# Rust Memory Safety Steering

**Purpose**: High-level guidance for leveraging Rust's memory safety guarantees and ownership model. For comprehensive details, see [Memory Safety Guide](../../knowledge-base/rust/memory-model/memory-safety.md).

---

## Core Principles

1. **Memory Safety by Default**: All safe Rust code is guaranteed to be memory-safe at compile time. Leverage this guarantee; don't work around it with unsafe code or workarounds. If code compiles without warnings, it's memory-safe.

2. **Ownership Over Null Pointers**: Use `Option<T>` for optional values and `Result<T, E>` for fallible operations. Never use null pointers, unwrap in library code, or expect panics. The type system prevents null pointer dereferences.

3. **Borrowing Over Moving**: Prefer borrowing (`&T`, `&mut T`) over moving values. Borrowing is cheaper and enables the compiler to verify exclusive access. Move only when ownership transfer is semantically necessary.

4. **Thread Safety by Type**: Use `Send` and `Sync` traits to prevent data races. The compiler enforces thread safety; if code compiles, concurrent access is safe. Use `Arc<T>` + `Mutex<T>` for shared mutable state, never raw pointers or unsafe synchronization.

5. **Explicit Unsafe**: `unsafe` code is the exception, not the rule. When used, document safety invariants explicitly with comments explaining why unsafe is necessary and what invariants must be maintained. Never use unsafe to work around type system limitations.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Optional Values** | Use `Option<T>` instead of null; handle with `match` or `?` operator | All functions that may not return a value |
| **Error Handling** | Use `Result<T, E>` with explicit error types; propagate with `?` operator | All fallible operations (I/O, parsing, validation) |
| **Shared Mutable State** | Use `Arc<T>` + `Mutex<T>` or `Arc<T>` + `RwLock<T>` for thread-safe access | Multi-threaded code with shared state |
| **Borrowing** | Prefer `&T` over moving; use `&mut T` only when exclusive access is needed | Function parameters and return values |

---

## Decision Criteria

### When to Use Option vs Result

✅ **Use `Option<T>`**:
- Function may or may not return a value (e.g., `find()`, `first()`)
- Absence of value is not an error condition
- No error context needed

✅ **Use `Result<T, E>`**:
- Operation can fail with an error condition
- Caller needs to know why operation failed
- Error recovery is possible

❌ **Never use**:
- `Option<Result<T, E>>` or `Result<Option<T>, E>` without clear justification
- Unwrap in library code (only acceptable in tests or binaries)
- Expect/panic for error handling in library code

### When to Use Borrowing vs Moving

✅ **Borrow (`&T`)**:
- Function only needs to read the value
- Value is used after the function call
- Avoiding unnecessary copies

✅ **Mutable Borrow (`&mut T`)**:
- Function needs to modify the value
- Exclusive access is required
- Caller expects the value to be modified

✅ **Move**:
- Function takes ownership (e.g., consuming iterators)
- Value is transformed into a different type
- Ownership transfer is semantically necessary

❌ **Never**:
- Move when borrowing would suffice
- Use `clone()` to avoid borrowing (unless cloning is semantically necessary)
- Take ownership in public APIs when borrowing is sufficient

### When to Use Unsafe Code

✅ **Acceptable unsafe**:
- FFI (Foreign Function Interface) calls with documented safety invariants
- Performance-critical operations where safe Rust is insufficient
- Memory layout assumptions with explicit comments explaining invariants
- Interfacing with C libraries or hardware

❌ **Never use unsafe**:
- To work around type system limitations (refactor instead)
- For convenience or brevity (safe Rust is preferred)
- Without explicit documentation of safety invariants
- In library code without strong justification and code review
- For data races or concurrent access (use `Arc<Mutex<T>>` instead)

### When to Use Arc vs Box vs Rc

✅ **Use `Box<T>`**:
- Single ownership with heap allocation
- Trait objects (`Box<dyn Trait>`)
- Recursive types (e.g., linked lists)

✅ **Use `Rc<T>`**:
- Multiple ownership in single-threaded code
- Shared immutable data
- Avoiding clones in non-concurrent contexts

✅ **Use `Arc<T>`**:
- Multiple ownership in multi-threaded code
- Shared immutable data across threads
- Combine with `Mutex<T>` or `RwLock<T>` for mutable shared state

❌ **Never**:
- Use `Rc<T>` in multi-threaded code (use `Arc<T>` instead)
- Use `Arc<T>` when single ownership suffices (use `Box<T>` instead)
- Create circular references with `Rc<T>` or `Arc<T>` (use `Weak<T>` instead)

---

## Common Pitfalls to Avoid

| Pitfall | Problem | Solution |
|---------|---------|----------|
| **Unwrap in library code** | Panics on error; crashes application | Use `Result<T, E>` and propagate with `?` operator |
| **Cloning to avoid borrowing** | Unnecessary allocations; performance degradation | Analyze borrowing requirements; use `&T` or `&mut T` |
| **Ignoring compiler warnings** | Potential memory safety issues | Fix warnings or suppress with explicit justification |
| **Using `Rc<T>` in async code** | Not `Send`; causes compilation errors | Use `Arc<T>` for multi-threaded/async contexts |
| **Unsafe without documentation** | Unclear safety invariants; maintenance burden | Document all safety assumptions with comments |
| **Circular references with `Arc<T>`** | Memory leaks; reference cycles | Use `Weak<T>` to break cycles |
| **Mutable global state** | Data races; hard to reason about | Use `Arc<Mutex<T>>` or thread-local storage |

---

## Implementation Checklist

Before committing Rust code:

- [ ] All `unwrap()` calls are in tests or binaries only (not library code)
- [ ] All `unsafe` blocks have explicit safety documentation
- [ ] Borrowing is used instead of moving when appropriate
- [ ] `Option<T>` and `Result<T, E>` are used for optional/fallible operations
- [ ] No compiler warnings (or warnings are explicitly suppressed with justification)
- [ ] Thread-safe types (`Arc<T>`, `Mutex<T>`) are used for concurrent access
- [ ] No circular references with `Arc<T>` (or `Weak<T>` is used to break cycles)
- [ ] Public APIs use explicit error types (not generic `String` errors)
- [ ] Memory safety is verified by compiler (no unsafe workarounds)

---

## See Also

- **Memory Safety Guide**: [knowledge-base/rust/memory-model/memory-safety.md](../../knowledge-base/rust/memory-model/memory-safety.md) - Comprehensive coverage with patterns and examples
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Code quality standards and linting
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Module organization and error handling
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - General quality and testing standards
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions

---

**For detailed guidance, examples, implementation details, and best practices, see the [Memory Safety Guide](../../knowledge-base/rust/memory-model/memory-safety.md).**
