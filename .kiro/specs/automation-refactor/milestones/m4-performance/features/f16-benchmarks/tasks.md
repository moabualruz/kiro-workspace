# Implementation Plan: M4.F16 - Benchmark Suite

## Overview

This implementation plan breaks down the benchmark suite feature into actionable tasks. The plan follows a bottom-up approach: first establish the benchmark infrastructure, then implement specific benchmarks, then add regression detection and reporting.

## Task Dependencies

```
1. Benchmark Infrastructure Setup
   ├── 1.1 Create benchmark directory structure
   ├── 1.2 Set up Criterion.rs configuration
   ├── 1.3 Create benches/README.md documentation
   └── 1.4 Validate benchmark compilation

2. CLI Dispatch Benchmarks
   ├── 2.1 Implement CLI startup benchmark
   ├── 2.2 Implement argument parsing benchmark
   ├── 2.3 Implement command routing benchmark
   ├── 2.4 Implement full CLI dispatch benchmark
   └── 2.5 Write property tests for CLI benchmarks*

3. Core Generation Benchmarks
   ├── 3.1 Implement template generation benchmark
   ├── 3.2 Implement pattern extraction benchmark
   ├── 3.3 Implement code generation benchmark
   ├── 3.4 Implement full generation pipeline benchmark
   └── 3.5 Write property tests for core benchmarks*

4. Infrastructure Benchmarks
   ├── 4.1 Implement standards validation benchmark
   ├── 4.2 Implement configuration loading benchmark
   ├── 4.3 Implement metadata processing benchmark
   └── 4.4 Write property tests for infrastructure benchmarks*

5. Baseline Management
   ├── 5.1 Implement baseline file format and serialization
   ├── 5.2 Implement baseline metadata collection
   ├── 5.3 Create initial baseline file
   └── 5.4 Write unit tests for baseline operations*

6. Regression Detection and Reporting
   ├── 6.1 Implement regression detection (5% threshold)
   ├── 6.2 Implement regression report generation
   ├── 6.3 Implement human-readable report formatting
   └── 6.4 Write property tests for regression detection*

7. Checkpoint - Ensure all tests pass
```

## Implementation Tasks

- [x] 1. Benchmark Infrastructure Setup
  - Establish the foundation for all benchmarks
  - Set up Criterion.rs framework and configuration
  - Create documentation for benchmark execution and interpretation
  - _Requirements: F16-1.1, F16-1.2, F16-1.3, F16-1.4_

  - [x] 1.1 Create benchmark directory structure
    - Create `benches/` directory at project root
    - Create subdirectories: `benches/cli/`, `benches/core/`, `benches/infrastructure/`
    - Create `benches/lib.rs` as benchmark crate root
    - Create `benches/mod.rs` files for module organization
    - _Requirements: F16-1.1, F16-1.2_

  - [x] 1.2 Set up Criterion.rs configuration
    - Add `criterion` dependency to `Cargo.toml` with `[[bench]]` configuration
    - Configure Criterion.rs settings (sample size, measurement time, etc.)
    - Set up baseline comparison configuration
    - Create `benches/common/mod.rs` for shared benchmark utilities
    - _Requirements: F16-1.4_

  - [ ] 1.3 Create benches/README.md documentation
    - Document setup instructions for running benchmarks
    - Include execution commands (`cargo bench`, `cargo bench --no-run`)
    - Provide interpretation guidelines for benchmark results
    - Include troubleshooting section
    - _Requirements: F16-1.3_

  - [-] 1.4 Validate benchmark compilation
    - Run `cargo bench --no-run` to verify all benchmarks compile
    - Fix any compilation errors
    - Verify benchmark structure is correct
    - _Requirements: F16-1.4_

- [x] 2. CLI Dispatch Benchmarks

  - Implement benchmarks for command-line interface performance
  - Measure startup, parsing, routing, and execution phases separately
  - Use realistic command invocations with typical argument patterns
  - _Requirements: F16-3.1, F16-3.2, F16-3.3_

  - [x] 2.1 Implement CLI startup benchmark
    - Create `benches/cli/startup.rs`
    - Benchmark time from process start to command execution
    - Use Criterion.rs to measure startup time
    - Ensure minimum 100 iterations
    - _Requirements: F16-3.1, F16-2.2_

  - [x] 2.2 Implement argument parsing benchmark

    - Create `benches/cli/parsing.rs`
    - Benchmark time to parse command-line arguments
    - Use realistic argument patterns (flags, options, values)
    - Ensure minimum 100 iterations
    - _Requirements: F16-3.1, F16-2.2_

  - [x] 2.3 Implement command routing benchmark

    - Create `benches/cli/routing.rs`
    - Benchmark time to route command to handler
    - Test multiple command types
    - Ensure minimum 100 iterations
    - _Requirements: F16-3.1, F16-2.2_

  - [ ] 2.4 Implement full CLI dispatch benchmark
    - Create `benches/cli/dispatch.rs`
    - Benchmark end-to-end CLI dispatch time
    - Include startup, parsing, routing, and execution
    - Ensure minimum 100 iterations
    - _Requirements: F16-3.1, F16-3.2, F16-2.2_

  - [x] 2.5 Write property tests for CLI benchmarks
    - **Property 4: CLI Phase Timing Breakdown**
    - **Validates: Requirements F16-3.3**
    - Create `tests/properties/cli_benchmarks.rs`
    - Verify all CLI benchmarks include timing for startup, parsing, routing, execution phases
    - Run 100+ iterations to verify property holds

- [x] 3. Core Generation Benchmarks
  - Implement benchmarks for core generation logic
  - Measure template generation, pattern extraction, and code generation
  - Ensure statistical significance with minimum 100 iterations
  - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 3.1 Implement template generation benchmark

    - Create `benches/core/template.rs`
    - Benchmark time to generate from template
    - Use representative template inputs
    - Ensure minimum 100 iterations
    - Collect mean, median, stddev metrics
    - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 3.2 Implement pattern extraction benchmark

    - Create `benches/core/patterns.rs`
    - Benchmark time to extract patterns from input
    - Use representative pattern inputs
    - Ensure minimum 100 iterations
    - Collect mean, median, stddev metrics
    - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 3.3 Implement code generation benchmark

    - Create `benches/core/generation.rs`
    - Benchmark time to generate code output
    - Use representative generation inputs
    - Ensure minimum 100 iterations
    - Collect mean, median, stddev metrics
    - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 3.4 Implement full generation pipeline benchmark

    - Create `benches/core/pipeline.rs`
    - Benchmark end-to-end generation pipeline
    - Include template, pattern, and code generation
    - Ensure minimum 100 iterations
    - Collect mean, median, stddev metrics
    - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 3.5 Write property tests for core benchmarks

    - **Property 2: Benchmark Metrics Completeness**
    - **Validates: Requirements F16-2.3**
    - Create `tests/properties/core_benchmarks.rs`
    - Verify all core benchmarks include mean, median, stddev metrics
    - Run 100+ iterations to verify property holds

- [x] 4. Infrastructure Benchmarks
  - Implement benchmarks for standards validation and infrastructure operations
  - Measure configuration loading and metadata processing
  - Ensure at least 5 critical execution paths are covered (with CLI + Core benchmarks)
  - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 4.1 Implement standards validation benchmark

    - Create `benches/infrastructure/validation.rs`
    - Benchmark time to validate against standards
    - Use representative validation inputs
    - Ensure minimum 100 iterations
    - Collect mean, median, stddev metrics
    - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 4.2 Implement configuration loading benchmark
    - Create `benches/infrastructure/config.rs`
    - Benchmark time to load and parse configuration
    - Use representative configuration files
    - Ensure minimum 100 iterations
    - Collect mean, median, stddev metrics
    - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 4.3 Implement metadata processing benchmark
    - Create `benches/infrastructure/metadata.rs`
    - Benchmark time to process metadata
    - Use representative metadata inputs
    - Ensure minimum 100 iterations
    - Collect mean, median, stddev metrics
    - _Requirements: F16-2.1, F16-2.2, F16-2.3_

  - [x] 4.4 Write property tests for infrastructure benchmarks

    - **Property 1: Benchmark Iteration Minimum**
    - **Validates: Requirements F16-2.2**
    - Create `tests/properties/infrastructure_benchmarks.rs`
    - Verify all infrastructure benchmarks run ≥100 iterations
    - Run 100+ iterations to verify property holds
-

- [x] 5. Baseline Management


  - Implement baseline file format and metadata collection
  - Create initial baseline for regression detection
  - Enable reproducibility with system specifications
  - _Requirements: F16-4.1, F16-4.2_

  - [x] 5.1 Implement baseline file format and serialization


    - Create `src/benchmarking/baseline.rs` module
    - Define `BaselineMetadata` struct with Rust version, system, CPU, timestamp, creator
    - Define `BenchmarkResult` struct with name, mean, median, stddev, min, max
    - Implement JSON serialization/deserialization using `serde_json`
    - Implement baseline file I/O operations
    - _Requirements: F16-4.1, F16-4.2_


  - [x] 5.2 Implement baseline metadata collection

    - Create function to collect Rust version (via `rustc --version`)
    - Create function to collect system information (OS, architecture)
    - Create function to collect CPU information
    - Create function to generate timestamp
    - Create function to record creator information
    - _Requirements: F16-4.2_


  - [x] 5.3 Create initial baseline file

    - Run all benchmarks to completion
    - Collect results with metadata
    - Generate `benches/baseline.json` with all benchmark results
    - Verify baseline file format is correct
    - Commit baseline file to version control
    - _Requirements: F16-4.1, F16-4.2_


  - [x] 5.4 Write unit tests for baseline operations

    - Create `tests/baseline_operations.rs`
    - Test baseline file serialization/deserialization
    - Test metadata collection functions
    - Test baseline file I/O operations
    - Verify baseline format is correct
-

- [x] 6. Regression Detection and Reporting


  - Implement regression detection with 5% threshold
  - Generate human-readable reports with timing units
  - Provide optimization suggestions for slowest operations
  - _Requirements: F16-4.3, F16-4.4, F16-2.4, F16-3.4_

  - [x] 6.1 Implement regression detection (5% threshold)


    - Create `src/benchmarking/regression.rs` module
    - Implement function to compare current vs baseline results
    - Implement 5% threshold detection logic
    - Create `RegressionReport` struct with benchmark name, baseline, current, change %, is_regression flag
    - _Requirements: F16-4.3, F16-4.4_


  - [x] 6.2 Implement regression report generation

    - Create function to generate regression report from comparison results
    - Include all regressions (changes > 5%)
    - Include performance improvements (changes < -5%)
    - Include stable benchmarks (changes within ±5%)
    - _Requirements: F16-4.4_



  - [x] 6.3 Implement human-readable report formatting

    - Create function to format timing values with appropriate units (µs, ms, s)
    - Create function to format regression report for console output
    - Include comparison against baseline
    - Include optimization suggestions for slowest operations
    - _Requirements: F16-2.4, F16-3.4_


  - [x] 6.4 Write property tests for regression detection

    - **Property 5: Regression Detection Threshold**
    - **Validates: Requirements F16-4.3**
    - **Property 6: Regression Reporting**
    - **Validates: Requirements F16-4.4**
    - Create `tests/properties/regression_detection.rs`
    - Verify changes > 5% are flagged as regressions
    - Verify changes < 5% are not flagged
    - Verify all regressions are reported with suggestions
    - Run 100+ iterations to verify properties hold

- [x] 7. Checkpoint - Ensure all tests pass




  - Ensure all tests pass, ask the user if questions arise.
