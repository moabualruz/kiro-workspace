---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/tests/**/*.rs', '**/benches/**/*.rs']
---

# Rust Code Quality Steering

**Purpose**: Rust-specific code quality standards, compiler/linter configuration, and patterns for writing safe, idiomatic code. For comprehensive details, see [Rust Code Quality Guide](../../best-practices/rust/).

---

## Core Principles

1. **Type Safety First**: Leverage Rust's type system for compile-time correctness. Use `Result<T, E>` for fallible operations; never use `unwrap()` in library code.
2. **Zero Warnings**: All code must compile without compiler or clippy warnings. Warnings indicate potential bugs; fix them or suppress with explicit justification in comments.
3. **Idiomatic Rust**: Follow Rust conventions and leverage language features effectively. Prefer pattern matching over conditionals; use iterators over loops; leverage trait-based design.
4. **Explicit Over Implicit**: Make intent clear through explicit patterns and documentation. Avoid magic behavior; document non-obvious code with comments explaining the "why".
5. **Safety and Performance**: Write efficient code without sacrificing readability or safety. Avoid unsafe blocks unless absolutely necessary; document safety invariants when used.

---

## Implementation Standards

| Aspect | Standard | Details |
|--------|----------|---------|
| **Compiler Warnings** | Deny all warnings in production | Use `#![deny(warnings)]` at crate root. Fix all warnings; never suppress without explicit justification. |
| **Clippy Lints** | Deny all, warn pedantic, allow specific with justification | Configure in `Cargo.toml`: `[lints.clippy]` with `all = "deny"`, `pedantic = "warn"`. Document suppressions with `#[allow(...)]` comments. |
| **Naming Conventions** | `snake_case` vars/functions, `PascalCase` types/traits, `SCREAMING_SNAKE_CASE` constants | Follow [style-guides/rust.md](../../style-guides/rust.md). Never use abbreviations unless universally recognized (e.g., `id`, `url`). |
| **Error Handling** | Custom error types with `thiserror`, propagate with `?` operator | Define error types in `error.rs` or `errors.rs`. Use `Result<T>` type alias. Never silently swallow errors. |
| **Module Organization** | Re-export public types in `mod.rs`, use prelude pattern | Follow [rust-module-organization.md](./rust-module-organization.md). Every module's `mod.rs` re-exports public types from submodules. |
| **Documentation** | Doc comments on all public items with examples | Use `///` for doc comments. Include usage examples. Link to comprehensive guides. Never leave public APIs undocumented. |
| **Testing** | Unit tests in same file, integration tests in `tests/` directory | Aim for 80%+ coverage. Test error cases and edge cases. Use `#[test]` for unit tests; create separate test files for integration tests. |
| **Unsafe Code** | Minimize and document safety invariants | Use `unsafe` only when necessary. Document why it's safe with comments explaining invariants. Never use `unsafe` to suppress compiler errors. |

---

## Decision Guide for AI Assistants

### When to Use `Result<T, E>` vs. `Option<T>`

**Use `Result<T, E>` when**:
- Operation can fail with an error that needs context
- Caller needs to know why operation failed
- Error should be propagated up the call stack

**Use `Option<T>` when**:
- Value may or may not exist (no error context needed)
- Absence of value is not an error condition
- Caller doesn't need error details

**Example**:
```rust
// Good: Result for fallible operations
fn parse_config(path: &Path) -> Result<Config, ConfigError> { ... }

// Good: Option for optional values
fn find_user(id: u64) -> Option<User> { ... }

// Bad: Option when error context is needed
fn parse_config(path: &Path) -> Option<Config> { ... }  // Loses error info
```

### When to Use `unwrap()` vs. `?` vs. Error Handling

**Never use `unwrap()` in**:
- Library code (breaks composability)
- Production code paths (causes panics)
- Error handling (defeats the purpose)

**Use `?` operator when**:
- Propagating errors up the call stack
- Error type implements `From<E>` for conversion
- Caller is responsible for handling error

**Use explicit error handling when**:
- You need to recover from the error
- You need to log or transform the error
- You need to provide context or fallback

**Example**:
```rust
// Good: Propagate with ?
fn process_file(path: &Path) -> Result<Data> {
    let content = std::fs::read_to_string(path)?;
    parse_content(&content)
}

// Good: Explicit handling with recovery
fn process_file_with_default(path: &Path) -> Data {
    match std::fs::read_to_string(path) {
        Ok(content) => parse_content(&content).unwrap_or_default(),
        Err(e) => {
            eprintln!("Warning: Failed to read file: {}", e);
            Data::default()
        }
    }
}

// Bad: unwrap() in library code
fn process_file(path: &Path) -> Data {
    let content = std::fs::read_to_string(path).unwrap();  // Panics!
    parse_content(&content).unwrap()
}
```

### When to Use Pattern Matching vs. Conditionals

**Use pattern matching when**:
- Destructuring complex types
- Handling multiple cases exhaustively
- Combining conditions with data extraction

**Use conditionals when**:
- Simple boolean logic
- Single condition check
- Readability is clearer

**Example**:
```rust
// Good: Pattern matching for exhaustive handling
match result {
    Ok(value) => process(value),
    Err(e) if e.is_recoverable() => recover(),
    Err(e) => return Err(e),
}

// Good: Conditional for simple check
if let Some(value) = optional {
    process(value);
}

// Bad: Nested conditionals instead of pattern matching
if result.is_ok() {
    if let Ok(value) = result {
        process(value);
    }
}
```

### When to Use Traits vs. Concrete Types

**Use traits when**:
- Abstracting over multiple implementations
- Enabling dependency injection
- Defining interfaces for testing

**Use concrete types when**:
- Single implementation exists
- Type is simple and unlikely to change
- Performance is critical (avoid vtable overhead)

**Example**:
```rust
// Good: Trait for abstraction
trait DataStore {
    fn get(&self, key: &str) -> Result<Data>;
}

// Good: Concrete type for simple cases
struct Config {
    timeout: Duration,
    retries: u32,
}

// Bad: Over-engineering with traits
trait ConfigProvider {
    fn get_timeout(&self) -> Duration;
}
```

### When to Suppress Clippy Warnings

**Suppress only when**:
- Warning is a false positive
- Code is intentionally different for good reason
- Performance or readability justifies suppression

**Always document** with comment explaining why:
```rust
// Suppress: This pattern is intentional for performance reasons
#[allow(clippy::needless_collect)]
let items: Vec<_> = iter.collect();
```

**Never suppress** without justification or when:
- Warning indicates actual bug
- Code can be easily fixed
- Suppression hides real issues

---

## Common Rust Patterns and Anti-Patterns

### ✅ Good Patterns

**Explicit error types with context**:
```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Invalid configuration: {0}")]
    ParseError(String),
}

pub fn load_config(path: &Path) -> Result<Config, ConfigError> {
    let content = std::fs::read_to_string(path)?;
    parse_config(&content)
}
```

**Type-safe builder pattern**:
```rust
pub struct RequestBuilder {
    url: String,
    timeout: Option<Duration>,
}

impl RequestBuilder {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into(), timeout: None }
    }
    
    pub fn timeout(mut self, duration: Duration) -> Self {
        self.timeout = Some(duration);
        self
    }
    
    pub fn build(self) -> Request {
        Request { url: self.url, timeout: self.timeout.unwrap_or_default() }
    }
}
```

**Leveraging type system for validation**:
```rust
// Use newtypes to prevent invalid states
pub struct UserId(u64);
pub struct Email(String);

// Compiler prevents mixing types
fn get_user(id: UserId) -> Result<User> { ... }
fn send_email(to: Email) -> Result<()> { ... }

// Type mismatch caught at compile time
get_user(email);  // Compile error!
```

### ❌ Anti-Patterns to Avoid

**Using `unwrap()` in library code**:
```rust
// Bad: Panics on error
pub fn parse_config(path: &Path) -> Config {
    let content = std::fs::read_to_string(path).unwrap();
    serde_json::from_str(&content).unwrap()
}

// Good: Propagate errors
pub fn parse_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)?;
    serde_json::from_str(&content).map_err(Into::into)
}
```

**Ignoring errors silently**:
```rust
// Bad: Error is lost
let _ = std::fs::remove_file(path);

// Good: Handle or propagate error
std::fs::remove_file(path)?;

// Good: Explicit handling with logging
if let Err(e) = std::fs::remove_file(path) {
    eprintln!("Warning: Failed to remove file: {}", e);
}
```

**Mixing error handling patterns**:
```rust
// Bad: Inconsistent error handling
pub fn process() -> Result<Data> {
    let x = get_data()?;  // Propagate
    let y = parse_data(&x).unwrap();  // Panic
    let z = validate_data(&y).ok()?;  // Convert Option to Result
    Ok(z)
}

// Good: Consistent error handling
pub fn process() -> Result<Data> {
    let x = get_data()?;
    let y = parse_data(&x)?;
    let z = validate_data(&y)?;
    Ok(z)
}
```

**Over-using `unsafe` blocks**:
```rust
// Bad: unsafe without justification
unsafe {
    let ptr = &x as *const _ as *mut _;
    *ptr = new_value;  // Undefined behavior!
}

// Good: unsafe only when necessary with documented invariants
// SAFETY: We know this pointer is valid and properly aligned
// because it comes from a mutable reference.
unsafe {
    std::ptr::write(ptr, value);
}
```

---

## Integration with Other Steering

### With Module Organization

- Follow [rust-module-organization.md](./rust-module-organization.md) for all module structure
- Re-export public types in every `mod.rs`
- Use prelude pattern for commonly-imported types
- Keep error types at module level for easy access

### With Quality Standards

- Apply [quality-standards.md](./quality-standards.md) for testing and documentation
- Aim for 80%+ unit test coverage
- Document all public APIs with examples
- Test error cases and edge cases

### With CLI Patterns

- Apply [rust-cli-patterns.md](./rust-cli-patterns.md) for CLI-specific code
- Use `thiserror` for CLI error types
- Provide user-friendly error messages
- Never output raw stack traces to users

---

## Clippy Configuration Example

Add to `Cargo.toml`:

```toml
[lints.clippy]
all = "deny"
pedantic = "warn"
nursery = "warn"

# Allow specific lints with justification
cargo = "allow"  # Not applicable to libraries
```

Add to `src/lib.rs` or `src/main.rs`:

```rust
#![deny(warnings)]
#![warn(missing_docs)]
```

---

## See Also

- **Rust Code Quality Guide**: [best-practices/rust/](../../best-practices/rust/)
- **Rust Module Organization**: [.kiro/steering/rust-module-organization.md](./rust-module-organization.md)
- **Rust CLI Patterns**: [.kiro/steering/rust-cli-patterns.md](./rust-cli-patterns.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Rust Code Quality Guide](../../best-practices/rust/).**
