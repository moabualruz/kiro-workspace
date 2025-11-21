---
inclusion: always
---

# Rust Code Quality Standards

## Overview

This steering document provides Rust-specific code quality standards and clippy configuration guidance for the workspace. It ensures consistent code quality, idiomatic Rust patterns, and maintainability across all Rust projects.

## Key Principles

1. **Idiomatic Rust**: Code should follow Rust conventions and leverage language features effectively
2. **Zero Warnings**: Aim for zero compiler and clippy warnings in production code
3. **Explicit Over Implicit**: Make intent clear through explicit patterns and documentation
4. **Performance Conscious**: Write efficient code without sacrificing readability
5. **Safety First**: Leverage Rust's type system and ownership model for correctness

## When to Apply

Apply these standards when:

- Creating new Rust projects or crates
- Reviewing Rust code for quality
- Setting up CI/CD pipelines
- Configuring development environments
- Establishing team coding standards

## Clippy Configuration

### Recommended Clippy Lints

Use this configuration in `Cargo.toml` or `clippy.toml`:

```toml
[lints.clippy]
# Deny all clippy warnings by default
all = "deny"

# Pedantic lints for idiomatic code
pedantic = "warn"

# Nursery lints (experimental, use with caution)
nursery = "warn"

# Specific lint overrides
# Allow in specific cases with justification
cast_possible_truncation = "allow"
cast_possible_wrap = "allow"
cast_precision_loss = "allow"
cast_sign_loss = "allow"
module_name_repetitions = "allow"
must_use_candidate = "allow"
```

### Lint Categories Explained

**Correctness Lints** (always deny):

- `clippy::all` - All correctness lints
- Catches likely bugs and incorrect patterns
- Examples: unused variables, incorrect comparisons, logic errors

**Pedantic Lints** (warn):

- Suggests more idiomatic Rust patterns
- Improves code readability and maintainability
- Examples: unnecessary borrows, inefficient patterns, style improvements

**Nursery Lints** (warn):

- Experimental lints not yet stable
- May have false positives
- Review carefully before applying

**Restriction Lints** (use selectively):

- Restrict certain patterns for specific projects
- Examples: `restriction::unwrap_used`, `restriction::panic`
- Use when enforcing specific coding standards

### Suppressing Lints

When suppressing a lint, always document why:

```rust
// SAFETY: We need to use unsafe here because the FFI function requires it.
// The pointer is guaranteed to be valid by the caller.
#[allow(unsafe_code)]
unsafe {
    ffi_function(ptr)
}

// This is a false positive - the value is used in the macro expansion
#[allow(clippy::unused_variables)]
let value = compute_something();
```

## Code Quality Standards

### Naming Conventions

Follow Rust naming conventions from [style-guides/rust.md](../style-guides/rust.md):

- **Modules**: `snake_case` (e.g., `user_service`)
- **Types**: `PascalCase` (e.g., `UserService`)
- **Functions**: `snake_case` (e.g., `create_user`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`)
- **Type Parameters**: `PascalCase` (e.g., `T`, `Item`)
- **Lifetimes**: `'lowercase` (e.g., `'a`, `'static`)

### Error Handling

Use appropriate error handling patterns:

```rust
// For libraries: use thiserror for custom errors
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UserError {
    #[error("User not found: {0}")]
    NotFound(String),
    
    #[error("Invalid email: {0}")]
    InvalidEmail(String),
}

// For applications: use anyhow for error context
use anyhow::{Context, Result};

fn load_config(path: &str) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .context("Failed to read config file")?;
    
    toml::from_str(&content)
        .context("Failed to parse config")
}
```

### Documentation

All public items must have documentation comments:

```rust
/// Creates a new user with the given email and name.
///
/// # Arguments
///
/// * `email` - The user's email address
/// * `name` - The user's full name
///
/// # Returns
///
/// Returns a new `User` instance or an error if validation fails.
///
/// # Errors
///
/// Returns `UserError::InvalidEmail` if the email is invalid.
///
/// # Examples
///
/// ```
/// let user = create_user("user@example.com", "John Doe")?;
/// assert_eq!(user.email, "user@example.com");
/// ```
pub fn create_user(email: &str, name: &str) -> Result<User, UserError> {
    // Implementation
}
```

### Testing

Write tests alongside code:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_user_with_valid_email() {
        let user = create_user("user@example.com", "John").unwrap();
        assert_eq!(user.email, "user@example.com");
    }

    #[test]
    fn test_create_user_with_invalid_email() {
        let result = create_user("invalid-email", "John");
        assert!(result.is_err());
    }
}
```

## Performance Considerations

### Allocation Patterns

- Avoid unnecessary allocations in hot paths
- Use references instead of cloning when possible
- Consider using `Cow<T>` for conditional cloning
- Profile before optimizing

### Async/Await

- Use `tokio` for async runtime
- Avoid blocking operations in async code
- Use `tokio::task::spawn_blocking` for blocking operations
- Be aware of cancel-safety

### Benchmarking

Use `criterion` for benchmarking:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_user_creation(c: &mut Criterion) {
    c.bench_function("create_user", |b| {
        b.iter(|| create_user(black_box("user@example.com"), black_box("John")))
    });
}

criterion_group!(benches, bench_user_creation);
criterion_main!(benches);
```

## Security Considerations

### Secure String Handling

Use `zeroize` for sensitive data:

```rust
use zeroize::Zeroize;

fn handle_password(password: &str) {
    let mut secret = password.to_string();
    // Use secret...
    secret.zeroize(); // Clear from memory
}
```

### Input Validation

Always validate input:

```rust
pub fn create_user(email: &str, name: &str) -> Result<User, UserError> {
    if email.is_empty() || !email.contains('@') {
        return Err(UserError::InvalidEmail(email.to_string()));
    }
    
    if name.is_empty() || name.len() > 100 {
        return Err(UserError::InvalidName(name.to_string()));
    }
    
    Ok(User { email: email.to_string(), name: name.to_string() })
}
```

### Dependency Security

- Run `cargo audit` regularly to check for vulnerabilities
- Keep dependencies up to date
- Review dependency licenses
- Minimize dependency count

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Code Quality

on: [push, pull_request]

jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          components: clippy
      
      - name: Run clippy
        run: cargo clippy --all-targets --all-features -- -D warnings
      
      - name: Run tests
        run: cargo test --all-features
      
      - name: Check formatting
        run: cargo fmt -- --check
      
      - name: Run cargo audit
        run: cargo audit
```

## Related Resources

- **Rust Style Guide**: [style-guides/rust.md](../style-guides/rust.md)
- **Best Practices**: [best-practices/rust/](../best-practices/rust/)
- **Clippy Documentation**: <https://doc.rust-lang.org/clippy/>
- **Rust Book**: <https://doc.rust-lang.org/book/>
- **Rust API Guidelines**: <https://rust-lang.github.io/api-guidelines/>

## Quick Reference

| Area | Standard | Tool |
|------|----------|------|
| Linting | Deny all, warn pedantic | clippy |
| Formatting | rustfmt defaults | rustfmt |
| Testing | Unit + integration tests | cargo test |
| Documentation | Doc comments on public items | rustdoc |
| Security | cargo audit, zeroize | cargo-audit, zeroize |
| Performance | Benchmark hot paths | criterion |
| Type Safety | Leverage type system | rustc |
