# Complex CLI Boilerplate

A modular Rust CLI application demonstrating advanced patterns including subcommands, structured logging, and configuration management.

## Features

- Modular command architecture with separate command modules
- Structured logging with tracing
- Configuration file support (TOML)
- Error handling with thiserror
- Async/await with tokio
- Progress indicators with indicatif
- Colored output

## Building

```bash
cargo build --release
```

## Running

```bash
# Create a resource
./target/release/complex-cli create my-resource --description "A test resource"

# List resources
./target/release/complex-cli list --sort desc

# Delete a resource
./target/release/complex-cli delete resource-id --force

# With verbose output
./target/release/complex-cli --verbose create test

# Help
./target/release/complex-cli --help
./target/release/complex-cli create --help
```

## Testing

```bash
cargo test
```

## Project Structure

```
src/
  main.rs           # Entry point
  cli.rs            # CLI argument definitions
  commands/         # Command implementations
    mod.rs
    create.rs
    list.rs
    delete.rs
  config.rs         # Configuration management
  error.rs          # Error types
Cargo.toml          # Project configuration
README.md           # This file
```

## Key Patterns

1. **Modular Commands**: Each command is a separate module with its own struct
2. **Async Execution**: Commands use async/await for concurrent operations
3. **Structured Logging**: Uses tracing for structured, filterable logging
4. **Error Handling**: Custom error types with thiserror
5. **Configuration**: TOML-based configuration support

## Environment Variables

Control logging with:

```bash
RUST_LOG=debug ./target/release/complex-cli create test
RUST_LOG=complex_cli=trace ./target/release/complex-cli list
```

## Next Steps

- Add database integration
- Implement plugin system
- Add interactive prompts with dialoguer
- Add shell completion generation
- Add metrics collection
- Add distributed tracing

## Dependencies

- **clap**: Command-line argument parsing
- **anyhow**: Flexible error handling
- **thiserror**: Structured error types
- **tokio**: Async runtime
- **serde**: Serialization framework
- **toml**: TOML configuration parsing
- **tracing**: Structured logging
- **colored**: Colored terminal output
- **indicatif**: Progress bars
