# Test Reorganization Plan

## Problem

**398 files** in `src/` contain embedded test code using `#[cfg(test)]` modules, which causes:

- Test code compiled into library binary (increases size)
- Unclear separation between production and test code
- Difficulty in managing test dependencies
- Test code potentially accessible in production builds
- Violates Rust best practices for test organization

## Solution

Extract all `#[cfg(test)]` modules from production code and move them to `tests/` directory.

## Scope

**Total files with embedded tests: 398**

### Categories

- **Build**: 5 files
- **CLI**: 20 files (including interactive)
- **Commands**: 7 files
- **Core**: 6 files
- **Document Management**: 11 files
- **Generation**: 15 files
- **Governance**: 15 files
- **Learning**: 30+ files
- **LLM Integration**: 10 files
- **MCP**: 2 files
- **Metadata**: 20 files
- **Migration**: 3 files
- **Protocol**: 16 files
- **Standards**: 50+ files
- **Storage**: 4 files
- **Telemetry**: 5 files
- **Testing**: 9 files
- **Workflow**: 50+ files

### Dedicated Test Files (to move as-is)

- `src/cli/interactive/cli_integration_tests.rs`
- `src/cli/interactive/orchestrator_tests.rs`
- `src/cli/interactive/property_based_tests.rs`
- `src/core/tests.rs`
- `src/document_management/generation_integration_tests.rs`
- `src/document_management/integration_tests.rs`
- `src/document_management/metadata_tests.rs`
- `src/document_management/monitoring_tests.rs`
- `src/document_management/property_tests.rs`
- `src/document_management/security_tests.rs`
- `src/document_management/test_fixtures.rs`
- `src/generation/template_test_executor.rs`
- `src/generation/template_test_reporting.rs`
- `src/generation/template_testing.rs`
- `src/governance/isolation_tests.rs`
- `src/governance/rules_tests.rs`
- `src/governance/steering_tests.rs`
- `src/learning/pattern_extraction/test_utils.rs`
- `src/metadata/backup_recovery_integration_tests.rs`
- `src/metadata/recovery_testing.rs`
- `src/metadata/tests.rs`

### Embedded Test Modules (to extract)

- **348 files** with `#[cfg(test)] mod tests { ... }` blocks
- Extract test modules and create separate test files in `tests/`
- Keep production code clean

## Implementation Strategy

### Phase 1: Dedicated Test Files (21 files)

Move complete test files to `tests/` directory:

```
src/cli/interactive/cli_integration_tests.rs → tests/cli/interactive/cli_integration_tests.rs
src/core/tests.rs → tests/core/tests.rs
... (19 more files)
```

### Phase 2: Extract Embedded Tests (348 files)

For each file with `#[cfg(test)]` module:

1. Extract the test module code
2. Create corresponding test file in `tests/`
3. Remove `#[cfg(test)]` block from source file
4. Update imports in test file to use `workspace_tools` crate

**Example:**

```rust
// Before: src/workflow/validation.rs
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validation() { ... }
}

// After: src/workflow/validation.rs
// (test module removed)

// New: tests/workflow/validation_tests.rs
use workspace_tools::workflow::validation::*;

#[test]
fn test_validation() { ... }
```

### Phase 3: Test Organization in `tests/`

```
tests/
├── common/
│   ├── fixtures.rs
│   ├── helpers.rs
│   └── mod.rs
├── build/
│   ├── executor_tests.rs
│   ├── metrics_tests.rs
│   └── mod.rs
├── cli/
│   ├── interactive/
│   │   ├── cli_integration_tests.rs
│   │   ├── orchestrator_tests.rs
│   │   └── mod.rs
│   └── mod.rs
├── core/
│   ├── tests.rs
│   └── mod.rs
├── document_management/
│   ├── generation_integration_tests.rs
│   ├── integration_tests.rs
│   └── mod.rs
... (more modules)
└── lib.rs (optional, for shared test utilities)
```

### Phase 4: Update Cargo.toml

```toml
[lib]
name = "workspace_tools"
path = "src/lib.rs"

[[bin]]
name = "wst"
path = "src/main.rs"

# Integration tests are auto-discovered in tests/ directory
```

### Phase 5: Verification

1. Run `cargo test` - all tests should pass
2. Run `cargo build --release` - verify binary size reduction
3. Run `cargo clippy` - verify no warnings
4. Update CI/CD pipelines

## Benefits

✅ **Reduced Binary Size**: Test code not compiled into release builds
✅ **Clear Separation**: Production code is clean and focused
✅ **Better Organization**: Tests grouped by module in `tests/`
✅ **Follows Best Practices**: Aligns with Rust conventions
✅ **Easier Maintenance**: Test changes don't affect production code
✅ **Faster Compilation**: Production builds skip test compilation
✅ **Better IDE Support**: Clear distinction between code and tests

## Estimated Effort

- **Phase 1**: 1-2 hours (21 files)
- **Phase 2**: 8-12 hours (348 files - can be automated)
- **Phase 3**: 2-3 hours (organization and structure)
- **Phase 4**: 1 hour (Cargo.toml updates)
- **Phase 5**: 1-2 hours (verification and CI/CD)

**Total: 13-20 hours** (can be reduced with automation scripts)

## Automation Opportunity

Create a script to:

1. Find all `#[cfg(test)]` blocks
2. Extract test code
3. Create corresponding test files
4. Update imports automatically
5. Remove test blocks from source files

This could reduce Phase 2 from 8-12 hours to 1-2 hours.
