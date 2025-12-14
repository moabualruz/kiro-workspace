# Performance Profiling System

This directory contains the performance profiling infrastructure for the automation tool. It provides tools and utilities for profiling major execution paths, identifying bottlenecks, and establishing performance baselines.

## Overview

The profiling system enables:

- **Performance Analysis**: Identify bottlenecks in major execution paths
- **Flamegraph Visualization**: Visualize CPU time distribution
- **Baseline Tracking**: Record and compare performance metrics
- **Optimization Recommendations**: Get actionable optimization suggestions
- **Regression Detection**: Detect performance regressions

## Directory Structure

```
profiling/
├── README.md                          # This file
├── execute-profiling.sh               # Profiling execution script
├── generate-profiling-report.py       # Report generation script
└── reports/                           # Generated profiling reports
    ├── profiling-summary.md           # Summary report
    ├── profiling-detailed.md          # Detailed analysis
    ├── profiling-data.json            # Raw profiling data
    └── baseline-*.json                # Baseline metrics
```

## Quick Start

### Profile a Workflow

```bash
# Profile the generation workflow
wst profile --workflow generation

# Profile with detailed reports
wst profile --workflow generation --report

# Profile with custom iterations
wst profile --workflow generation --iterations 20
```

### Record Baseline

```bash
# Record baseline for future comparisons
wst profile --workflow generation --baseline record
```

### Compare Against Baseline

```bash
# Compare current performance against baseline
wst profile --workflow generation --baseline compare
```

## Profiling Reports

### Summary Report

The summary report (`profiling-summary.md`) provides:

- Overall execution metrics
- Top 10 most time-consuming functions
- Identified bottlenecks (>5% of total time)
- Optimization recommendations
- Next steps for optimization

### Detailed Report

The detailed report (`profiling-detailed.md`) provides:

- All function metrics
- Detailed bottleneck analysis
- Performance characteristics
- CPU and memory distribution
- Optimization strategies for each bottleneck
- Profiling methodology

### Data File

The data file (`profiling-data.json`) contains:

- Raw profiling metrics
- Function call counts and CPU times
- Memory usage information
- Bottleneck identification
- Optimization recommendations

## Profiling Tools

### Required Tools

- **flamegraph**: Visualization of CPU time distribution
- **Linux perf**: Hardware performance profiling

### Installation

```bash
# Install flamegraph
cargo install flamegraph

# Install perf (Linux)
sudo apt-get install linux-tools-generic

# Install perf (macOS)
brew install perf
```

### Verification

```bash
# Verify tools are installed
flamegraph --version
perf --version
```

## Profiling Workflows

### Generation Workflow

Profiles the code generation pipeline:

- Template rendering
- Code generation
- File writing
- Validation
- Parsing
- Formatting

**Typical bottlenecks:**
- Template rendering (20-30% of time)
- Code generation (15-25% of time)
- File I/O (10-20% of time)

### Validation Workflow

Profiles the validation pipeline:

- Schema validation
- Constraint checking
- Type checking
- Format validation
- Cross-reference checking

**Typical bottlenecks:**
- Schema validation (30-40% of time)
- Constraint checking (20-30% of time)
- Type checking (15-25% of time)

### Testing Workflow

Profiles the testing pipeline:

- Test execution
- Assertion checking
- Setup/teardown
- Result collection
- Report generation

**Typical bottlenecks:**
- Test execution (30-40% of time)
- Assertion checking (20-30% of time)
- Setup/teardown (15-25% of time)

## Optimization Strategies

### Caching

- Cache rendered templates
- Cache parsed configurations
- Cache validation results
- **Expected improvement:** 10-50%

### Algorithm Optimization

- Review algorithmic complexity
- Consider alternative algorithms
- Optimize data structures
- **Expected improvement:** 20-100%

### Parallelization

- Parallelize independent operations
- Use thread pools
- Consider async/await
- **Expected improvement:** 2-8x (depending on core count)

### Memory Optimization

- Reduce unnecessary allocations
- Use stack allocation where possible
- Optimize data layout
- **Expected improvement:** 5-20%

### I/O Optimization

- Batch I/O operations
- Use buffered I/O
- Consider asynchronous I/O
- **Expected improvement:** 10-50%

## Baseline Management

### Recording Baselines

```bash
# Record baseline
wst profile --workflow generation --baseline record

# Baseline is saved to: profiling/reports/baseline-generation-<timestamp>.json
```

### Comparing Against Baselines

```bash
# Compare against most recent baseline
wst profile --workflow generation --baseline compare

# Output shows:
# - Improvements (functions that got faster)
# - Regressions (functions that got slower)
# - Overall improvement percentage
```

### Baseline Format

```json
{
  "id": "baseline-generation-1234567890",
  "workflow": "generation",
  "timestamp": "2025-11-28T04:30:00Z",
  "total_execution_time_ms": 200.12,
  "function_metrics": [
    {
      "name": "template_rendering",
      "cpu_time": 45.20,
      "calls": 100,
      "memory": 2048,
      "percentage": 22.58
    }
  ]
}
```

## Performance Targets

### Generation Workflow

- **Total Time:** <250ms
- **Template Rendering:** <50ms
- **Code Generation:** <40ms
- **File I/O:** <30ms

### Validation Workflow

- **Total Time:** <200ms
- **Schema Validation:** <60ms
- **Constraint Checking:** <40ms
- **Type Checking:** <30ms

### Testing Workflow

- **Total Time:** <300ms
- **Test Execution:** <120ms
- **Assertion Checking:** <80ms
- **Setup/Teardown:** <50ms

## Troubleshooting

### Issue: "flamegraph not found"

**Solution:** Install flamegraph
```bash
cargo install flamegraph
```

### Issue: "perf: command not found"

**Solution:** Install perf tools
```bash
# Linux
sudo apt-get install linux-tools-generic

# macOS
brew install perf
```

### Issue: "Permission denied" when running perf

**Solution:** Configure perf permissions
```bash
# Option 1: Run with sudo
sudo wst profile --workflow generation

# Option 2: Configure perf permissions (Linux)
echo 0 | sudo tee /proc/sys/kernel/perf_event_paranoid
```

### Issue: Low profiling data quality

**Solution:** Increase sample rate or run longer workloads
```bash
# Increase iterations
wst profile --workflow generation --iterations 50

# Or use environment variable
export PROFILING_SAMPLE_RATE=999
```

## Best Practices

### Before Profiling

1. **Warm up the system:** Run the workflow once before profiling
2. **Minimize background processes:** Close unnecessary applications
3. **Use release builds:** Always profile with `--release`
4. **Establish baselines:** Record baseline metrics before optimizing

### During Profiling

1. **Profile realistic workloads:** Use representative input sizes
2. **Run multiple iterations:** Collect multiple samples
3. **Monitor system resources:** Watch CPU, memory, and I/O
4. **Document conditions:** Record system configuration

### After Profiling

1. **Review bottlenecks:** Focus on functions consuming >5% of time
2. **Analyze call chains:** Understand how bottlenecks are reached
3. **Prioritize optimizations:** Start with highest-impact recommendations
4. **Measure improvements:** Compare against baseline
5. **Iterate:** Repeat profiling to verify improvements

## Integration with CI/CD

### GitHub Actions Example

```yaml
- name: Profile Performance
  run: |
    wst profile --workflow generation --report
    wst profile --workflow generation --baseline compare

- name: Upload Profiling Reports
  uses: actions/upload-artifact@v2
  with:
    name: profiling-reports
    path: profiling/reports/
```

### GitLab CI Example

```yaml
profile:
  script:
    - wst profile --workflow generation --report
    - wst profile --workflow generation --baseline compare
  artifacts:
    paths:
      - profiling/reports/
```

## References

- [Profiling Best Practices](../../best-practices/rust/performance-optimization.md)
- [Flamegraph Documentation](https://www.brendangregg.com/flamegraphs.html)
- [Linux perf Documentation](https://perf.wiki.kernel.org/)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

## Contributing

To contribute improvements to the profiling system:

1. Profile your changes
2. Compare against baseline
3. Document performance impact
4. Submit pull request with profiling results

## License

This profiling system is part of the automation tool and follows the same license.
