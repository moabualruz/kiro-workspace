# Development Commands

## Build & Test (Rust - RiceCoder/RiceGrep)

### Building
```bash
# Build all crates (from projects/ricecoder)
cargo build

# Build release
cargo build --release

# Build specific crate
cargo build -p ricegrep
cargo build -p ricecoder-cli

# Build with all features
cargo build --all-features
```

### Testing
```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p ricegrep

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run property-based tests
cargo test --lib -- proptest
```

### Code Quality
```bash
# Format code
cargo fmt --all

# Check formatting
cargo fmt --all -- --check

# Run Clippy linter
cargo clippy --all-targets --all-features -- -D warnings

# Run Clippy with fixes
cargo clippy --fix --all-targets
```

### Running Binaries
```bash
# Run ricecoder CLI
cargo run --bin ricecoder

# Run ricegrep
cargo run --bin ricegrep -- search "pattern" .

# Run ricegrep MCP server
cargo run --bin ricegrep -- mcp
```

## Windows-Specific Commands

### Shell Commands (PowerShell)
```powershell
# List directory
Get-ChildItem (or ls/dir)

# Find files
Get-ChildItem -Recurse -Filter "*.rs"

# Search in files (use ripgrep if available)
rg "pattern" .
```

### Environment
```powershell
# Set environment variable
$env:RUST_LOG = "debug"

# View variable
echo $env:RUST_LOG
```

## Git Commands
```bash
# Standard workflow
git status
git add .
git commit -m "feat: description"
git push

# Branch naming
git checkout -b feature/feature-name
git checkout -b bugfix/fix-name
```

## Documentation
```bash
# Generate docs
cargo doc --no-deps

# Generate and open docs
cargo doc --open --no-deps
```

## Performance
```bash
# Run benchmarks
cargo bench

# Profile with release
cargo build --release
```
