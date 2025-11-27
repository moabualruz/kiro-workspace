# Benchmark Suite

This directory contains the comprehensive benchmark suite for workspace-tools. The benchmarks measure performance across critical execution paths and CLI dispatch operations.

## Directory Structure

```
benches/
├── README.md                      # This file
├── criterion.toml                 # Criterion.rs configuration
├── baseline.json                  # Baseline metrics for regression detection
├── cli_benchmarks.rs              # CLI dispatch benchmarks
├── core_benchmarks.rs             # Core generation benchmarks
├── infrastructure_benchmarks.rs   # Infrastructure operation benchmarks
├── lib.rs                         # Benchmark module organization
├── cli/                           # CLI benchmark modules
├── core/                          # Core benchmark modules
├── infrastructure/                # Infrastructure benchmark modules
└── common/                        # Shared benchmark utilities
```

## Running Benchmarks

### Validate Benchmark Compilation

Verify that all benchmarks compile without errors:

```bash
cargo bench --no-run
```

This command compiles all benchmarks but does not execute them. Use this to quickly validate the benchmark code.

### Run All Benchmarks

Execute all benchmarks with default settings:

```bash
cargo bench
```

This runs all benchmarks in the suite and generates HTML reports in `target/criterion/`.

### Run Specific Benchmark

Run a single benchmark by name:

```bash
cargo bench -- cli_startup
```

### Run Benchmarks with Custom Settings

Run benchmarks with custom sample size or measurement time:

```bash
cargo bench -- --sample-size 200
cargo bench -- --measurement-time 10
```

### Compare Against Baseline

Compare current results against the baseline:

```bash
cargo bench -- --baseline default
```

## Benchmark Categories

### CLI Dispatch Benchmarks (`cli_benchmarks.rs`)

Measures command-line interface performance:

- **cli_startup**: Time from process start to command execution
- **cli_argument_parsing**: Time to parse command-line arguments
- **cli_command_routing**: Time to route command to handler
- **cli_full_dispatch**: End-to-end CLI dispatch time

These benchmarks simulate realistic command invocations with typical argument patterns.

### Core Generation Benchmarks (`core_benchmarks.rs`)

Measures core generation logic performance:

- **core_template_generation**: Time to generate from template
- **core_pattern_extraction**: Time to extract patterns from input
- **core_code_generation**: Time to generate code output
- **core_full_generation_pipeline**: End-to-end generation pipeline time

These benchmarks use representative input data for each operation.

### Infrastructure Benchmarks (`infrastructure_benchmarks.rs`)

Measures infrastructure operation performance:

- **infrastructure_standards_validation**: Time to validate against standards
- **infrastructure_configuration_loading**: Time to load and parse configuration
- **infrastructure_metadata_processing**: Time to process metadata

These benchmarks use representative configuration and metadata.

## Interpreting Results

### Benchmark Output

Each benchmark produces output showing:

- **mean**: Average execution time across all iterations
- **median**: Middle value of execution times
- **std dev**: Standard deviation (measure of variability)
- **min/max**: Minimum and maximum execution times

Example output:

```
cli_startup                 time:   [1.250 ms 1.260 ms 1.270 ms]
                            change: [-2.5% +0.1% +2.8%] (within noise)
```

### Understanding Metrics

- **Mean**: Use for overall performance assessment
- **Median**: More robust to outliers than mean
- **Std Dev**: Lower values indicate more consistent performance
- **Change**: Percentage change from baseline (if available)

### Regression Detection

Benchmarks automatically detect performance regressions:

- **Within noise**: Changes ±5% are considered normal variance
- **Regression**: Changes > +5% indicate performance degradation
- **Improvement**: Changes < -5% indicate performance improvement

## Baseline Management

### Creating a Baseline

The first benchmark run automatically creates a baseline:

```bash
cargo bench
```

This generates `target/criterion/baseline.json` with metrics and metadata.

### Baseline Metadata

The baseline includes:

- **rust_version**: Rust compiler version used
- **system**: Operating system and architecture
- **cpu**: CPU information
- **timestamp**: When the baseline was created
- **created_by**: Who created the baseline

### Updating Baseline

To update the baseline after optimization:

```bash
cargo bench -- --save-baseline optimized
```

Then compare against the new baseline:

```bash
cargo bench -- --baseline optimized
```

## Performance Analysis

### Identifying Bottlenecks

1. Run benchmarks: `cargo bench`
2. Review results for slowest operations
3. Check HTML reports in `target/criterion/` for detailed analysis
4. Look for operations with high standard deviation (inconsistent performance)

### Optimization Workflow

1. Identify slow benchmark
2. Optimize the code
3. Run benchmark again: `cargo bench -- <benchmark_name>`
4. Compare results against baseline
5. If improvement > 5%, commit optimization

### Regression Detection Workflow

1. Run benchmarks regularly (e.g., before releases)
2. Compare against baseline: `cargo bench -- --baseline default`
3. If regressions detected (> 5% slower):
   - Investigate the change
   - Identify the cause
   - Optimize or revert the change
4. Update baseline after optimization

## Troubleshooting

### Benchmark Compilation Fails

**Problem**: `cargo bench --no-run` fails with compilation errors

**Solution**:
1. Check error messages for missing imports or syntax errors
2. Verify benchmark code is valid Rust
3. Ensure all dependencies are available
4. Run `cargo check` to validate the project

### Benchmarks Run Very Slowly

**Problem**: Benchmarks take too long to complete

**Solution**:
1. Reduce sample size: `cargo bench -- --sample-size 50`
2. Reduce measurement time: `cargo bench -- --measurement-time 2`
3. Run specific benchmark: `cargo bench -- <name>`
4. Check for system load or other processes

### Inconsistent Results

**Problem**: Benchmark results vary significantly between runs

**Solution**:
1. Close other applications to reduce system noise
2. Increase sample size: `cargo bench -- --sample-size 200`
3. Check for background processes or system updates
4. Run benchmarks multiple times and average results

### Baseline File Missing

**Problem**: Comparison against baseline fails

**Solution**:
1. Run benchmarks to create baseline: `cargo bench`
2. Verify `target/criterion/baseline.json` exists
3. Check file permissions
4. Ensure sufficient disk space

### HTML Reports Not Generated

**Problem**: No HTML reports in `target/criterion/`

**Solution**:
1. Verify Criterion.rs is configured with `html_reports` feature
2. Check `Cargo.toml` for: `criterion = { version = "0.5", features = ["html_reports"] }`
3. Run benchmarks: `cargo bench`
4. Check `target/criterion/` directory

## Best Practices

### Writing Benchmarks

1. **Use `black_box()`**: Prevent compiler optimizations from skewing results
2. **Measure realistic operations**: Use representative input data
3. **Run enough iterations**: Criterion.rs defaults to 100 iterations (minimum)
4. **Avoid I/O in benchmarks**: Disk/network I/O adds noise
5. **Document what you're measuring**: Add comments explaining the benchmark

### Running Benchmarks

1. **Close other applications**: Reduce system noise
2. **Run multiple times**: Average results across runs
3. **Compare against baseline**: Always use baseline for regression detection
4. **Review HTML reports**: Detailed analysis available in `target/criterion/`
5. **Track trends**: Monitor performance over time

### Maintaining Benchmarks

1. **Update benchmarks with code changes**: Keep benchmarks synchronized
2. **Review regression reports**: Investigate any performance changes
3. **Update baseline after optimization**: Document performance improvements
4. **Archive old baselines**: Keep historical data for trend analysis
5. **Document optimization decisions**: Record why changes were made

## Performance Targets

Target performance metrics for critical operations:

- **CLI startup**: < 2 ms
- **Argument parsing**: < 1 ms
- **Command routing**: < 0.5 ms
- **Template generation**: < 10 ms
- **Pattern extraction**: < 5 ms
- **Code generation**: < 20 ms
- **Standards validation**: < 5 ms
- **Configuration loading**: < 10 ms

These targets are guidelines; adjust based on actual requirements and system capabilities.

## Further Reading

- [Criterion.rs Documentation](https://bheisler.github.io/criterion.rs/book/)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Performance Measurement Guide](../PERFORMANCE_MEASUREMENT_GUIDE.md)
