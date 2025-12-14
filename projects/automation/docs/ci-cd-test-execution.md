# CI/CD Test Execution and Coverage

## Overview

This document describes the test execution strategy and how tests are run in the CI/CD pipeline.

## Test Types

### 1. Unit Tests

**Purpose**: Test individual functions and modules in isolation

**Location**: `automation/src/` (inline with `#[cfg(test)]` modules) and `automation/tests/`

**Example**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
    }
}
```

**Execution**:
```bash
cargo test --lib
```

**Coverage Target**: 80%+ of public API

### 2. Integration Tests

**Purpose**: Test interactions between modules and components

**Location**: `automation/tests/`

**Example**:
```rust
// tests/integration_test.rs
#[test]
fn test_end_to_end_workflow() {
    // Test complete workflow
}
```

**Execution**:
```bash
cargo test --test '*'
```

**Coverage Target**: 60%+ of critical paths

### 3. Property-Based Tests

**Purpose**: Verify properties hold across many randomly generated inputs

**Location**: `automation/tests/` (files ending with `_property_tests.rs`)

**Example**:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn prop_formatting_is_idempotent(input in ".*") {
        // Property test
    }
}
```

**Frameworks**:
- **proptest**: Property-based testing with shrinking
- **quickcheck**: Alternative property-based testing framework

**Execution**:
```bash
cargo test --all
```

**Configuration**:
- **Minimum iterations**: 100+ per property
- **Shrinking**: Automatic reduction of failing cases
- **Seed**: Reproducible with `PROPTEST_REGRESSIONS`

### 4. Benchmarks

**Purpose**: Track performance characteristics and detect regressions

**Location**: `automation/benches/`

**Example**:
```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_function(c: &mut Criterion) {
    c.bench_function("my_function", |b| {
        b.iter(|| my_function(black_box(42)))
    });
}

criterion_group!(benches, bench_function);
criterion_main!(benches);
```

**Execution**:
```bash
cargo bench
```

**Framework**: Criterion.rs

## Test Execution in CI/CD

### Test Pipeline

The CI/CD pipeline executes tests in the following order:

1. **Unit Tests** (`cargo test --lib`)
   - Run time: ~30-60 seconds
   - Fail fast on first failure

2. **Integration Tests** (`cargo test --test '*'`)
   - Run time: ~30-60 seconds
   - Fail fast on first failure

3. **Property-Based Tests** (included in `cargo test --all`)
   - Run time: ~60-120 seconds
   - Each property runs 100+ iterations
   - Fail fast on first failure

4. **Benchmarks** (`cargo bench`)
   - Run time: ~60-120 seconds
   - Tracks performance metrics
   - Doesn't fail on performance regression (informational only)

### Test Execution Commands

**Run all tests**:
```bash
cargo test --all
```

**Run specific test**:
```bash
cargo test test_name
```

**Run tests with output**:
```bash
cargo test --all -- --nocapture
```

**Run tests in parallel** (default):
```bash
cargo test --all
```

**Run tests sequentially**:
```bash
cargo test --all -- --test-threads=1
```

## Test Coverage

### Coverage Targets

| Test Type | Target | Current |
|-----------|--------|---------|
| Unit Tests | 80%+ | ~85% |
| Integration Tests | 60%+ | ~70% |
| Property-Based Tests | All properties | ~100% |
| Benchmarks | Critical paths | ~90% |

### Measuring Coverage

To measure test coverage locally:

```bash
# Install tarpaulin
cargo install cargo-tarpaulin

# Generate coverage report
cargo tarpaulin --out Html --output-dir coverage
```

### Coverage Reports

Coverage reports are generated in CI and available as artifacts:
- **Location**: `automation/logs/coverage/`
- **Format**: HTML report
- **Update frequency**: On every push

## Property-Based Testing

### Properties Tested

The following properties are validated by property-based tests:

1. **Formatting Consistency** (Property 1)
   - Running `cargo fmt --check` twice produces the same result

2. **Linting Completeness** (Property 2)
   - Clippy detects all configured violations

3. **Compilation Verification** (Property 3)
   - Code that passes `cargo check` also builds successfully

4. **Security Audit Consistency** (Property 4)
   - Running `cargo audit` multiple times produces the same results

5. **Test Execution Completeness** (Property 5)
   - All test types execute in the test suite

6. **Structure Validation Accuracy** (Property 6)
   - Structure validator correctly identifies all violations

7. **Multi-Platform Build Consistency** (Property 7)
   - Code builds consistently across platforms

8. **Caching Correctness** (Property 8)
   - Build artifacts are identical with and without caching

### Running Property Tests

**Run all property tests**:
```bash
cargo test prop_
```

**Run specific property test**:
```bash
cargo test prop_formatting_is_idempotent
```

**Run with verbose output**:
```bash
cargo test prop_ -- --nocapture
```

### Property Test Configuration

**Minimum iterations**: 100 per property (configurable via `PROPTEST_CASES`)

**Regression database**: `automation/proptest-regressions/`

**Seed for reproducibility**: Set `PROPTEST_RNG_SEED` environment variable

## Test Failures

### Handling Test Failures

If a test fails in CI:

1. **Review the failure message** - Understand what failed
2. **Reproduce locally** - Run the same test locally
3. **Fix the issue** - Address the root cause
4. **Verify the fix** - Run the test again locally
5. **Push the fix** - CI will re-run automatically

### Flaky Tests

If a test is flaky (sometimes passes, sometimes fails):

1. **Identify the flakiness** - Run the test multiple times
2. **Find the root cause** - Usually timing or randomness
3. **Fix the test** - Make it deterministic
4. **Add a comment** - Document why the test was flaky

### Quarantining Tests

If a test is broken and needs to be fixed later:

```rust
#[test]
#[ignore = "QUARANTINE: Database connection timeout - Fix by 2025-02-15"]
fn test_database_integration() {
    // Test code
}
```

**Rules**:
- Set an explicit expiration date (max 7 days)
- Document the reason
- Create an issue to track the fix

## Performance Benchmarks

### Benchmark Results

Benchmark results are tracked over time:

**Location**: `automation/benches/baseline.json`

**Metrics**:
- Mean execution time
- Standard deviation
- Min/max times
- Throughput

### Performance Regression Detection

Benchmarks are run in CI to detect performance regressions:

```bash
cargo bench
```

**Threshold**: 10% regression triggers a warning (not a failure)

### Comparing Benchmarks

To compare benchmark results:

```bash
# Run benchmarks and save results
cargo bench -- --save-baseline my_baseline

# Compare against baseline
cargo bench -- --baseline my_baseline
```

## Local Development

### Running Tests Before Pushing

```bash
cd automation

# Run all tests
cargo test --all

# Run with output
cargo test --all -- --nocapture

# Run specific test
cargo test test_name

# Run property tests
cargo test prop_
```

### Test-Driven Development

1. Write a failing test
2. Implement the feature
3. Verify the test passes
4. Refactor if needed
5. Commit and push

## Related Documentation

- [GitHub Actions Setup](./ci-cd-github-actions-setup.md)
- [Quality Standards](./ci-cd-quality-standards.md)
- [Structure Validation](./ci-cd-structure-validation.md)
- [Troubleshooting](./ci-cd-troubleshooting.md)
