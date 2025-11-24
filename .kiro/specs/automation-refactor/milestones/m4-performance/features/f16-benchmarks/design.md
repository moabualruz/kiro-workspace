# Design: M4.F16 - Benchmark Suite

## Overview

Feature F16 creates a comprehensive benchmark suite for performance regression detection. The benchmark suite measures execution performance across critical paths and CLI dispatch operations, establishes baseline metrics, and enables detection of performance regressions in future releases.

The design leverages Criterion.rs, a powerful Rust benchmarking framework that provides statistical analysis, regression detection, and detailed performance reports.

## Architecture

### High-Level Design

```
benches/
├── README.md                    # Benchmark documentation
├── baseline.json                # Baseline metrics (version-controlled)
├── cli/                         # CLI dispatch benchmarks
│   ├── startup.rs              # Command startup time
│   ├── parsing.rs              # Argument parsing time
│   └── routing.rs              # Command routing time
├── core/                        # Core functionality benchmarks
│   ├── generation.rs           # Code generation performance
│   ├── pattern_extraction.rs   # Pattern extraction performance
│   └── validation.rs           # Validation performance
└── infrastructure/              # Infrastructure layer benchmarks
    ├── standards.rs            # Standards validation performance
    └── storage.rs              # Storage operations performance
```

### Benchmark Framework

**Framework**: Criterion.rs

**Rationale**:
- Statistical analysis with confidence intervals
- Automatic regression detection (5% threshold)
- Detailed performance reports with graphs
- Comparison against baselines
- Minimal overhead for accurate measurements
- Integration with `cargo bench` command

**Configuration**:
- Minimum 100 iterations per benchmark (as per requirements)
- Warm-up runs to stabilize measurements
- Statistical significance testing
- Automatic baseline comparison

## Components and Interfaces

### 1. Benchmark Structure Component

**Responsibility**: Organize and structure benchmarks hierarchically

**Structure**:
- `benches/` directory at project root
- Subdirectories for major components: `cli/`, `core/`, `infrastructure/`
- Each subdirectory contains focused benchmark files
- `benches/README.md` documents setup and execution

**Key Files**:
- `benches/lib.rs` - Benchmark library root (if using shared utilities)
- `benches/*/mod.rs` - Module organization
- Individual benchmark files for specific operations

**Design Decision**: Hierarchical organization by component allows:
- Easy discovery of related benchmarks
- Clear separation of concerns
- Scalability as more benchmarks are added
- Logical grouping matching codebase structure

### 2. Execution Path Benchmarking Component

**Responsibility**: Measure performance of critical execution paths

**Critical Paths to Benchmark** (minimum 5):
1. **Core Generation**: Template rendering and code generation
2. **Pattern Extraction**: Architectural pattern detection and analysis
3. **Standards Validation**: Standards compliance checking
4. **CLI Startup**: Command initialization and setup
5. **Argument Parsing**: CLI argument parsing and validation

**Benchmark Characteristics**:
- Each benchmark runs minimum 100 iterations
- Measures mean, median, and standard deviation
- Uses realistic input data
- Captures both best-case and worst-case scenarios
- Reports timing in appropriate units (µs, ms, s)

**Metrics Collected**:
- Mean execution time
- Median execution time
- Standard deviation
- Min/max times
- Throughput (operations per second)

**Design Decision**: Focusing on critical paths ensures:
- High-impact performance monitoring
- Early detection of regressions in core functionality
- Manageable benchmark suite size
- Clear performance optimization priorities

### 3. CLI Dispatch Benchmarking Component

**Responsibility**: Measure CLI command startup and routing performance

**Phases Measured**:
1. **Startup Phase**: Process initialization and setup
2. **Parsing Phase**: Argument parsing and validation
3. **Routing Phase**: Command dispatch and handler selection
4. **Execution Phase**: Actual command execution (for reference)

**Benchmark Scenarios**:
- Simple command with no arguments
- Command with multiple arguments
- Command with complex nested subcommands
- Command with various flag combinations

**Output Format**:
- Timing breakdown for each phase
- Identification of slowest phase
- Suggestions for optimization opportunities
- Comparison against baseline

**Design Decision**: Phase-level breakdown enables:
- Identification of performance bottlenecks
- Targeted optimization efforts
- Understanding of CLI overhead
- Detection of regressions in specific phases

### 4. Baseline Establishment Component

**Responsibility**: Establish and manage performance baselines

**Baseline File Format** (`benches/baseline.json`):
```json
{
  "version": "1.0.0",
  "rust_version": "1.75.0",
  "system": {
    "os": "Linux",
    "cpu": "Intel Core i7-9700K",
    "cores": 8,
    "memory_gb": 32
  },
  "execution_date": "2024-11-21T10:30:00Z",
  "benchmarks": {
    "core_generation": {
      "mean_ms": 45.2,
      "median_ms": 44.8,
      "std_dev_ms": 2.1
    },
    "pattern_extraction": {
      "mean_ms": 32.5,
      "median_ms": 32.1,
      "std_dev_ms": 1.8
    }
  }
}
```

**Baseline Documentation**:
- Rust version used for baseline
- System specifications (OS, CPU, memory)
- Execution date and time
- Methodology notes
- Known limitations or caveats

**Regression Detection**:
- Threshold: 5% performance change
- Automatic flagging of regressions
- Clear reporting of degraded operations
- Suggestions for investigation

**Design Decision**: Version-controlled baseline enables:
- Historical performance tracking
- Reproducibility across environments
- Clear regression detection
- Performance trend analysis

### 5. Reporting Component

**Responsibility**: Generate human-readable benchmark reports

**Report Contents**:
- Summary statistics (mean, median, std dev)
- Comparison against baseline
- Regression indicators (green/yellow/red)
- Timing breakdowns for CLI phases
- Optimization suggestions
- Historical trend data

**Report Formats**:
- Console output (human-readable)
- JSON export (machine-readable)
- HTML report (visual analysis)
- Criterion.rs default reports

**Design Decision**: Multiple report formats enable:
- Human review and analysis
- Automated regression detection
- CI/CD integration
- Historical tracking and visualization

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
    pub mean_ms: f64,
    pub median_ms: f64,
    pub std_dev_ms: f64,
    pub threshold_percent: f64,
}
```

### Regression Report

```rust
pub struct RegressionReport {
    pub operation: String,
    pub baseline_ms: f64,
    pub current_ms: f64,
    pub change_percent: f64,
    pub is_regression: bool,
    pub severity: RegressionSeverity,
}

pub enum RegressionSeverity {
    None,
    Minor,      // 5-10% degradation
    Moderate,   // 10-25% degradation
    Severe,     // >25% degradation
}
```

## Error Handling

### Benchmark Execution Errors

**Scenarios**:
- Benchmark compilation failure
- Insufficient system resources
- Unstable measurements (high variance)
- Baseline file not found or corrupted

**Handling Strategy**:
- Clear error messages indicating the issue
- Suggestions for resolution
- Graceful degradation (run without baseline if unavailable)
- Detailed logging for debugging

### Regression Detection Errors

**Scenarios**:
- Baseline file format mismatch
- Missing baseline data for comparison
- Statistical significance unclear

**Handling Strategy**:
- Conservative approach (flag as potential regression)
- Detailed explanation of uncertainty
- Recommendation to investigate manually
- Clear documentation of assumptions

## Testing Strategy

### Unit Tests

**Test Coverage**:
- Baseline file parsing and serialization
- Regression detection logic
- Report generation
- Metric calculations

**Test Approach**:
- Mock benchmark data
- Verify calculations accuracy
- Test edge cases (zero values, extreme ranges)
- Validate report formatting

### Integration Tests

**Test Coverage**:
- End-to-end benchmark execution
- Baseline establishment workflow
- Regression detection workflow
- Report generation with real data

**Test Approach**:
- Run actual benchmarks on test data
- Verify baseline file creation
- Validate regression detection accuracy
- Check report completeness

### Property-Based Tests

**Properties to Verify**:
- Baseline comparison consistency (same input → same result)
- Regression detection threshold accuracy (5% threshold applied correctly)
- Metric calculations correctness (mean, median, std dev)
- Report generation completeness (all benchmarks included)

**Test Framework**: `proptest` crate

### Performance Validation

**Validation Approach**:
- Benchmark the benchmarking framework itself
- Ensure minimal overhead
- Verify measurement accuracy
- Validate statistical significance

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Baseline Consistency

*For any* benchmark execution, running the same benchmark twice with identical inputs should produce results within the statistical margin of error (standard deviation).

**Validates: Requirements F16-2, F16-4**

**Rationale**: Ensures benchmark measurements are stable and reproducible, which is essential for reliable regression detection.

### Property 2: Regression Detection Accuracy

*For any* current benchmark result and baseline, if the current result exceeds the baseline by more than 5%, the system SHALL flag it as a regression.

**Validates: Requirements F16-4**

**Rationale**: Ensures the 5% threshold is consistently applied and regressions are reliably detected.

### Property 3: Metric Calculation Correctness

*For any* set of benchmark measurements, the calculated mean, median, and standard deviation SHALL match the mathematical definitions of these statistics.

**Validates: Requirements F16-2**

**Rationale**: Ensures reported metrics are mathematically accurate and trustworthy for analysis.

### Property 4: Baseline File Integrity

*For any* baseline file written and read back, the data SHALL be identical (round-trip property).

**Validates: Requirements F16-4**

**Rationale**: Ensures baseline data is preserved correctly across serialization/deserialization cycles.

### Property 5: CLI Phase Breakdown Completeness

*For any* CLI dispatch benchmark, the sum of individual phase timings (startup + parsing + routing + execution) SHALL equal the total execution time within measurement error.

**Validates: Requirements F16-3**

**Rationale**: Ensures phase-level breakdown is accurate and accounts for all execution time.

## Implementation Approach

### Phase 1: Benchmark Structure Setup

1. Create `benches/` directory structure
2. Set up Criterion.rs configuration
3. Create benchmark module organization
4. Document benchmark setup and execution

### Phase 2: Execution Path Benchmarking

1. Implement core generation benchmarks
2. Implement pattern extraction benchmarks
3. Implement standards validation benchmarks
4. Implement CLI startup benchmarks
5. Implement argument parsing benchmarks

### Phase 3: CLI Dispatch Benchmarking

1. Implement CLI startup phase measurement
2. Implement argument parsing phase measurement
3. Implement command routing phase measurement
4. Implement phase breakdown reporting

### Phase 4: Baseline and Regression Detection

1. Implement baseline file format and I/O
2. Implement baseline establishment workflow
3. Implement regression detection logic
4. Implement regression reporting

### Phase 5: Documentation and Validation

1. Create `benches/README.md` with setup instructions
2. Document baseline file format and metadata
3. Create execution and interpretation guidelines
4. Validate `cargo bench` succeeds

## Design Decisions and Rationales

| Decision | Rationale |
|----------|-----------|
| Use Criterion.rs | Provides statistical analysis, regression detection, and detailed reports out-of-the-box |
| Hierarchical benchmark organization | Mirrors codebase structure, improves discoverability, enables scalability |
| 100 iteration minimum | Ensures statistical significance and stable measurements |
| 5% regression threshold | Balances sensitivity (catches real regressions) with specificity (avoids false positives) |
| Version-controlled baseline | Enables historical tracking, reproducibility, and trend analysis |
| Phase-level CLI breakdown | Identifies specific performance bottlenecks for targeted optimization |
| JSON baseline format | Human-readable, machine-parseable, version-control friendly |
| Multiple report formats | Supports both human analysis and automated CI/CD integration |

## Exit Criteria

- [x] Benchmark structure created with hierarchical organization
- [x] Execution paths benchmarked (minimum 5 critical paths)
- [x] CLI dispatch benchmarking with phase breakdown
- [x] Baselines established with version control support
- [x] `cargo bench` succeeds without errors
- [x] Benchmark reports provided in multiple formats
- [x] Baseline documentation with system specifications
