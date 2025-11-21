# Rust Library Boilerplate

A Rust library demonstrating best practices for public APIs, documentation, and testing.

## Features

- Well-documented public API with doc comments
- Error handling with thiserror
- Optional feature flags (serde support)
- Example usage in examples/ directory
- Comprehensive unit tests
- Proper module organization

## Building

```bash
cargo build --release
```

## Testing

```bash
cargo test
```

## Documentation

Generate and view documentation:

```bash
cargo doc --open
```

## Running Examples

```bash
cargo run --example basic_usage
```

## Project Structure

```
src/
  lib.rs            # Library root with public API
  error.rs          # Error types
  processor.rs      # Core functionality
examples/
  basic_usage.rs    # Usage example
Cargo.toml          # Project configuration
README.md           # This file
```

## Key Patterns

1. **Public API**: Clear, well-documented public interface
2. **Error Handling**: Custom error types with thiserror
3. **Feature Flags**: Optional dependencies (serde)
4. **Documentation**: Doc comments with examples
5. **Testing**: Unit tests co-located with code
6. **Examples**: Runnable examples demonstrating usage

## Publishing to crates.io

1. Update version in Cargo.toml
2. Update CHANGELOG.md
3. Run `cargo publish --dry-run`
4. Run `cargo publish`

## Dependencies

- **thiserror**: Structured error types
- **serde** (optional): Serialization support

## License

MIT
