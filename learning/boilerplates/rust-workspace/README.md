# Rust Workspace Boilerplate

A multi-crate Rust workspace demonstrating best practices for organizing related projects.

## Features

- Workspace with shared dependencies
- Shared library crate
- CLI crate using shared library
- Unified version management
- Shared workspace dependencies

## Building

```bash
# Build all crates
cargo build --release

# Build specific crate
cargo build --release -p workspace-cli
```

## Testing

```bash
# Test all crates
cargo test

# Test specific crate
cargo test -p workspace-lib
```

## Running

```bash
cargo run -p workspace-cli -- "Hello, Workspace!"
```

## Project Structure

```
Cargo.toml                    # Workspace root
crates/
  lib/                        # Shared library
    Cargo.toml
    src/
      lib.rs
      utils.rs
  cli/                        # CLI application
    Cargo.toml
    src/
      main.rs
README.md                     # This file
```

## Key Patterns

1. **Workspace Root**: Defines shared dependencies and metadata
2. **Shared Dependencies**: All crates use same versions
3. **Inter-crate Dependencies**: CLI depends on lib
4. **Unified Configuration**: Version, edition, authors shared

## Adding New Crates

1. Create new directory in `crates/`
2. Run `cargo new --lib crates/new-crate`
3. Add to `members` in root Cargo.toml
4. Add dependencies to workspace.dependencies

## Dependencies

All dependencies are defined in workspace root and shared across crates.

## License

MIT
