# Suggested Commands for Development

## Building
```bash
# Debug build
cargo build

# Release build
cargo build --release

# Build with verbose output
cargo build --verbose
```

## Testing
```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Run snapshot tests (insta)
cargo test

# Review snapshot changes
cargo insta review

# Accept snapshot changes
cargo insta accept
```

## Linting
```bash
# Run clippy
cargo clippy

# Run clippy with auto-fix
cargo clippy --fix

# Run clippy on specific target
cargo clippy --bin wst
```

## Formatting
```bash
# Format code
cargo fmt

# Check formatting
cargo fmt --check
```

## Running
```bash
# Run the binary
cargo run

# Run with arguments
cargo run -- [args]

# Run release version
cargo run --release -- [args]
```

## Benchmarking
```bash
# Run benchmarks
cargo bench

# Run specific benchmark
cargo bench bench_name
```

## Documentation
```bash
# Generate docs
cargo doc

# Open docs in browser
cargo doc --open
```

## Windows-Specific Commands
```powershell
# List files (instead of ls)
dir

# Change directory
cd path

# Make directory
mkdir path

# Remove file
del file

# Copy file
copy source dest

# Move file
move source dest
```

## When Task is Completed
After implementing a feature or fixing a bug:
1. `cargo fmt` - Format the code
2. `cargo clippy` - Run linter and fix issues
3. `cargo test` - Run all tests
4. `cargo build --release` - Ensure release build works
5. `cargo doc` - Update documentation

## CI/CD Commands
```bash
# Full validation pipeline
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release
```

## Development Workflow
```bash
# Start development
cargo build

# Make changes...

# Validate
cargo fmt
cargo clippy
cargo test

# Run interactively
cargo run
```