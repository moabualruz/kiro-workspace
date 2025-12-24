# Code Style and Conventions

## Rust Edition and Version
- **Edition**: 2021
- **Minimum Version**: Rust 1.70+

## Formatting (rustfmt)
Configuration in `rustfmt.toml`:
- **max_width**: 100 characters
- **tab_spaces**: 4
- **hard_tabs**: false (use spaces)
- **newline_style**: Unix
- **reorder_imports**: true
- **reorder_modules**: true
- **merge_derives**: true
- **use_field_init_shorthand**: true
- **use_try_shorthand**: true
- **remove_nested_parens**: true
- **match_arm_leading_pipes**: "Never"
- **match_block_trailing_comma**: true

## Linting (Clippy)
Configuration in `Cargo.toml`:
- **warnings**: "deny"
- **unsafe_code**: "forbid"
- **unused_imports**: "deny"
- **unused_variables**: "deny"
- **dead_code**: "deny"
- **all**: "deny" (clippy)
- **pedantic**: "warn" (clippy)

## Naming Conventions
- **Modules**: snake_case (e.g., `application_service.rs`)
- **Functions**: snake_case (e.g., `run_command`)
- **Structs/Enums**: PascalCase (e.g., `CommandBus`)
- **Fields**: snake_case (e.g., `command_name`)
- **Constants**: SCREAMING_SNAKE_CASE
- **Traits**: PascalCase ending with trait name (e.g., `CommandHandler`)

## Code Organization
- **Modular Architecture**: Clear separation between application, cli, core layers
- **Error Handling**: Use `anyhow` for application errors, `thiserror` for library errors
- **Async/Await**: Use tokio for async operations
- **Serialization**: Use serde for JSON/YAML/TOML
- **CLI**: Use clap with derive macros

## Documentation
- **Public APIs**: Document with `///` comments
- **Examples**: Include code examples where helpful
- **Links**: Reference related functions/structs

## Testing
- **Unit Tests**: In same file as code, in `#[cfg(test)]` module
- **Integration Tests**: In `tests/` directory
- **Snapshot Testing**: Use `insta` for CLI output and file generation
- **Property Testing**: Use `proptest` for complex logic
- **Benchmarking**: Use `criterion` for performance tests

## Patterns and Idioms
- **Error Propagation**: Use `?` operator for early returns
- **Result Types**: Prefer `Result<T, Error>` over panics
- **Ownership**: Follow Rust ownership principles
- **Borrowing**: Use references where possible
- **Lifetimes**: Explicit when needed
- **Traits**: Use for polymorphism
- **Generics**: When appropriate for type safety
- **Async Traits**: Use `async-trait` crate

## File Structure
- **lib.rs**: Library interface
- **main.rs**: Binary entry point
- **mod.rs**: Module declarations
- **Tests**: Co-located with code in `#[cfg(test)]` modules

## Dependencies
- **Minimal**: Only include what's needed
- **Versioning**: Use compatible version ranges
- **Features**: Use cargo features for optional dependencies
- **Workspace**: Share dependencies where possible

## Security
- **Unsafe Code**: Forbidden (lint level forbid)
- **Input Validation**: Validate all inputs
- **Secrets**: Never hardcode, use environment variables
- **File Operations**: Safe path handling
- **Network**: Use HTTPS, validate certificates

## Performance
- **Zero-Cost Abstractions**: Use Rust's zero-cost abstractions
- **Memory Management**: Efficient allocation patterns
- **Async**: Non-blocking I/O
- **Benchmarking**: Regular performance testing