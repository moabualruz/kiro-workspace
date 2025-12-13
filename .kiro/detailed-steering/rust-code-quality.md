---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/tests/**/*.rs', '**/benches/**/*.rs']
---

# Rust Code Quality

**Purpose**: Rust-specific code quality standards, compiler/linter configuration, and idiomatic patterns. Applies to all Rust code in the workspace.

## Core Principles

Memory safety first (leverage compile-time guarantees). Type safety over convenience (`Result<T, E>`, explicit error types). Zero warnings policy (fix or suppress with justification). Idiomatic Rust (pattern matching, iterators, `?` operator). Explicit over implicit (clear intent, type-driven design).

## Configuration

**Cargo.toml Lints**:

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

**Clippy Suppressions**: Only with explicit justification

```rust
#[allow(clippy::module_name_repetitions)]
// Naming convention requires this pattern for clarity
pub struct ConfigConfig { ... }
```

## Standards

| Category | Convention | Example |
|----------|-----------|---------|
| **Variables/Functions** | `snake_case` | `config_path`, `load_config()` |
| **Types/Traits** | `PascalCase` | `ConfigManager`, `Configurable` |
| **Constants** | `UPPER_SNAKE_CASE` | `MAX_RETRIES` |
| **Modules** | `snake_case` | `config_manager` |
| **Lifetimes** | `'lowercase` | `'a`, `'static` |
| **Type Parameters** | `PascalCase` | `T`, `E` |

## Error Handling

**Use `Result<T, E>` with `thiserror`**:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("File not found: {0}")]
    NotFound(String),
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
}

pub fn load_config(path: &str) -> Result<Config, ConfigError> { }
```

**Never `unwrap()` in Library Code**:

```rust
// ✓ Good: Propagate with ?
pub fn process(input: &str) -> Result<Output, ProcessError> {
    let parsed = parse(input)?;
    Ok(Output::new(parsed))
}

// ✗ Bad: unwrap() in library
pub fn process(input: &str) -> Output {
    parse(input).unwrap()  // Panics on error
}
```

## Patterns

**Result Propagation**:

```rust
pub fn process(input: &str) -> Result<Output, Error> {
    let parsed = parse(input)?;
    let validated = validate(&parsed)?;
    Ok(Output::new(validated))
}
```

**Pattern Matching**:

```rust
match result {
    Ok(value) => println!("Success: {}", value),
    Err(e) => eprintln!("Error: {}", e),
}
```

**Iterator Chains**:

```rust
let results: Vec<_> = items
    .iter()
    .filter(|item| item.is_valid())
    .map(|item| process(item))
    .collect();
```

## Testing

**Organization**: Unit tests in same file as code
**Naming**: Descriptive test names (`test_validate_project_name_accepts_valid_names`)
**Coverage**: All public APIs, both success and error paths, 80%+ coverage

## Documentation

**Doc Comments for Public Items**:

```rust
/// Loads configuration from the specified file.
///
/// # Arguments
/// * `path` - Path to the configuration file
///
/// # Errors
/// Returns `ConfigError::NotFound` if file doesn't exist.
///
/// # Example
/// ```
/// let config = load_config("config.yaml")?;
/// ```
pub fn load_config(path: &str) -> Result<Config, ConfigError> { }
```

**Inline Comments**: Explain *why*, not *what*

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Compiler Warnings** | Deny all; fix or suppress with justification | All code; enforce in CI |
| **Clippy Lints** | `all = "deny"`, `pedantic = "warn"` | All code; enforce in CI |
| **Error Types** | Explicit `Result<T, E>` with `thiserror` | All fallible operations |
| **Unwrap** | Never in library code; only in tests/binaries | Library: forbidden; tests: acceptable |
| **Tests** | All public APIs; both success and error paths | All public APIs |
| **Doc Comments** | Required for all public items | All public types/functions |

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "rust", "cargo", "clippy", "rustfmt", "memory safety", "Result", "thiserror", "unwrap", "panic"

**Rust Enforcement**:

- Enforce zero warnings policy with clippy
- Recommend `Result<T, E>` over panicking
- Use `getDiagnostics` for Rust compiler errors
- Validate memory safety patterns

## Conditional Loading

**Always Load**: When working with Rust code, CLI tools, systems programming

**Load When Needed** (trigger keywords in parentheses):

- **CLI Patterns** (CLI, command line, clap): [rust-cli-patterns.md](./rust-cli-patterns.md)
- **Memory Safety** (unsafe, memory, safety): [rust-memory-safety.md](./rust-memory-safety.md)
- **Module Organization** (modules, crate structure): [rust-module-organization.md](./rust-module-organization.md)
- **Quality** (testing, coverage, quality): [quality-standards.md](./quality-standards.md)

## See Also

**Best Practices**: [Rust Code Quality Guide](../../learning/best-practices/rust/) | [Memory Safety Steering](./rust-memory-safety.md) | [Architecture Standards](./architecture-standards.md) | [Quality Standards](./quality-standards.md) | [Language Steering](./language-steering.md)
