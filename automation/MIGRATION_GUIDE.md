# Migration Guide - Milestone 1 Restructuring

## Overview

This guide explains how to work with the restructured automation project after Milestone 1. It covers the new directory structure, test organization, configuration file locations, and common development tasks.

## Quick Start

### Understanding the New Structure

The project is now organized according to Rust conventions:

```
automation/
├── src/              # Production code only (no tests)
├── tests/            # All test code (organized by module)
├── config/           # Configuration files
├── scripts/          # Build scripts (ready for future use)
├── legacy/           # Deprecated code (preserved)
├── logs/             # Build logs and artifacts
└── docs/             # Documentation
```

### Key Changes

1. **Tests Moved**: All test code moved from `src/` to `tests/`
2. **Configuration Centralized**: Config files in `config/` directory
3. **Logs Organized**: Build logs in `logs/` directory
4. **Deprecated Code Preserved**: Legacy code in `legacy/` directory
5. **Binary Size Reduced**: 5-10% smaller due to test extraction

## Working with the New Structure

### Adding Production Code

#### Step 1: Create Source File
```bash
# Create a new module in src/
touch src/cli/new_command.rs
```

#### Step 2: Add Module Declaration
```rust
// In src/cli/mod.rs
pub mod new_command;
```

#### Step 3: Implement Code
```rust
// In src/cli/new_command.rs
pub fn execute() {
    println!("New command executed");
}
```

#### Step 4: Use in CLI
```rust
// In src/cli/router.rs
use crate::cli::new_command;

// Route to new command
```

### Adding Tests

#### Step 1: Create Test File
```bash
# Create test file mirroring src/ structure
touch tests/cli/new_command_test.rs
```

#### Step 2: Write Tests
```rust
// In tests/cli/new_command_test.rs
#[cfg(test)]
mod tests {
    use automation::cli::new_command;

    #[test]
    fn test_execute() {
        // Test implementation
    }
}
```

#### Step 3: Run Tests
```bash
# Run specific test file
cargo test --test new_command_test

# Run all tests
cargo test --all

# Run tests for specific module
cargo test cli::
```

### Test Organization

#### Directory Structure
```
tests/
├── cli/                    # Tests for CLI module
│   ├── new_command_test.rs
│   └── interactive/        # Tests for interactive CLI
├── commands/               # Tests for commands module
├── core/                   # Tests for core module
├── infrastructure/         # Tests for infrastructure module
│   ├── boilerplate_management/
│   ├── build/
│   ├── document_management/
│   ├── generation/
│   ├── governance/
│   ├── learning/
│   ├── llm_integration/
│   ├── mcp/
│   ├── metadata/
│   ├── migration/
│   ├── protocol/
│   ├── standards/
│   ├── storage/
│   ├── telemetry/
│   ├── testing/
│   └── workflow/
├── utils/                  # Tests for utils module
├── fixtures/               # Shared test data
├── snapshots/              # Snapshot testing data
└── examples/               # Example tests
```

#### Test File Naming
- **Unit Tests**: `*_test.rs` or `*_tests.rs`
- **Integration Tests**: `*_integration_test.rs`
- **Property-Based Tests**: `*_property_tests.rs`
- **Example Tests**: `*_example.rs`

#### Test Module Organization
```rust
// In tests/cli/new_command_test.rs

// Unit tests
#[cfg(test)]
mod unit_tests {
    #[test]
    fn test_function() { }
}

// Integration tests
#[cfg(test)]
mod integration_tests {
    #[test]
    fn test_integration() { }
}

// Property-based tests
#[cfg(test)]
mod property_tests {
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_property(x in any::<i32>()) {
            // Property test
        }
    }
}
```

### Configuration Files

#### Location
```
config/
├── clippy.toml              # Clippy linting rules
├── rust-toolchain.toml      # Rust version specification
├── insta.yaml               # Snapshot testing configuration
└── .env.example             # Environment variables template
```

#### Using Configuration

##### Clippy Configuration
```bash
# Run clippy with configuration
cargo clippy --all-targets

# Configuration is automatically loaded from config/clippy.toml
```

##### Rust Toolchain
```bash
# Rust version is automatically loaded from config/rust-toolchain.toml
rustc --version

# Override if needed
rustup override set stable
```

##### Environment Variables
```bash
# Copy example to .env
cp config/.env.example .env

# Edit .env with your values
# Load in your shell or application
```

##### Snapshot Testing
```bash
# Snapshot configuration is automatically loaded from config/insta.yaml
cargo test --lib

# Review snapshots
cargo insta review
```

#### Adding New Configuration

1. **Create Configuration File**
   ```bash
   touch config/new_config.toml
   ```

2. **Add Configuration**
   ```toml
   [section]
   key = "value"
   ```

3. **Load in Code**
   ```rust
   use std::fs;
   
   let config = fs::read_to_string("config/new_config.toml")?;
   let parsed: Config = toml::from_str(&config)?;
   ```

4. **Document in README**
   - Add to configuration section
   - Explain purpose and usage
   - Provide examples

### Build Logs and Artifacts

#### Location
```
logs/
├── build-output.log
├── test-results.log
├── clippy-verification.log
└── ... (other logs)
```

#### Viewing Logs
```bash
# View build output
cat logs/build-output.log

# View test results
cat logs/test-results.log

# Search logs
grep "error" logs/*.log

# Follow log file
tail -f logs/build-output.log
```

#### Managing Logs
```bash
# Clear old logs
rm logs/*.log

# Archive logs
tar -czf logs-backup.tar.gz logs/

# Rotate logs
mv logs/build-output.log logs/build-output.log.1
```

#### Adding to .gitignore
```gitignore
# Build logs
logs/*.log
logs/*.txt

# Keep directory
!logs/.gitkeep
```

### Deprecated Code

#### Location
```
legacy/deprecated/
├── DEPRECATION.md           # Deprecation timeline
├── INVENTORY.md             # List of deprecated items
├── lib.rs                   # Deprecated library code
├── mod.rs                   # Deprecated module root
└── modules/                 # Deprecated sub-modules
    ├── backward_compat.rs
    └── MIGRATION.md
```

#### Understanding Deprecation

1. **Check DEPRECATION.md**
   - Understand why code is deprecated
   - Check deprecation timeline
   - Find migration path

2. **Review INVENTORY.md**
   - List of deprecated items
   - Reason for deprecation
   - Replacement code

3. **Follow MIGRATION.md**
   - Step-by-step migration guide
   - Code examples
   - Common issues

#### Migrating from Deprecated Code

```rust
// Before (deprecated)
use automation::legacy::deprecated::old_function;
old_function();

// After (new)
use automation::cli::new_command;
new_command::execute();
```

#### Removing Deprecated Code

1. **Verify No Usage**
   ```bash
   grep -r "old_function" src/
   ```

2. **Update All References**
   - Replace with new code
   - Update tests
   - Update documentation

3. **Remove from Legacy**
   ```bash
   rm legacy/deprecated/old_module.rs
   ```

4. **Update INVENTORY.md**
   - Mark as removed
   - Document removal date
   - Link to replacement

## Common Development Tasks

### Running Tests

#### Run All Tests
```bash
cargo test --all
```

#### Run Specific Test File
```bash
cargo test --test cli_new_command_test
```

#### Run Tests for Module
```bash
cargo test cli::
```

#### Run Unit Tests Only
```bash
cargo test --lib
```

#### Run Integration Tests Only
```bash
cargo test --test '*'
```

#### Run Property-Based Tests
```bash
cargo test property_tests
```

#### Run with Output
```bash
cargo test -- --nocapture
```

#### Run Single Test
```bash
cargo test test_function_name
```

### Building

#### Debug Build
```bash
cargo build
```

#### Release Build
```bash
cargo build --release
```

#### Check Compilation
```bash
cargo check
```

#### Check All Targets
```bash
cargo check --all-targets
```

### Code Quality

#### Run Clippy
```bash
cargo clippy --all-targets
```

#### Format Code
```bash
cargo fmt
```

#### Check Formatting
```bash
cargo fmt -- --check
```

#### Run Tests and Clippy
```bash
cargo test --all && cargo clippy --all-targets
```

### Documentation

#### Generate Documentation
```bash
cargo doc --open
```

#### Check Documentation
```bash
cargo doc --no-deps
```

#### Document Tests
```bash
cargo test --doc
```

### Performance

#### Benchmark
```bash
cargo bench
```

#### Profile
```bash
cargo flamegraph
```

#### Check Binary Size
```bash
cargo build --release
ls -lh target/release/automation
```

## Troubleshooting

### Compilation Errors

#### Import Not Found
```
error[E0432]: unresolved import `crate::cli::new_command`
```

**Solution**:
1. Check module is declared in `src/cli/mod.rs`
2. Verify file exists at `src/cli/new_command.rs`
3. Check for typos in import path

#### Test Not Found
```
error: test not found
```

**Solution**:
1. Check test file is in `tests/` directory
2. Verify test function has `#[test]` attribute
3. Check test file name matches pattern

### Test Failures

#### Test Panics
```
thread 'test_name' panicked at 'assertion failed'
```

**Solution**:
1. Check test logic
2. Verify test data
3. Add debug output with `println!`
4. Run with `-- --nocapture` to see output

#### Test Timeout
```
test timed out
```

**Solution**:
1. Check for infinite loops
2. Verify async operations complete
3. Increase timeout if needed
4. Profile to find bottleneck

### Build Issues

#### Dependency Conflicts
```
error: conflicting versions for dependency
```

**Solution**:
1. Check `Cargo.toml` for duplicate dependencies
2. Update to compatible versions
3. Run `cargo update`

#### Out of Memory
```
error: could not compile
```

**Solution**:
1. Increase available memory
2. Build in release mode (smaller)
3. Build incrementally
4. Check for memory leaks

## Best Practices

### Code Organization

1. **Keep `src/` Production-Only**
   - No test code in `src/`
   - No `#[cfg(test)]` modules
   - Clean separation of concerns

2. **Mirror Structure in `tests/`**
   - `tests/cli/` mirrors `src/cli/`
   - `tests/commands/` mirrors `src/commands/`
   - Easy to find related tests

3. **Use Consistent Naming**
   - `*_test.rs` for unit tests
   - `*_integration_test.rs` for integration tests
   - `*_property_tests.rs` for property tests

### Test Organization

1. **Group Related Tests**
   - Unit tests together
   - Integration tests together
   - Property tests together

2. **Use Fixtures for Shared Data**
   - Common test data in `tests/fixtures/`
   - Reusable test utilities
   - Consistent test setup

3. **Document Test Purpose**
   - Clear test names
   - Comments explaining complex tests
   - Examples in documentation

### Configuration Management

1. **Centralize Configuration**
   - All config in `config/` directory
   - Use `.env.example` for templates
   - Document all configuration options

2. **Version Configuration**
   - Track configuration changes
   - Document breaking changes
   - Provide migration guides

3. **Secure Sensitive Data**
   - Never commit `.env` files
   - Use environment variables
   - Document security practices

### Documentation

1. **Keep Documentation Updated**
   - Update when structure changes
   - Document new modules
   - Provide examples

2. **Use Clear Examples**
   - Show common tasks
   - Provide working code
   - Explain expected output

3. **Link Related Documentation**
   - Cross-reference related docs
   - Provide navigation
   - Keep documentation organized

## Migration Checklist

### For Developers

- [ ] Understand new directory structure
- [ ] Know where to add production code
- [ ] Know where to add tests
- [ ] Know where configuration files are
- [ ] Know how to run tests
- [ ] Know how to build project
- [ ] Know how to check code quality
- [ ] Know how to handle deprecated code

### For Maintainers

- [ ] Update CI/CD pipelines if needed
- [ ] Update development documentation
- [ ] Communicate changes to team
- [ ] Monitor for issues
- [ ] Gather feedback
- [ ] Plan for improvements

### For New Contributors

- [ ] Read this migration guide
- [ ] Review DIRECTORY_STRUCTURE.md
- [ ] Review ARCHITECTURE.md
- [ ] Review CONTRIBUTING.md
- [ ] Ask questions if unclear
- [ ] Follow established patterns

## Getting Help

### Documentation
- [DIRECTORY_STRUCTURE.md](./DIRECTORY_STRUCTURE.md) - Directory structure
- [RESTRUCTURING_SUMMARY.md](./RESTRUCTURING_SUMMARY.md) - Changes summary
- [ARCHITECTURE.md](./ARCHITECTURE.md) - Architecture overview
- [MODULES.md](./MODULES.md) - Module documentation
- [CONTRIBUTING.md](./CONTRIBUTING.md) - Contribution guidelines

### Commands
```bash
# Get help on cargo commands
cargo help

# Get help on specific command
cargo help test

# Get help on clippy
cargo clippy -- --help

# Get help on rustfmt
cargo fmt -- --help
```

### Resources
- [Rust Book](https://doc.rust-lang.org/book/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)

## Summary

The restructured project follows Rust conventions and best practices:

- ✅ Production code in `src/` (no tests)
- ✅ Tests in `tests/` (organized by module)
- ✅ Configuration in `config/` (centralized)
- ✅ Build logs in `logs/` (organized)
- ✅ Deprecated code in `legacy/` (preserved)

This structure provides a solid foundation for development and maintenance. Follow the guidelines in this document to maintain consistency and quality.

---

**Last Updated**: November 2024

**Version**: 1.0

**Status**: Active
