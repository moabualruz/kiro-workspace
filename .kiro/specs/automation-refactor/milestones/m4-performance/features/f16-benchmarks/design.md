# Design: M4.F16 - Benchmark Suite

## Overview

The Benchmark Suite provides comprehensive performance measurement and regression detection for the automation system. It establishes baseline metrics for critical execution paths and CLI operations, enabling detection of performance regressions in future releases. The design leverages Criterion.rs for statistical rigor and reproducibility.

## Architecture

### High-Level Design

```
┌─────────────────────────────────────────────────────────────┐
│                    Benchmark Suite                          │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────────┐  ┌──────────────────┐                │
│  │ Execution Path   │  │ CLI Dispatch     │                │
│  │ Benchmarks       │  │ Benchmarks       │                │
│  │                  │  │                  │                │
│  │ • Generation     │  │ • Startup        │                │
│  │ • Pattern Ext.   │  │ • Parsing        │                │
│  │ • Validation     │  │ • Routing        │                │
│  │ • Transformation │  │ • Execution      │                │
│  │ • Analysis       │  │                  │                │
│  └────────┬─────────┘  └────────┬─────────┘                │
│           │                     │                           │
│           └──────────┬──────────┘                           │
│                      │                                      │
│           ┌──────────▼──────────┐                          │
│           │  Criterion Runner   │                          │
│           │  (Statistical)      │                          │
│           └──────────┬──────────┘                          │
│                      │                                      │
│        ┌─────────────┼─────────────┐                       │
│        │             │             │                       │
│   ┌────▼────┐  ┌────▼────┐  ┌────▼────┐                  │
│   │ Baseline │  │ Current │  │ Report  │                  │
│   │ Storage  │  │ Results │  │ Gen     │                  │
│   └──────────┘  └──────────┘  └────────┘                  │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

### Components and Interfaces

#### 1. Benchmark Harness (`benches/lib.rs`)

Provides common utilities and configuration for all benchmarks:

- **Criterion Configuration**: Sets up Criterion with consistent settings (100+ iterations, statistical analysis)
- **Test Data Generators**: Creates realistic input data for benchmarks
- **Measurement Utilities**: Helpers for timing and collecting metrics
- **Report Formatting**: Standardizes output format across all benchmarks

#### 2. Execution Path Benchmarks (`benches/execution_paths/`)

Measures performance of critical code paths:

- **Generation Benchmark**: Measures core generation logic performance
- **Pattern Extraction Benchmark**: Measures pattern extraction performance
- **Standards Validation Benchmark**: Measures validation logic performance
- **Transformation Benchmark**: Measures data transformation performance
- **Analysis Benchmark**: Measures analysis logic performance

Each benchmark:
- Runs with realistic input data
- Collects mean, median, and standard deviation
- Reports timing in appropriate units (µs, ms, s)

#### 3. CLI Dispatch Benchmarks (`benches/cli/`)

Measures CLI command performance with phase breakdown:

- **Startup Benchmark**: Measures application initialization time
- **Argument Parsing Benchmark**: Measures argument parsing time
- **Command Routing Benchmark**: Measures command dispatch time
- **Execution Benchmark**: Measures end-to-end command execution

Each benchmark:
- Simulates realistic command invocations
- Breaks down timing by phase
- Identifies slowest phase
- Suggests optimization opportunities

#### 4. Baseline Management (`benches/baseline/`)

Manages baseline metrics and regression detection:

- **Baseline Storage**: Stores baseline metrics in JSON format
- **Baseline Metadata**: Records Rust version, system specs, execution date
- **Regression Detection**: Compares current results against baseline
- **Threshold Checking**: Flags changes exceeding 5% threshold
- **Report Generation**: Produces human-readable regression reports

#### 5. Benchmark Documentation (`benches/README.md`)

Provides comprehensive guidance:

- **Setup Instructions**: How to run benchmarks locally
- **Execution Commands**: Specific commands for different scenarios
- **Interpretation Guidelines**: How to read and understand results
- **Baseline Management**: How to update and maintain baselines
- **Troubleshooting**: Common issues and solutions

## Data Models

### Benchmark Result

```rust
pub struct BenchmarkResult {
    pub name: String,
    pub mean_ns: f64,
    pub median_ns: f64,
    pub std_dev_ns: f64,
    pub min_ns: f64,
    pub max_ns: f64,
    pub iterations: u32,
}
```

### Baseline Entry

```rust
pub struct BaselineEntry {
    pub operation: String,
    pub mean_ns: f64,
    pub median_ns: f64,
    pub std_dev_ns: f64,
    pub timestamp: String,
    pub rust_version: String,
    pub system_specs: SystemSpecs,
}

pub struct SystemSpecs {
    pub os: String,
    pub cpu: String,
    pub memory_gb: u32,
}
```

### Regression Report

```rust
pub struct RegressionReport {
    pub timestamp: String,
    pub baseline_date: String,
    pub total_benchmarks: usize,
    pub regressions: Vec<Regression>,
    pub improvements: Vec<Improvement>,
}

pub struct Regression {
    pub operation: String,
    pub baseline_ns: f64,
    pub current_ns: f64,
    pub percent_change: f64,
    pub severity: RegressionSeverity,
}

pub enum RegressionSeverity {
    Minor,      // 5-10% degradation
    Moderate,   // 10-25% degradation
    Severe,     // >25% degradation
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Benchmark Directory Structure

*For any* benchmark suite, all benchmark files SHALL be located in the `benches/` directory with appropriate subdirectories (`benches/cli/`, `benches/core/`, `benches/infrastructure/`).

**Validates: Requirements F16-1.1, F16-1.2**

### Property 2: Benchmark Compilation

*For any* benchmark suite, running `cargo bench --no-run` SHALL succeed without compilation errors or warnings.

**Validates: Requirements F16-1.4**

### Property 3: Execution Path Coverage

*For any* benchmark suite, at least 5 distinct execution path benchmarks SHALL exist, covering core generation, pattern extraction, and standards validation operations.

**Validates: Requirements F16-2.1**

### Property 4: Statistical Significance

*For any* benchmark, the Criterion configuration SHALL specify a minimum of 100 iterations to ensure statistical significance of results.

**Validates: Requirements F16-2.2**

### Property 5: Metric Completeness

*For any* benchmark result, the output SHALL include mean, median, and standard deviation metrics for the measured operation.

**Validates: Requirements F16-2.3**

### Property 6: Human-Readable Output

*For any* benchmark report, timing values SHALL be displayed with appropriate units (microseconds, milliseconds, or seconds) based on magnitude, and the format SHALL be human-readable.

**Validates: Requirements F16-2.4**

### Property 7: CLI Phase Breakdown

*For any* CLI dispatch benchmark, timing measurements SHALL be collected separately for startup, argument parsing, command routing, and execution phases.

**Validates: Requirements F16-3.1, F16-3.3**

### Property 8: Realistic CLI Simulation

*For any* CLI benchmark, the simulated command invocations SHALL use realistic argument patterns (not empty or trivial inputs) representative of actual usage.

**Validates: Requirements F16-3.2**

### Property 9: Slowest Phase Identification

*For any* CLI dispatch benchmark report, the slowest phase SHALL be clearly identified with timing breakdown and optimization suggestions provided.

**Validates: Requirements F16-3.4**

### Property 10: Baseline Persistence

*For any* benchmark execution, baseline metrics SHALL be recorded in a version-controlled baseline file (JSON format) with complete metadata.

**Validates: Requirements F16-4.1, F16-4.2**

### Property 11: Baseline Metadata Completeness

*For any* baseline entry, the recorded metadata SHALL include Rust version, system specifications (OS, CPU, memory), and execution timestamp for reproducibility.

**Validates: Requirements F16-4.2**

### Property 12: Regression Detection Threshold

*For any* benchmark comparison against baseline, performance changes exceeding 5% SHALL be flagged as regressions in the report.

**Validates: Requirements F16-4.3**

### Property 13: Regression Report Clarity

*For any* regression report, degraded operations SHALL be clearly identified with baseline values, current values, and percent change indicated.

**Validates: Requirements F16-4.4**

## Error Handling

### Benchmark Execution Errors

- **Missing Input Data**: Provide sensible defaults or skip benchmark with warning
- **Criterion Configuration Errors**: Fail fast with clear error message
- **Baseline File Errors**: Handle missing or corrupted baseline gracefully; regenerate if needed
- **System Specification Errors**: Log available system info; continue with partial data

### Regression Detection Errors

- **Baseline Comparison Failures**: Log error; skip regression check; continue with current results
- **Threshold Calculation Errors**: Use conservative threshold (flag as regression if uncertain)
- **Report Generation Errors**: Provide fallback text-based report

### Recovery Strategies

- Provide `--force-baseline` flag to regenerate baseline
- Provide `--skip-regression-check` flag to skip comparison
- Log all errors with context for debugging
- Never fail silently; always report issues to user

## Testing Strategy

### Unit Testing

Unit tests verify specific benchmark components and utilities:

- **Baseline Storage**: Test baseline file creation, reading, and updating
- **Regression Detection**: Test threshold calculation and comparison logic
- **Report Generation**: Test report formatting and content
- **Metric Calculation**: Test mean, median, std dev calculations
- **System Specs Collection**: Test OS/CPU/memory detection

### Property-Based Testing

Property-based tests verify universal properties across all benchmarks:

- **Property 1**: Verify benchmark directory structure exists
- **Property 2**: Verify `cargo bench --no-run` succeeds
- **Property 3**: Verify at least 5 execution path benchmarks exist
- **Property 4**: Verify Criterion configured with 100+ iterations
- **Property 5**: Verify benchmark output includes all required metrics
- **Property 6**: Verify output uses appropriate timing units
- **Property 7**: Verify CLI benchmarks measure all phases separately
- **Property 8**: Verify CLI benchmarks use realistic inputs
- **Property 9**: Verify slowest phase is identified in reports
- **Property 10**: Verify baseline file is created and persisted
- **Property 11**: Verify baseline metadata is complete
- **Property 12**: Verify 5% threshold is applied correctly
- **Property 13**: Verify regression reports are clear and complete

### Integration Testing

Integration tests verify end-to-end benchmark workflows:

- **Full Benchmark Run**: Execute all benchmarks; verify results collected
- **Baseline Establishment**: Create baseline; verify file created with correct format
- **Regression Detection**: Run benchmarks against baseline; verify regressions detected
- **Report Generation**: Generate report; verify all sections present and accurate

### Test Configuration

- **Criterion Settings**: Configure for fast iteration during testing (fewer samples)
- **Test Data**: Use small, deterministic datasets for reproducibility
- **Baseline Files**: Use temporary baseline files for testing; clean up after
- **Timeout**: Set reasonable timeouts for benchmark execution (prevent hanging)

## Milestones and Exit Criteria

### Milestone 1: Benchmark Infrastructure

**Duration**: 2-3 days

**Activities**:
- Set up `benches/` directory structure
- Create Criterion configuration and harness
- Implement test data generators
- Create benchmark documentation

**Exit Criteria**:
- [ ] `benches/` directory structure created
- [ ] Criterion configured with 100+ iterations
- [ ] Test data generators implemented
- [ ] `benches/README.md` complete with setup instructions
- [ ] `cargo bench --no-run` succeeds

### Milestone 2: Execution Path Benchmarks

**Duration**: 3-4 days

**Activities**:
- Implement generation benchmark
- Implement pattern extraction benchmark
- Implement standards validation benchmark
- Implement transformation benchmark
- Implement analysis benchmark

**Exit Criteria**:
- [ ] 5 execution path benchmarks implemented
- [ ] All benchmarks run successfully
- [ ] Results include mean, median, std dev
- [ ] Output uses appropriate timing units
- [ ] All benchmarks pass property tests

### Milestone 3: CLI Dispatch Benchmarks

**Duration**: 2-3 days

**Activities**:
- Implement startup benchmark
- Implement argument parsing benchmark
- Implement command routing benchmark
- Implement execution benchmark
- Add phase breakdown analysis

**Exit Criteria**:
- [ ] 4 CLI dispatch benchmarks implemented
- [ ] Phase breakdown timing collected
- [ ] Slowest phase identified in reports
- [ ] Optimization suggestions provided
- [ ] All benchmarks pass property tests

### Milestone 4: Baseline Management and Regression Detection

**Duration**: 2-3 days

**Activities**:
- Implement baseline storage (JSON format)
- Implement baseline metadata collection
- Implement regression detection logic
- Implement regression report generation
- Add 5% threshold checking

**Exit Criteria**:
- [ ] Baseline file created and persisted
- [ ] Baseline metadata complete (Rust version, system specs, timestamp)
- [ ] Regression detection working (5% threshold)
- [ ] Regression reports clear and actionable
- [ ] All property tests passing

### Milestone 5: Documentation and Validation

**Duration**: 1-2 days

**Activities**:
- Complete benchmark documentation
- Add troubleshooting guide
- Validate all benchmarks run successfully
- Create baseline for current release
- Final testing and validation

**Exit Criteria**:
- [ ] `benches/README.md` complete
- [ ] All benchmarks documented
- [ ] Troubleshooting guide provided
- [ ] Baseline established for current release
- [ ] All tests passing
- [ ] `cargo bench` succeeds
- [ ] Benchmark reports generated successfully
