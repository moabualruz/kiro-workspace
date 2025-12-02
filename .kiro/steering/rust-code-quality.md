---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/tests/**/*.rs', '**/benches/**/*.rs']
---

# Rust Code Quality Steering

**Purpose**: High-level guidance for Rust-specific code quality standards, compiler/linter configuration, and idiomatic patterns. Applies to all Rust code in the workspace. For comprehensive details, see [Rust Code Quality Guide](../../best-practices/rust/).

---

## Core Principles

1. **Memory Safety First**: Leverage Rust's compile-time memory safety guarantees. Safe code is guaranteed memory-safe; unsafe code requires explicit justification and documentation. See [Memory Safety Steering](./rust-memory-safety.md) for detailed guidance.

2. **Type Safety Over Convenience**: Use Rust's type system for compile-time correctness. Prefer `Result<T, E>` over `Option<T>` for fallible operations; never use `unwrap()` or `panic!()` in library code. Use explicit error types with `thiserror` crate.

3. **Zero Warnings Policy**: All code must compile without compiler or clippy warnings. Warnings indicate potential bugs; fix them or suppress with explicit `#[allow(...)]` comments including justification. Treat warnings as errors in CI/CD.

4. **Idiomatic Rust**: Follow Rust conventions and leverage language features effectively. Prefer pattern matching over conditionals; use iterators over loops; use `?` operator for error propagation; leverage trait objects for polymorphism.

5. **Explicit Over Implicit**: Make intent clear through explicit patterns and documentation. Avoid magic behavior; document non-obvious code with comments explaining *why*, not *what*. Use type-driven design to encode invariants in the type system.

---

## Compiler and Linter Configuration

### Cargo.toml Lint Configuration

```toml
[lints.rust]
unsafe_code = "deny"
missing_docs = "warn"
missing_debug_implementations = "warn"

[lints.clippy]
all = "deny"
pedantic = "warn"
nursery = "warn"
```

### Clippy Suppressions

Only suppress clippy warnings with explicit justification:

```rust
// ✓ Good: Explicit justification
#[allow(clippy::module_name_repetitions)]
// Naming convention requires this pattern for clarity
pub struct ConfigConfig { ... }

// ✗ Bad: No justification
#[allow(clippy::module_name_repetitions)]
pub struct ConfigConfig { ... }
```

### Compiler Warnings

Never ignore compiler warnings:

```rust
// ✓ Good: Fix the warning
let x = 5;  // Use x or remove it
println!("{}", x);

// ✗ Bad: Suppress without fixing
#[allow(unused_variables)]
let x = 5;
```

---

## Error Handling Standards

### Use Result<T, E> for Fallible Operations

```rust
// ✓ Good: Explicit error type
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("File not found: {0}")]
    NotFound(String),
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
}

pub fn load_config(path: &str) -> Result<Config, ConfigError> {
    // Implementation
}

// ✗ Bad: Generic error or unwrap
pub fn load_config(path: &str) -> Config {
    std::fs::read_to_string(path).unwrap()  // Panics on error
}
```

### Never Use unwrap() in Library Code

```rust
// ✓ Good: Propagate error with ?
pub fn process(input: &str) -> Result<Output, ProcessError> {
    let parsed = parse(input)?;
    Ok(Output::new(parsed))
}

// ✗ Bad: unwrap() in library code
pub fn process(input: &str) -> Output {
    let parsed = parse(input).unwrap();  // Panics if parse fails
    Output::new(parsed)
}
```

### Use thiserror for Error Types

```rust
// ✓ Good: thiserror with context
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AgentError {
    #[error("Agent '{name}' not found")]
    NotFound { name: String },
    
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

// ✗ Bad: Generic String errors
pub fn get_agent(name: &str) -> Result<Agent, String> {
    Err(format!("Agent {} not found", name))
}
```

---

## Naming Conventions

| Category | Convention | Example |
|----------|-----------|---------|
| **Variables** | `snake_case` | `let config_path = ...` |
| **Functions** | `snake_case` | `fn load_config() { }` |
| **Types** | `PascalCase` | `struct ConfigManager { }` |
| **Constants** | `UPPER_SNAKE_CASE` | `const MAX_RETRIES: u32 = 3;` |
| **Traits** | `PascalCase` | `trait Configurable { }` |
| **Modules** | `snake_case` | `mod config_manager { }` |
| **Lifetimes** | `'lowercase` | `fn borrow<'a>(x: &'a str)` |
| **Type Parameters** | `PascalCase` | `fn process<T: Serialize>(item: T)` |

---

## Testing Standards

### Test Organization

```rust
// Unit tests in same file as code
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_config_success() {
        // Test successful case
    }

    #[test]
    fn test_load_config_file_not_found() {
        // Test error case
    }
}
```

### Test Naming

```rust
// ✓ Good: Descriptive test names
#[test]
fn test_validate_project_name_accepts_valid_names() { }

#[test]
fn test_validate_project_name_rejects_empty_string() { }

// ✗ Bad: Vague test names
#[test]
fn test_validation() { }

#[test]
fn test_error() { }
```

### Test Coverage

- All public APIs must have tests
- Test both success and error paths
- Use property-based testing for deterministic operations
- Aim for 80%+ unit test coverage

---

## Documentation Standards

### Doc Comments for Public Items

```rust
// ✓ Good: Clear, concise doc comments
/// Loads configuration from the specified file.
///
/// # Arguments
/// * `path` - Path to the configuration file
///
/// # Returns
/// Returns `Ok(Config)` on success, or `ConfigError` on failure.
///
/// # Errors
/// Returns `ConfigError::NotFound` if the file doesn't exist.
/// Returns `ConfigError::InvalidFormat` if the file is malformed.
///
/// # Example
/// ```
/// let config = load_config("config.yaml")?;
/// ```
pub fn load_config(path: &str) -> Result<Config, ConfigError> { }

// ✗ Bad: Missing or vague doc comments
pub fn load_config(path: &str) -> Result<Config, ConfigError> { }
```

### Inline Comments

```rust
// ✓ Good: Explain *why*, not *what*
// Use Arc<Mutex<T>> to allow safe concurrent access
let shared_state = Arc::new(Mutex::new(state));

// ✗ Bad: Explain *what* (code already shows this)
// Create an Arc with a Mutex
let shared_state = Arc::new(Mutex::new(state));
```

---

## Common Patterns

### Pattern: Result Propagation

```rust
// ✓ Good: Use ? operator
pub fn process(input: &str) -> Result<Output, Error> {
    let parsed = parse(input)?;
    let validated = validate(&parsed)?;
    Ok(Output::new(validated))
}

// ✗ Bad: Manual error handling
pub fn process(input: &str) -> Result<Output, Error> {
    match parse(input) {
        Ok(parsed) => match validate(&parsed) {
            Ok(validated) => Ok(Output::new(validated)),
            Err(e) => Err(e),
        },
        Err(e) => Err(e),
    }
}
```

### Pattern: Pattern Matching

```rust
// ✓ Good: Pattern matching
match result {
    Ok(value) => println!("Success: {}", value),
    Err(e) => eprintln!("Error: {}", e),
}

// ✗ Bad: Conditional checks
if result.is_ok() {
    println!("Success: {}", result.unwrap());
} else {
    eprintln!("Error: {}", result.unwrap_err());
}
```

### Pattern: Iterator Chains

```rust
// ✓ Good: Iterator chains
let results: Vec<_> = items
    .iter()
    .filter(|item| item.is_valid())
    .map(|item| process(item))
    .collect();

// ✗ Bad: Manual loops
let mut results = Vec::new();
for item in items {
    if item.is_valid() {
        results.push(process(item));
    }
}
```

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Compiler Warnings** | Deny all; fix or suppress with justification | All code; enforce in CI |
| **Clippy Lints** | `all = "deny"`, `pedantic = "warn"` | All code; enforce in CI |
| **Error Types** | Explicit `Result<T, E>` with `thiserror` | All fallible operations |
| **Unwrap** | Never in library code; only in tests/binaries | Library: forbidden; tests: acceptable |
| **Naming** | `snake_case` vars/functions, `PascalCase` types | All code; enforce with clippy |
| **Tests** | All public APIs; both success and error paths | All public APIs |
| **Doc Comments** | Required for all public items | All public types/functions |

---

## See Also

- **Rust Code Quality Guide**: [best-practices/rust/](../../best-practices/rust/) - Comprehensive patterns and examples
- **Memory Safety Steering**: [.kiro/steering/rust-memory-safety.md](./rust-memory-safety.md) - Memory safety guarantees and patterns
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Module organization and project structure
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - General quality standards and testing
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions

---

**For detailed guidance, examples, implementation details, and best practices, see the [Rust Code Quality Guide](../../best-practices/rust/).**

