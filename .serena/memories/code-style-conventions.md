# Code Style and Conventions

## Rust Conventions

### Formatting (rustfmt.toml)
- **Edition**: 2021
- **Max Width**: 100 characters
- **Tabs**: Spaces (4 spaces per indent)
- **Newline Style**: Auto

### Naming
- **Modules**: `snake_case`
- **Types/Structs/Enums**: `PascalCase`
- **Functions/Methods**: `snake_case`
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Variables**: `snake_case`
- **Booleans**: Prefix with `is_`, `has_`, `can_`, `should_`

### Quality Standards
1. **Zero Warnings**: `cargo clippy -- -D warnings`
2. **Type Safety**: Avoid `as any`, use proper error types
3. **Memory Safety**: No unnecessary `unsafe`
4. **Coverage**: 80%+ for business logic

### Clippy Rules
- Pedantic level enforced
- Nursery checks enabled
- Cognitive complexity limit: 15
- Missing docs enforced on public APIs

### Error Handling
- Use `thiserror` for error types
- Use `anyhow` for application errors
- Provide actionable recovery suggestions
- Type-discriminate I/O errors

### Module Organization
```rust
// Standard import order
use std::...;       // Standard library
use external_crate; // External crates
use crate::...;     // Internal modules
```

## Architecture Patterns

### DDD Structure (RiceGrep)
```
src/
├── domain/         # Business logic, entities, value objects
├── application/    # Use cases, services, ports
├── infrastructure/ # Repository implementations
└── bin/            # Entry points (CLI, MCP)
```

### Layers
1. **Domain**: Pure business logic, no external dependencies
2. **Application**: Orchestration, use cases
3. **Infrastructure**: External integrations (DB, files, network)

## Documentation
- All public APIs must have doc comments
- Include examples in doc comments
- Document error conditions
- Link to relevant specs

## Testing
- Unit tests: Colocated with source
- Integration tests: `tests/` directory
- Property tests: Use `proptest` for invariants
- Follow Arrange-Act-Assert pattern

## File Conventions
- **Config files**: YAML preferred
- **Resource files**: `kebab-case`
- **Database columns**: `snake_case`
