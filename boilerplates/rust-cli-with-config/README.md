# CLI with Configuration Boilerplate

A CLI application demonstrating configuration file support with TOML.

## Features

- TOML configuration file support
- Command-line argument parsing
- Configuration validation
- Default configuration fallback

## Building

```bash
cargo build --release
```

## Running

```bash
# With default config
cargo run

# With custom config file
cargo run -- --config config.toml --verbose
```

## Configuration File

Create `config.toml`:

```toml
[app]
name = "my-app"
version = "1.0.0"
debug = true
```

## Key Patterns

1. **Configuration Struct**: Serde-based config
2. **File Loading**: TOML parsing
3. **Defaults**: Fallback configuration
4. **Validation**: Config validation logic
