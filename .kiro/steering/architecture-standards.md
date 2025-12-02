---
inclusion: always
---

# Architecture Standards Steering

**Purpose**: High-level guidance for architecture patterns, workspace organization, and system design standards. For comprehensive details, see [Architecture Standards Guide](../../knowledge-base/architecture/).

---

## Core Principles

1. **Project Isolation by Default**: Each project under `/projects/` is completely independent; shared resources only created when explicitly requested.
2. **Metadata-Driven Design**: Use metadata and configuration as source of truth; avoid implicit assumptions and magic behavior.
3. **Deterministic Generation**: All code generation must be reproducible. Same input → identical output, always.
4. **Governance Enforcement**: Enforce workspace rules consistently; make all constraints explicit and auditable.
5. **Rust-First Implementation**: Leverage Rust's type system, ownership model, and performance for core tools.

---

## Workspace Organization

### Project Structure

All projects live in `/projects/` with complete independence:

```
/projects/
├── ricecoder/              # Main RiceCoder project
│   ├── src/
│   ├── tests/
│   ├── Cargo.toml
│   └── .kiro/specs/        # Project-specific specs
├── other-project/
│   └── ...
```

**Rules**:
- Each project has its own `Cargo.toml`, `package.json`, or equivalent
- No implicit dependencies between projects
- Each project has its own `.kiro/specs/` directory
- Cross-project dependencies must be explicitly documented in project README

### Shared Resources

Shared resources live in `/shared/` and are **opt-in only**:

```
/shared/
├── README.md               # Explains what's shared and why
├── common-types/           # Shared type definitions
├── utilities/              # Reusable utility functions
└── templates/              # Shared code templates
```

**Rules**:
- Only create shared resources when explicitly requested
- Document all sharing decisions in `/shared/README.md`
- Shared code must be language-agnostic or clearly marked for specific languages
- Shared resources must not create circular dependencies

---

## Module Organization (Rust)

### Standard Module Structure

```
src/
├── lib.rs                  # Root module; re-exports public API
├── mod.rs                  # (if using src/mod.rs pattern)
├── domain/
│   ├── mod.rs              # Re-exports domain types
│   ├── entity.rs
│   ├── value_object.rs
│   └── aggregate.rs
├── application/
│   ├── mod.rs              # Re-exports application types
│   ├── service.rs
│   └── dto.rs
├── infrastructure/
│   ├── mod.rs              # Re-exports infrastructure types
│   ├── persistence.rs
│   └── config.rs
├── interfaces/
│   ├── mod.rs              # Re-exports interface types
│   ├── cli.rs
│   └── api.rs
└── utils/
    ├── mod.rs              # Re-exports utility types
    └── helpers.rs
```

### Module Re-export Pattern

Every module must re-export its public types in `mod.rs`:

```rust
// src/domain/mod.rs
pub use self::entity::Entity;
pub use self::value_object::ValueObject;
pub use self::aggregate::Aggregate;

mod entity;
mod value_object;
mod aggregate;
```

**Benefits**:
- Clean public API surface
- Clear visibility boundaries
- Easier refactoring (move implementation without changing imports)
- Reduces import complexity for consumers

### Public API Design

Root `lib.rs` should re-export only the public API:

```rust
// src/lib.rs
pub use crate::domain::{Entity, ValueObject};
pub use crate::application::Service;

mod domain;
mod application;
mod infrastructure;
mod interfaces;
mod utils;
```

**Rules**:
- Only re-export types that are part of the public API
- Keep internal modules private
- Document public types with doc comments
- Use `#![warn(missing_docs)]` to enforce documentation

---

## Code Generation

### Deterministic Output

All code generation must be reproducible:

```rust
// ✓ Good: Same input always produces identical output
fn generate_code(name: &str, fields: &[Field]) -> String {
    // Deterministic: no timestamps, no random data
    // Sorted output: consistent ordering
}

// ✗ Bad: Non-deterministic output
fn generate_code(name: &str) -> String {
    format!("// Generated at {}", chrono::Local::now())
}
```

**Rules**:
- No timestamps in generated code
- No random data or UUIDs
- Sort collections before generating output
- Use consistent formatting (same indentation, line endings)

### Name Case Variations

Support all common name case variations:

```rust
pub struct NameVariations {
    pub pascal_case: String,    // MyProject
    pub camel_case: String,     // myProject
    pub snake_case: String,     // my_project
    pub kebab_case: String,     // my-project
    pub upper_case: String,     // MY_PROJECT
}

impl NameVariations {
    pub fn from_input(input: &str) -> Self {
        // Convert input to all variations
        // Handle edge cases (numbers, special chars)
    }
}
```

**Usage**:
- Accept user input in any case
- Normalize to canonical form
- Provide all variations for template substitution

---

## Configuration and Metadata

### Configuration Hierarchy

Configuration is loaded in priority order (highest to lowest):

1. **Runtime overrides** (CLI flags, environment variables)
2. **Project-level config** (`.ricecoder/config.yaml` or `Cargo.toml`)
3. **User-level config** (`~/.ricecoder/config.yaml`)
4. **Built-in defaults** (hardcoded in application)

### Configuration Format

Use YAML for human-readable configuration:

```yaml
# .ricecoder/config.yaml
project:
  name: ricecoder
  version: 0.1.0
  
features:
  tui:
    enabled: true
    theme: dracula
  
  agents:
    - name: chat
      enabled: true
    - name: diff
      enabled: true
```

**Rules**:
- Use YAML for configuration files
- Provide schema validation
- Support environment variable substitution (`${VAR_NAME}`)
- Document all configuration options

---

## Error Handling and Validation

### Explicit Error Types

Use explicit error types with context:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("Project not found: {0}")]
    NotFound(String),
    
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

**Rules**:
- Never use generic `String` errors in public APIs
- Never use `anyhow::Error` in library code
- Include context in error messages
- Use `thiserror` crate for error definitions

### Input Validation

Validate all external input:

```rust
pub fn validate_project_name(name: &str) -> Result<(), ValidationError> {
    if name.is_empty() {
        return Err(ValidationError::Empty);
    }
    if !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        return Err(ValidationError::InvalidCharacters);
    }
    Ok(())
}
```

**Rules**:
- Validate at system boundaries (CLI, API, file I/O)
- Use allowlists for valid characters/patterns
- Provide clear error messages
- Never trust external input

---

## Dependency Management

### Dependency Boundaries

Respect layered architecture boundaries:

```
Interfaces (CLI, API) → Application → Domain
                    ↓
            Infrastructure (optional)
```

**Rules**:
- Domain layer has no external dependencies (except std)
- Application layer depends on domain only
- Infrastructure layer can depend on domain and application
- Interfaces layer can depend on all layers
- Never create circular dependencies

### Crate Organization

For multi-crate projects:

```
Cargo.toml (workspace)
├── crates/
│   ├── domain/
│   ├── application/
│   ├── infrastructure/
│   └── interfaces/
```

**Rules**:
- Use workspace for multi-crate projects
- Each crate has a single responsibility
- Crates depend on lower layers only
- Use path dependencies for workspace crates

---

## Testing Architecture

### Test Organization

```
src/
├── lib.rs
└── module.rs

tests/
├── integration_tests.rs    # Integration tests
└── fixtures/
    └── sample_data.rs      # Test fixtures
```

**Rules**:
- Unit tests live in `src/` (same file as code)
- Integration tests live in `tests/`
- Use `#[cfg(test)]` for test-only code
- Organize fixtures in `tests/fixtures/`

### Test Naming

```rust
#[test]
fn test_validate_project_name_accepts_valid_names() {
    // Test name describes what is being tested
}

#[test]
fn test_validate_project_name_rejects_empty_string() {
    // Test name describes the specific case
}
```

**Rules**:
- Test names describe the behavior being tested
- Use `test_<function>_<scenario>` pattern
- One assertion per test (or related assertions)
- Use descriptive variable names

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Project Structure** | `/projects/` for all project code; each project is independent | [Architecture Guide - Projects](../../knowledge-base/architecture/#project-structure) |
| **Shared Resources** | `/shared/` for opt-in sharing only | [Architecture Guide - Sharing](../../knowledge-base/architecture/#shared-resources) |
| **Code Generation** | Deterministic, reproducible output; support all name case variations | [Architecture Guide - Generation](../../knowledge-base/architecture/#code-generation) |
| **Module Organization** | Re-export public types in `mod.rs`; clean public APIs | [Architecture Guide - Modules](../../knowledge-base/architecture/#module-organization) |
| **Error Handling** | Explicit error types with `thiserror`; no generic `String` errors | [Architecture Guide - Errors](../../knowledge-base/architecture/#error-handling) |
| **Configuration** | YAML format; runtime → project → user → defaults hierarchy | [Architecture Guide - Configuration](../../knowledge-base/architecture/#configuration) |

---

## See Also

- **Architecture Patterns**: [knowledge-base/architecture/](../../knowledge-base/architecture/) - Comprehensive patterns and examples
- **API Design**: [best-practices/api-design/](../../best-practices/api-design/) - API design patterns
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards
- **Agent Architecture**: [.kiro/steering/agent-architecture.md](./agent-architecture.md) - Agent design patterns
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Workspace organization
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Quality enforcement

---

**For detailed guidance, examples, implementation details, and best practices, see the [Architecture Standards Guide](../../knowledge-base/architecture/).**
