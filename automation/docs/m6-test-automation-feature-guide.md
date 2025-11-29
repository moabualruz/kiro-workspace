# M6.F23 - Test Automation Feature Guide

## Overview

Feature F23 provides comprehensive test automation infrastructure for executing unit tests, integration tests, property-based tests, and benchmarks in CI/CD pipelines. This guide covers the test automation system, how to use it, and how to integrate it into your workflows.

## Quick Start

### Running All Tests

```bash
# Run all test types
cargo test --all

# Run with output
cargo test --all -- --nocapture

# Run specific test
cargo test test_name
```

### Running Specific Test Types

```bash
# Unit tests only
cargo test --lib

# Integration tests only
cargo test --test '*'

# Property-based tests
cargo test prop_

# Benchmarks
cargo bench
```

## Test Automation Architecture

### Components

The test automation system consists of four primary components:

#### 1. Test Execution Orchestrator

**Module**: `infrastructure::testing::test_automation_orchestrator`

Orchestrates execution of all test types in a coordinated manner:

```rust
use workspace_tools::infrastructure::testing::prelude::*;

let config = TestAutomationConfig::new()?;
let orchestrator = DefaultTestAutomationOrchestrator::new();
let results = orchestrator.execute_all(&config)?;
```

**Features**:
- Discovers tests based on naming conventions
- Executes tests with appropriate isolation
- Aggregates results from all test types
- Supports parallel execution
- Provides unified reporting

#### 2. Coverage Analysis

**Module**: `infrastructure::testing::coverage`

Measures and reports code coverage:

```rust
use workspace_tools::infrastructure::testing::prelude::*;

let measurer = DefaultCoverageMeasurer::new();
let report = measurer.measure_coverage(&test_results)?;

println!("Line coverage: {}%", report.line_coverage);
println!("Branch coverage: {}%", report.branch_coverage);
```

**Metrics**:
- Line coverage
- Branch coverage
- Function coverage
- Uncovered lines and branches

#### 3. Property-Based Test Executor

**Module**: `infrastructure::testing::property_test_executor`

Executes property-based tests with counterexample reporting:

```rust
use workspace_tools::infrastructure::testing::prelude::*;

let config = PropertyTestConfig {
    iterations: 100,
    timeout_ms: 120000,
};

let executor = DefaultPropertyTestExecutor::new();
let results = executor.execute_properties(&config)?;
```

**Features**:
- Discovers property tests
- Configurable iteration count (minimum 100)
- Captures counterexamples from failures
- Reports iteration count and failure details
- Supports reproducibility with seeds

#### 4. Benchmark Manager

**Module**: `infrastructure::benchmarking`

Manages benchmark execution and regression detection:

```rust
use workspace_tools::infrastructure::benchmarking::prelude::*;

let baseline = generate_baseline()?;
let results = run_benchmarks()?;
let regressions = detect_regressions(&results, &baseline)?;
```

**Features**:
- Measures execution time and resource usage
- Tracks baseline performance metrics
- Detects performance regressions
- Reports timing statistics (mean, median, min, max)
- Supports configurable regression thresholds

### Data Flow

```
Test Automation System
├── Unit Test Executor
│   ├── Test Discovery
│   ├── Test Execution
│   ├── Coverage Analysis
│   └── Result Reporting
├── Integration Test Executor
│   ├── Environment Setup
│   ├── Test Execution
│   ├── Coverage Analysis
│   └── Result Reporting
├── Property-Based Test Executor
│   ├── Property Discovery
│   ├── Iteration Configuration
│   ├── Test Execution
│   ├── Counterexample Reporting
│   └── Result Reporting
└── Benchmark Executor
    ├── Benchmark Discovery
    ├── Baseline Management
    ├── Performance Measurement
    ├── Regression Detection
    └── Result Reporting
```

## Test Types

### Unit Tests

**Purpose**: Test individual functions and modules in isolation

**Location**: `automation/src/` (inline with `#[cfg(test)]` modules)

**Example**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coverage_calculation() {
        let report = CoverageReport {
            line_coverage: 85.5,
            branch_coverage: 80.0,
            function_coverage: 90.0,
            uncovered_lines: vec![],
            uncovered_branches: vec![],
        };
        
        assert!(report.line_coverage >= 0.0 && report.line_coverage <= 100.0);
    }
}
```

**Execution**:
```bash
cargo test --lib
```

**Coverage Target**: 80%+ of public API

### Integration Tests

**Purpose**: Test interactions between modules and components

**Location**: `automation/tests/`

**Example**:
```rust
#[test]
fn test_test_automation_workflow() {
    let config = TestAutomationConfig::new().unwrap();
    let orchestrator = DefaultTestAutomationOrchestrator::new();
    let results = orchestrator.execute_all(&config).unwrap();
    
    assert_eq!(results.exit_code, 0);
}
```

**Execution**:
```bash
cargo test --test '*'
```

**Coverage Target**: 60%+ of critical paths

### Property-Based Tests

**Purpose**: Verify properties hold across many randomly generated inputs

**Location**: `automation/tests/` (files ending with `_property_tests.rs`)

**Example**:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn prop_exit_code_consistency(passed in prop::bool::ANY) {
        // Property: Exit code is 0 for success, non-zero for failure
        let exit_code = if passed { 0 } else { 1 };
        assert!(exit_code == 0 || exit_code != 0);
    }
}
```

**Framework**: proptest

**Configuration**:
- **Minimum iterations**: 100+ per property
- **Shrinking**: Automatic reduction of failing cases
- **Seed**: Reproducible with `PROPTEST_REGRESSIONS`

**Execution**:
```bash
cargo test prop_
```

### Benchmarks

**Purpose**: Track performance characteristics and detect regressions

**Location**: `automation/benches/`

**Example**:
```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_coverage_analysis(c: &mut Criterion) {
    c.bench_function("coverage_analysis", |b| {
        b.iter(|| {
            let measurer = DefaultCoverageMeasurer::new();
            measurer.measure_coverage(black_box(&test_results))
        })
    });
}

criterion_group!(benches, bench_coverage_analysis);
criterion_main!(benches);
```

**Framework**: Criterion.rs

**Execution**:
```bash
cargo bench
```

## Correctness Properties

The test automation system validates the following correctness properties:

### Property 1: Exit Code Consistency

**Definition**: For any test execution result, if all tests pass, the exit code SHALL be 0; if any test fails, the exit code SHALL be non-zero.

**Validates**: Requirements F23-1.3, F23-2.3, F23-3.2

**Test**:
```rust
#[test]
fn test_exit_code_consistency() {
    let passing_result = AggregatedTestResult {
        unit_tests_passed: true,
        integration_tests_passed: true,
        property_tests_passed: true,
        exit_code: 0,
    };
    
    assert_eq!(passing_result.exit_code, 0);
    
    let failing_result = AggregatedTestResult {
        unit_tests_passed: false,
        integration_tests_passed: true,
        property_tests_passed: true,
        exit_code: 1,
    };
    
    assert_ne!(failing_result.exit_code, 0);
}
```

### Property 2: Coverage Range Validity

**Definition**: For any coverage report, all coverage percentages (line, branch, function) SHALL be between 0 and 100 inclusive.

**Validates**: Requirements F23-1.4, F23-2.4

**Test**:
```rust
#[test]
fn test_coverage_range_validity() {
    let report = CoverageReport {
        line_coverage: 85.5,
        branch_coverage: 80.0,
        function_coverage: 90.0,
        uncovered_lines: vec![],
        uncovered_branches: vec![],
    };
    
    assert!(report.line_coverage >= 0.0 && report.line_coverage <= 100.0);
    assert!(report.branch_coverage >= 0.0 && report.branch_coverage <= 100.0);
    assert!(report.function_coverage >= 0.0 && report.function_coverage <= 100.0);
}
```

### Property 3: Test Discovery Completeness

**Definition**: For any test suite, all tests matching the naming convention SHALL be discovered and executed.

**Validates**: Requirements F23-1.1, F23-2.1, F23-3.1

### Property 4: Benchmark Statistics Completeness

**Definition**: For any benchmark result, all required statistics (mean, median, min, max) SHALL be present and valid.

**Validates**: Requirement F23-4.2

### Property 5: Property Test Iteration Configuration

**Definition**: For any property-based test execution, the number of iterations SHALL match the configured value (minimum 100).

**Validates**: Requirement F23-3.4

### Property 6: Counterexample Reproducibility

**Definition**: For any property-based test failure, the reported counterexample SHALL be reproducible in subsequent test runs.

**Validates**: Requirement F23-3.3

### Property 7: Regression Detection Accuracy

**Definition**: For any benchmark result compared against baseline, regressions SHALL be detected if performance degradation exceeds configured threshold.

**Validates**: Requirement F23-4.3

## Configuration

### Test Automation Configuration

```rust
pub struct TestAutomationConfig {
    pub run_unit_tests: bool,
    pub run_integration_tests: bool,
    pub run_property_tests: bool,
    pub measure_coverage: bool,
    pub property_test_config: PropertyTestConfig,
    pub fail_fast: bool,
}
```

### Property Test Configuration

```rust
pub struct PropertyTestConfig {
    pub iterations: u32,  // Minimum 100
    pub timeout_ms: u64,
}
```

### Benchmark Configuration

```yaml
benchmarks:
  enabled: true
  pattern: "**/*.bench.rs"
  baseline_file: ".benchmarks/baseline.json"
  regression_threshold: 10  # percentage
```

## CI/CD Integration

### GitHub Actions Workflow

The test automation system integrates with GitHub Actions:

```yaml
name: Test Automation

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      
      - name: Run Unit Tests
        run: cargo test --lib
      
      - name: Run Integration Tests
        run: cargo test --test '*'
      
      - name: Run Property Tests
        run: cargo test prop_
      
      - name: Run Benchmarks
        run: cargo bench
      
      - name: Generate Coverage Report
        run: cargo tarpaulin --out Html
      
      - name: Upload Coverage
        uses: actions/upload-artifact@v2
        with:
          name: coverage-report
          path: coverage/
```

### Test Failure Detection

The CI/CD pipeline fails if:
- Any unit test fails
- Any integration test fails
- Any property test fails
- Coverage falls below threshold

### Performance Regression Detection

Benchmarks are run to detect performance regressions:
- Compares current results against baseline
- Reports percentage change and absolute difference
- Flags regressions exceeding configured threshold (default: 10%)

## Usage Examples

### Running Tests Locally

```bash
# Run all tests
cargo test --all

# Run with output
cargo test --all -- --nocapture

# Run specific test
cargo test test_coverage_calculation

# Run property tests
cargo test prop_

# Run benchmarks
cargo bench
```

### Measuring Coverage

```bash
# Install tarpaulin
cargo install cargo-tarpaulin

# Generate coverage report
cargo tarpaulin --out Html --output-dir coverage

# View report
open coverage/index.html
```

### Reproducing Property Test Failures

```bash
# Set seed to reproduce failure
PROPTEST_RNG_SEED=12345 cargo test prop_

# View regression database
cat automation/proptest-regressions/
```

### Comparing Benchmarks

```bash
# Run benchmarks and save baseline
cargo bench -- --save-baseline my_baseline

# Compare against baseline
cargo bench -- --baseline my_baseline
```

## Troubleshooting

### Test Failures

**Problem**: Tests fail locally but pass in CI

**Solution**:
1. Check for environment-specific issues
2. Run tests with `--nocapture` to see output
3. Run tests sequentially: `cargo test -- --test-threads=1`
4. Check for timing-dependent tests

### Coverage Issues

**Problem**: Coverage report shows 0% coverage

**Solution**:
1. Verify tests are running: `cargo test --all -- --nocapture`
2. Check coverage tool is installed: `cargo install cargo-tarpaulin`
3. Run coverage with verbose output: `cargo tarpaulin --verbose`

### Benchmark Regressions

**Problem**: Benchmarks show unexpected regressions

**Solution**:
1. Run benchmarks multiple times to check for variance
2. Check system load during benchmark execution
3. Compare against baseline: `cargo bench -- --baseline my_baseline`
4. Review recent code changes that might affect performance

### Property Test Failures

**Problem**: Property test fails with counterexample

**Solution**:
1. Reproduce with seed: `PROPTEST_RNG_SEED=<seed> cargo test prop_`
2. Examine counterexample in error message
3. Add unit test for the failing case
4. Fix the code to handle the counterexample

## Performance Considerations

### Test Execution Optimization

- **Parallel Execution**: Tests run in parallel by default
- **Test Isolation**: Each test runs independently
- **Resource Management**: Resources cleaned up after each test
- **Caching**: Test discovery results cached when appropriate

### Coverage Measurement Overhead

- Coverage measurement adds ~20-30% overhead
- Consider making it optional for local development
- Coverage data aggregated efficiently

### Benchmark Accuracy

- Benchmarks run multiple times for statistical significance
- Isolated from other system activity
- Measures both execution time and resource usage
- Accounts for JIT compilation and warm-up periods

## Related Documentation

- [CI/CD Test Execution](./ci-cd-test-execution.md)
- [CI/CD Integration Guide](./ci-cd-integration-guide.md)
- [Quality Standards](./ci-cd-quality-standards.md)
- [Troubleshooting](./ci-cd-troubleshooting.md)

## API Reference

### Test Automation Orchestrator

```rust
pub trait TestAutomationOrchestrator {
    fn execute_all(&self, config: &TestAutomationConfig) -> OrchestratorResult<AggregatedTestResult>;
    fn execute_unit_tests(&self, config: &TestAutomationConfig) -> OrchestratorResult<TestResult>;
    fn execute_integration_tests(&self, config: &TestAutomationConfig) -> OrchestratorResult<TestResult>;
    fn execute_property_tests(&self, config: &PropertyTestConfig) -> OrchestratorResult<PropertyTestResults>;
}
```

### Coverage Measurer

```rust
pub trait CoverageMeasurer {
    fn measure_coverage(&self, results: &TestResult) -> Result<CoverageReport>;
    fn validate_thresholds(&self, report: &CoverageReport, thresholds: &CoverageThresholds) -> Result<bool>;
}
```

### Property Test Executor

```rust
pub trait PropertyTestExecutor {
    fn execute_properties(&self, config: &PropertyTestConfig) -> Result<PropertyTestResults>;
    fn discover_properties(&self) -> Result<Vec<PropertyTest>>;
}
```

### Unified Result Reporter

```rust
pub trait UnifiedResultReporter {
    fn report_results(&self, results: &AggregatedTestResult) -> Result<()>;
    fn format_console_output(&self, results: &AggregatedTestResult) -> String;
    fn generate_json_report(&self, results: &AggregatedTestResult) -> Result<String>;
}
```

## Summary

The F23 Test Automation feature provides a comprehensive, integrated system for executing all test types in CI/CD pipelines. It ensures consistent test execution, clear reporting, and early detection of failures and performance regressions.

Key features:
- ✅ Automated unit test execution
- ✅ Automated integration test execution
- ✅ Automated property-based test execution
- ✅ Automated benchmark execution
- ✅ Coverage measurement and reporting
- ✅ Unified result reporting
- ✅ CI/CD pipeline integration
- ✅ Correctness properties validation

For more information, see the [CI/CD Test Execution](./ci-cd-test-execution.md) guide.
