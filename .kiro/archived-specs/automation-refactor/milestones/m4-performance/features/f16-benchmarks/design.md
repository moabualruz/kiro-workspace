# Design: M4.F16 - Benchmark Suite

## Overview

The Benchmark Suite (F16) provides a comprehensive performance measurement and regression detection system for the automation project. The design focuses on:

- **Structured benchmarking**: Organized benchmark suite using Criterion.rs framework
- **Critical path measurement**: Benchmarks for core generation, pattern extraction, and standards validation
- **CLI performance tracking**: Separate measurement of command startup, parsing, and routing phases
- **Baseline management**: Version-controlled baseline metrics with reproducibility metadata
- **Regression detection**: Automated comparison against baselines with configurable thresholds
- **Human-readable reporting**: Clear performance reports with timing breakdowns and optimization suggestions

The benchmark suite enables maintainers to detect performance regressions early and track optimization progress across releases.

## Architecture

### High-Level Design

```
┌─────────────────────────────────────────────────────────────┐
│                    Benchmark Suite (F16)                    │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐  ┌──────────────────┐                 │
│  │  Benchmark Code  │  │  Baseline Data   │                 │
│  │  (benches/*.rs)  │  │  (baseline.json) │                 │
│  └────────┬─────────┘  └────────┬─────────┘                 │
│           │                     │                            │
│           └──────────┬──────────┘                            │
│                      │                                       │
│           ┌──────────▼──────────┐                            │
│           │  Criterion.rs       │                            │
│           │  Framework          │                            │
│           └──────────┬──────────┘                            │
│                      │                                       │
│        ┌─────────────┼─────────────┐                         │
│        │             │             │                         │
│   ┌────▼────┐  ┌────▼────┐  ┌────▼────┐                     │
│   │ Metrics │  │ Reports │  │ Baseline│                     │
│   │ (mean,  │  │ (human- │  │ Compare │                     │
│   │ median, │  │ readable)│  │ (5%     │                     │
│   │ stddev) │  │         │  │ threshold)                     │
│   └────┬────┘  └────┬────┘  └────┬────┘                     │
│        │            │            │                          │
│        └────────────┼────────────┘                           │
│                     │                                        │
│           ┌─────────▼──────────┐                             │
│           │  Benchmark Report  │                             │
│           │  (console output)  │                             │
│           └────────────────────┘                             │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

### Component Organization

**Benchmark Structure** (`benches/`):

- `benches/README.md` - Setup instructions, execution commands, interpretation guidelines
- `benches/cli/` - CLI dispatch benchmarks (startup, parsing, routing)
- `benches/core/` - Core generation and pattern extraction benchmarks
- `benches/infrastructure/` - Standards validation and infrastructure benchmarks
- `benches/baseline.json` - Version-controlled baseline metrics

**Criterion.rs Integration**:

- Criterion.rs handles statistical analysis (mean, median, stddev)
- Automatic regression detection with configurable thresholds
- HTML report generation for detailed analysis
- Comparison against baseline metrics

**Benchmark Execution**:

- `cargo bench` - Run all benchmarks
- `cargo bench --no-run` - Validate benchmark compilation
- `cargo bench -- --baseline <name>` - Compare against specific baseline

## Components and Interfaces

### Benchmark Modules

#### 1. CLI Dispatch Benchmarks (`benches/cli/`)

**Purpose**: Measure command startup, argument parsing, and routing performance

**Benchmarks**:

- `startup_time` - Time from process start to command execution
- `argument_parsing` - Time to parse command-line arguments
- `command_routing` - Time to route command to handler
- `full_dispatch` - End-to-end CLI dispatch time

**Inputs**: Realistic command invocations with typical argument patterns

**Outputs**: Timing breakdowns for each phase; identification of slowest phase

#### 2. Core Generation Benchmarks (`benches/core/`)

**Purpose**: Measure critical execution paths in core generation logic

**Benchmarks**:

- `template_generation` - Time to generate from template
- `pattern_extraction` - Time to extract patterns from input
- `code_generation` - Time to generate code output
- `full_generation_pipeline` - End-to-end generation time

**Inputs**: Representative input data for each operation

**Outputs**: Mean, median, and standard deviation for each operation

#### 3. Infrastructure Benchmarks (`benches/infrastructure/`)

**Purpose**: Measure standards validation and infrastructure operations

**Benchmarks**:

- `standards_validation` - Time to validate against standards
- `configuration_loading` - Time to load and parse configuration
- `metadata_processing` - Time to process metadata

**Inputs**: Representative configuration and metadata

**Outputs**: Performance metrics for infrastructure operations

### Baseline Management

**Baseline File Structure** (`benches/baseline.json`):

```json
{
  "metadata": {
    "rust_version": "1.75.0",
    "system": "Linux x86_64",
    "cpu": "Intel Core i7-9700K",
    "timestamp": "2025-01-15T10:30:00Z",
    "created_by": "maintainer"
  },
  "benchmarks": {
    "cli/startup_time": {
      "mean_us": 1250,
      "median_us": 1200,
      "stddev_us": 50
    },
    "core/template_generation": {
      "mean_us": 5000,
      "median_us": 4950,
      "stddev_us": 200
    }
  }
}
```

**Baseline Comparison**:

- Compare current results against baseline
- Flag changes exceeding 5% threshold
- Provide clear regression report
- Suggest optimization opportunities

### Reporting

**Console Output**:

- Human-readable format with timing units (µs, ms, s)
- Comparison against baseline (if available)
- Regression warnings for changes > 5%
- Optimization suggestions for slowest operations

**HTML Reports** (generated by Criterion.rs):

- Detailed statistical analysis
- Performance trends over time
- Comparison visualizations
- Regression detection results

## Data Models

### Benchmark Result

```rust
pub struct BenchmarkResult {
    pub name: String,
    pub mean_us: f64,
    pub median_us: f64,
    pub stddev_us: f64,
    pub min_us: f64,
    pub max_us: f64,
}
```

### Baseline Metadata

```rust
pub struct BaselineMetadata {
    pub rust_version: String,
    pub system: String,
    pub cpu: String,
    pub timestamp: String,
    pub created_by: String,
}
```

### Regression Report

```rust
pub struct RegressionReport {
    pub benchmark_name: String,
    pub baseline_mean_us: f64,
    pub current_mean_us: f64,
    pub change_percent: f64,
    pub is_regression: bool,
    pub suggestion: String,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

Before writing correctness properties, I need to analyze the acceptance criteria to determine which are testable as properties, examples, or edge cases.


### Correctness Properties Analysis

Based on the acceptance criteria, the following properties are testable:

**Properties (Universal Rules)**:

- Property 1: Benchmark iteration count (F16-2.2)
- Property 2: Benchmark metrics completeness (F16-2.3)
- Property 3: Report formatting with units (F16-2.4)
- Property 4: CLI phase timing breakdown (F16-3.3)
- Property 5: Regression detection threshold (F16-4.3)
- Property 6: Regression reporting (F16-4.4)

**Examples (Specific Cases)**:

- Example 1: Benchmark directory structure (F16-1.1, F16-1.2)
- Example 2: Documentation completeness (F16-1.3)
- Example 3: Compilation validation (F16-1.4)
- Example 4: Benchmark count and coverage (F16-2.1)
- Example 5: CLI benchmark phases (F16-3.1, F16-3.2)
- Example 6: Baseline file format (F16-4.1, F16-4.2)
- Example 7: Report analysis (F16-3.4)

### Correctness Properties

Property 1: Benchmark Iteration Minimum

*For any* benchmark executed through Criterion.rs, the benchmark SHALL run for a minimum of 100 iterations to ensure statistical significance.

**Validates: Requirements F16-2.2**

Property 2: Benchmark Metrics Completeness

*For any* benchmark result collected, the result SHALL include mean, median, and standard deviation metrics. No benchmark result is considered complete without all three metrics.

**Validates: Requirements F16-2.3**

Property 3: Report Formatting with Timing Units

*For any* benchmark report generated, timing values SHALL be displayed with appropriate units (microseconds, milliseconds, or seconds) based on magnitude. Values should be human-readable and not require manual unit conversion.

**Validates: Requirements F16-2.4**

Property 4: CLI Phase Timing Breakdown

*For any* CLI dispatch benchmark result, the result SHALL include separate timing measurements for startup, argument parsing, routing, and execution phases. All four phases must be measurable and reported independently.

**Validates: Requirements F16-3.3**

Property 5: Regression Detection Threshold

*For any* benchmark result compared against a baseline, performance changes exceeding 5% SHALL be flagged as potential regressions. Changes within 5% are considered acceptable variance.

**Validates: Requirements F16-4.3**

Property 6: Regression Reporting

*For any* benchmark that has degraded compared to baseline (exceeding 5% threshold), the system SHALL generate a clear report indicating which operations have degraded and provide optimization suggestions.

**Validates: Requirements F16-4.4**

## Error Handling

### Benchmark Execution Errors

- **Compilation failure**: `cargo bench --no-run` fails → Report compilation errors with context
- **Benchmark panic**: Benchmark panics during execution → Catch panic, report which benchmark failed, continue with others
- **Baseline file missing**: Baseline file not found → Skip regression detection, report baseline as unavailable
- **Invalid baseline format**: Baseline JSON is malformed → Report parsing error, skip regression detection
- **Insufficient iterations**: Benchmark completes with <100 iterations → Warn that statistical significance may be compromised

### Reporting Errors

- **No results**: No benchmarks executed successfully → Report error, suggest checking benchmark code
- **Metadata missing**: Baseline metadata incomplete → Report which fields are missing, suggest re-running baseline
- **Comparison failure**: Cannot compare current vs baseline → Report reason (format mismatch, missing baseline, etc.)

## Testing Strategy

### Unit Testing Approach

Unit tests verify specific benchmark functionality:

- **Benchmark structure tests**: Verify benchmark files exist in correct directories
- **Baseline format tests**: Verify baseline JSON structure and required fields
- **Metrics calculation tests**: Verify mean, median, stddev calculations are correct
- **Regression detection tests**: Verify 5% threshold detection works correctly
- **Report formatting tests**: Verify timing units are applied correctly

### Property-Based Testing Approach

Property-based tests verify universal properties that should hold across all benchmarks:

- **Iteration count property**: For any benchmark, verify it runs ≥100 iterations
- **Metrics completeness property**: For any result, verify mean/median/stddev are present
- **Timing unit property**: For any report, verify timing values have appropriate units
- **CLI phase property**: For any CLI benchmark, verify all 4 phases are measured
- **Regression threshold property**: For any comparison, verify 5% threshold is applied correctly
- **Regression reporting property**: For any regression, verify it's reported with suggestions

### Testing Framework

- **Framework**: Criterion.rs for benchmarking; `proptest` for property-based tests
- **Minimum iterations**: 100 per property test (as specified in requirements)
- **Test organization**: 
  - Unit tests in `tests/` directory
  - Property tests in `tests/properties/` directory
  - Benchmark code in `benches/` directory

### Test Execution

```rust
// Run all tests
cargo test

// Run benchmarks (with validation)
cargo bench --no-run

// Run benchmarks (with execution)
cargo bench

// Run property-based tests
cargo test --test properties
```

## Exit Criteria

- [ ] Benchmark directory structure created (`benches/cli/`, `benches/core/`, `benches/infrastructure/`)
- [ ] `benches/README.md` created with setup instructions and execution commands
- [ ] At least 5 critical execution path benchmarks implemented
- [ ] CLI dispatch benchmarks measure startup, parsing, routing, and execution phases
- [ ] All benchmarks run for minimum 100 iterations
- [ ] Benchmark results include mean, median, and standard deviation metrics
- [ ] Baseline file (`benches/baseline.json`) created with metadata
- [ ] Regression detection implemented with 5% threshold
- [ ] Benchmark reports display results with appropriate timing units
- [ ] `cargo bench --no-run` succeeds without errors
- [ ] All property-based tests pass (100+ iterations each)
- [ ] All unit tests pass
- [ ] Documentation complete with examples and troubleshooting

## Related Context Files

- [testing/rust/](../../../../../../testing/rust/)
- [best-practices/performance/](../../../../../../learning/best-practices/performance/)
- [knowledge-base/testing/property-based-testing.md](../../../../../../learning/knowledge-base/testing/property-based-testing.md)
