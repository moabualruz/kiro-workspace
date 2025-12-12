# Simple CLI Boilerplate

A minimal Rust CLI application demonstrating basic patterns with clap v4 derive macros.

## Features

- Command-line argument parsing with clap v4
- Error handling with anyhow
- Colored output with the colored crate
- Basic unit tests

## Building

```bash
cargo build --release
```

## Running

```bash
# Basic usage
./target/release/simple-cli Alice

# With options
./target/release/simple-cli Bob --count 3 --verbose

# Help
./target/release/simple-cli --help
```

## Testing

```bash
cargo test
```

## Project Structure

```
src/
  main.rs          # Main entry point with CLI parsing
Cargo.toml         # Project configuration
README.md          # This file
```

## Key Patterns

1. **Clap Derive Macros**: Uses `#[derive(Parser)]` for clean CLI definitions
2. **Error Handling**: Uses `anyhow::Result` for ergonomic error handling
3. **Colored Output**: Demonstrates colored terminal output
4. **Unit Tests**: Includes tests for argument parsing

## Next Steps

- Add more subcommands using `#[command(subcommand)]`
- Implement actual business logic
- Add configuration file support
- Add logging with the `tracing` crate
- Add async operations with tokio

## Dependencies

- **clap**: Command-line argument parsing
- **anyhow**: Flexible error handling
- **tokio**: Async runtime (included for future use)
- **colored**: Colored terminal output
