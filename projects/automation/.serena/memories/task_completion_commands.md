# Commands to Run When a Task is Completed

After implementing a feature, fixing a bug, or making any code changes, run these commands in order:

## 1. Format Code
```bash
cargo fmt
```
Ensures consistent code formatting according to `rustfmt.toml`.

## 2. Run Linter
```bash
cargo clippy
```
Checks for code quality issues and potential bugs. Fix any warnings/errors.

## 3. Run Tests
```bash
cargo test
```
Runs all unit tests, integration tests, and snapshot tests. Ensure all pass.

## 4. Build Release
```bash
cargo build --release
```
Verifies that the code compiles in release mode without warnings.

## 5. Generate Documentation
```bash
cargo doc
```
Updates the documentation for any public APIs.

## Full Validation Pipeline
```bash
cargo fmt && cargo clippy && cargo test && cargo build --release && cargo doc
```

## Snapshot Testing
If snapshot tests are affected:
```bash
# Review changes
cargo insta review

# Accept changes (after review)
cargo insta accept
```

## Benchmarking (if performance-critical)
```bash
cargo bench
```
Run benchmarks to ensure no performance regressions.

## Windows-Specific Notes
- Use `&&` for command chaining on Windows PowerShell
- Ensure `cargo` is in PATH
- For CI/CD, use the same commands as they work cross-platform

## What Each Command Does
- **cargo fmt**: Formats Rust code according to project style
- **cargo clippy**: Lints code for quality and potential issues
- **cargo test**: Runs all tests (unit, integration, doc tests)
- **cargo build --release**: Optimized build for production
- **cargo doc**: Generates HTML documentation from doc comments

## Failure Handling
If any command fails:
1. Fix the issues
2. Re-run the failed command
3. Continue with remaining commands
4. Do not commit until all pass

## CI/CD Integration
These commands should be run in CI/CD pipelines before merging.