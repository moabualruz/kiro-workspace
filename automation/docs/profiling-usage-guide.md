# Performance Profiling Usage Guide

This guide demonstrates how to use the performance profiling system to analyze execution paths, identify bottlenecks, and track performance improvements.

## Table of Contents

1. [Quick Start](#quick-start)
2. [Basic Profiling](#basic-profiling)
3. [Profiling Different Workflows](#profiling-different-workflows)
4. [Interpreting Profiling Reports](#interpreting-profiling-reports)
5. [Baseline Comparisons](#baseline-comparisons)
6. [Advanced Usage](#advanced-usage)
7. [Examples](#examples)

---

## Quick Start

Get started with profiling in 5 minutes:

```bash
# 1. Navigate to automation directory
cd automation

# 2. Build the project
cargo build --release

# 3. Profile a sample workflow
cargo run --release -- profile --workflow sample

# 4. View the generated report
open profiling/reports/sample-profile.html

# 5. View the flamegraph
open profiling/reports/sample-profile-flamegraph.svg
```

---

## Basic Profiling

### Profile a Single Workflow

Profile a specific workflow to analyze its execution:

```bash
# Profile the 'generation' workflow
cargo run --release -- profile --workflow generation

# Profile with custom output name
cargo run --release -- profile --workflow generation --output profiling/reports/generation-v1

# Profile with specific duration
cargo run --release -- profile --workflow generation --duration 30s

# Profile with higher sample rate
cargo run --release -- profile --workflow generation --sample-rate 199
```

### Profile with Custom Parameters

Customize profiling behavior:

```bash
# Profile with memory profiling enabled
cargo run --release -- profile --workflow generation --memory

# Profile with specific input size
cargo run --release -- profile --workflow generation --input-size 1000

# Profile with concurrency level
cargo run --release -- profile --workflow generation --concurrency 4

# Combine options
cargo run --release -- profile \
  --workflow generation \
  --duration 60s \
  --sample-rate 199 \
  --memory \
  --concurrency 4
```

### Output Files

Profiling generates multiple output files:

```
profiling/reports/
├── generation-profile.md              # Markdown summary report
├── generation-profile.html            # HTML report with interactive tables
├── generation-profile-flamegraph.svg  # Flamegraph visualization
└── generation-profile-detailed.md     # Detailed metrics and recommendations
```

---

## Profiling Different Workflows

### Available Workflows

Profile different workflow types to understand their performance characteristics:

```bash
# Profile code generation workflow
cargo run --release -- profile --workflow generation

# Profile validation workflow
cargo run --release -- profile --workflow validation

# Profile transformation workflow
cargo run --release -- profile --workflow transformation

# Profile analysis workflow
cargo run --release -- profile --workflow analysis

# Profile all workflows
cargo run --release -- profile --workflow all
```

### Workflow-Specific Profiling

Each workflow has specific profiling options:

#### Generation Workflow

```bash
# Profile with different input sizes
cargo run --release -- profile --workflow generation --input-size 100
cargo run --release -- profile --workflow generation --input-size 1000
cargo run --release -- profile --workflow generation --input-size 10000

# Profile with different concurrency levels
cargo run --release -- profile --workflow generation --concurrency 1
cargo run --release -- profile --workflow generation --concurrency 4
cargo run --release -- profile --workflow generation --concurrency 8
```

#### Validation Workflow

```bash
# Profile validation with different rule sets
cargo run --release -- profile --workflow validation --rules strict
cargo run --release -- profile --workflow validation --rules standard
cargo run --release -- profile --workflow validation --rules lenient
```

#### Transformation Workflow

```bash
# Profile transformation with different strategies
cargo run --release -- profile --workflow transformation --strategy parallel
cargo run --release -- profile --workflow transformation --strategy sequential
```

---

## Interpreting Profiling Reports

### Report Structure

Each profiling report contains:

1. **Summary Section**: Overview of profiling results
   - Total execution time
   - Number of functions profiled
   - Number of bottlenecks identified
   - Top 10 functions by CPU time

2. **Bottleneck Analysis**: Functions consuming >5% of total time
   - Function name and CPU percentage
   - Call count and average time per call
   - Call chain (how the function is reached)
   - Optimization recommendations

3. **Detailed Metrics**: Complete function timing data
   - All functions sorted by CPU time
   - Memory allocations and deallocations
   - Call counts and average times

4. **Recommendations**: Specific optimization strategies
   - Caching opportunities
   - Algorithm improvements
   - Parallelization opportunities
   - Memory optimization suggestions

### Reading the Flamegraph

The flamegraph visualization shows:

- **Width**: Represents CPU time spent in each function
- **Height**: Represents call stack depth
- **Color**: Random color for each function (helps distinguish functions)
- **Hover**: Shows function name, CPU time, and percentage

**Interpreting the flamegraph**:

```
┌─────────────────────────────────────────────────────────┐
│ main (100% - total execution time)                      │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────┐  ┌──────────────────┐              │
│ │ generate (60%)   │  │ validate (40%)   │              │
│ ├──────────────────┤  ├──────────────────┤              │
│ │ ┌──────┐ ┌──────┐│  │ ┌──────┐ ┌──────┐│              │
│ │ │parse │ │build ││  │ │check │ │report││              │
│ │ │(30%) │ │(30%) ││  │ │(25%) │ │(15%) ││              │
│ └─────────────────┘│  └──────────────────┘              │
└─────────────────────────────────────────────────────────┘
```

### Identifying Bottlenecks

Look for:

1. **Wide blocks**: Functions consuming significant CPU time
2. **Tall stacks**: Deep call chains that might be optimizable
3. **Repeated patterns**: Functions called many times with small overhead
4. **Unexpected functions**: Functions that shouldn't be expensive

### Metrics Interpretation

| Metric | Meaning | Action |
|--------|---------|--------|
| **CPU Time** | Total time spent in function | Optimize if >5% of total |
| **Call Count** | Number of times function called | Reduce calls if high |
| **Avg Time/Call** | Average time per invocation | Optimize if high |
| **Memory Allocated** | Memory allocated by function | Reduce allocations if high |
| **Memory Peak** | Peak memory usage | Reduce if causing pressure |

---

## Baseline Comparisons

### Recording a Baseline

Create a baseline for future comparisons:

```bash
# Record baseline for current version
cargo run --release -- profile --baseline --workflow generation

# Record baseline with version tag
cargo run --release -- profile --baseline --workflow generation --version v1.0.0

# Record baseline with notes
cargo run --release -- profile --baseline --workflow generation --notes "Optimized parsing"
```

### Comparing Against Baseline

Compare current performance against a recorded baseline:

```bash
# Compare against latest baseline
cargo run --release -- profile --workflow generation --compare-baseline

# Compare against specific baseline
cargo run --release -- profile --workflow generation --compare-baseline v1.0.0

# Generate comparison report
cargo run --release -- profile --workflow generation --compare-baseline --output profiling/reports/comparison
```

### Interpreting Comparison Reports

Comparison reports show:

1. **Improvements**: Functions that are now faster
   - Function name
   - Baseline time vs. current time
   - Improvement percentage

2. **Regressions**: Functions that are now slower
   - Function name
   - Baseline time vs. current time
   - Regression percentage

3. **Overall Summary**: Total performance change
   - Overall improvement/regression percentage
   - Number of improved functions
   - Number of regressed functions

### Baseline Management

```bash
# List all recorded baselines
cargo run --release -- profile --list-baselines

# View baseline details
cargo run --release -- profile --show-baseline v1.0.0

# Delete old baseline
cargo run --release -- profile --delete-baseline v0.9.0

# Export baseline for sharing
cargo run --release -- profile --export-baseline v1.0.0 --output baseline-v1.0.0.json
```

---

## Advanced Usage

### Profiling with Custom Workloads

Profile with specific workload parameters:

```bash
# Profile with large input
cargo run --release -- profile --workflow generation --input-size 100000

# Profile with high concurrency
cargo run --release -- profile --workflow generation --concurrency 16

# Profile with extended duration
cargo run --release -- profile --workflow generation --duration 120s

# Profile with specific iterations
cargo run --release -- profile --workflow generation --iterations 1000
```

### Continuous Profiling

Set up automated profiling for regression detection:

```bash
# Profile on every commit
git hook install pre-push profiling

# Profile on schedule (daily)
cron "0 2 * * * cd /path/to/automation && cargo run --release -- profile --workflow all --baseline"

# Profile in CI/CD pipeline
# See .github/workflows/profiling.yml for CI integration
```

### Profiling Specific Functions

Profile individual functions for detailed analysis:

```bash
# Profile specific function
cargo run --release -- profile --function parse_entity

# Profile function with call context
cargo run --release -- profile --function parse_entity --show-callers

# Profile function with detailed metrics
cargo run --release -- profile --function parse_entity --detailed
```

### Exporting Profiling Data

Export profiling data for external analysis:

```bash
# Export as JSON
cargo run --release -- profile --workflow generation --export json --output data.json

# Export as CSV
cargo run --release -- profile --workflow generation --export csv --output data.csv

# Export perf data
cargo run --release -- profile --workflow generation --export perf --output data.perf
```

---

## Examples

### Example 1: Profiling Generation Workflow

Profile the code generation workflow to identify bottlenecks:

```bash
# 1. Profile generation workflow
cargo run --release -- profile --workflow generation --duration 30s

# 2. View the report
cat profiling/reports/generation-profile.md

# 3. Identify bottlenecks (functions >5% of total time)
# Look for functions like: parse, validate, generate, format

# 4. Review recommendations
# Check suggested optimizations for each bottleneck

# 5. Implement optimizations
# Apply recommended changes to code

# 6. Record baseline after optimization
cargo run --release -- profile --baseline --workflow generation --version v1.1.0

# 7. Compare performance
cargo run --release -- profile --workflow generation --compare-baseline v1.0.0
```

### Example 2: Detecting Performance Regressions

Use profiling to detect performance regressions:

```bash
# 1. Record baseline for current version
cargo run --release -- profile --baseline --workflow generation --version v1.0.0

# 2. Make code changes
# ... modify code ...

# 3. Profile after changes
cargo run --release -- profile --workflow generation

# 4. Compare against baseline
cargo run --release -- profile --workflow generation --compare-baseline v1.0.0

# 5. Review comparison report
cat profiling/reports/generation-comparison.md

# 6. If regressions found, investigate and fix
# If improvements found, commit changes and update baseline
```

### Example 3: Optimizing High-Concurrency Workflows

Profile and optimize workflows with high concurrency:

```bash
# 1. Profile with different concurrency levels
cargo run --release -- profile --workflow generation --concurrency 1
cargo run --release -- profile --workflow generation --concurrency 4
cargo run --release -- profile --workflow generation --concurrency 8

# 2. Compare reports to find optimal concurrency
# Look for diminishing returns or contention issues

# 3. Identify lock contention or synchronization bottlenecks
# Check for functions with high call counts but low individual time

# 4. Implement optimizations
# Use lock-free data structures, reduce synchronization points

# 5. Re-profile to verify improvements
cargo run --release -- profile --workflow generation --concurrency 8
```

### Example 4: Memory Profiling

Profile memory usage to identify allocation hotspots:

```bash
# 1. Profile with memory profiling enabled
cargo run --release -- profile --workflow generation --memory

# 2. Review memory metrics in report
# Look for functions with high allocations

# 3. Identify allocation patterns
# Check for repeated allocations in loops

# 4. Implement optimizations
# Use object pools, pre-allocate buffers, reduce cloning

# 5. Re-profile to verify memory improvements
cargo run --release -- profile --workflow generation --memory
```

### Example 5: Comparing Multiple Workflows

Compare performance across different workflows:

```bash
# 1. Profile all workflows
cargo run --release -- profile --workflow all

# 2. Generate comparison report
cargo run --release -- profile --compare-workflows

# 3. Identify slowest workflows
# Review reports to find performance bottlenecks

# 4. Focus optimization efforts
# Prioritize workflows with highest impact

# 5. Track improvements over time
# Record baselines for each workflow
```

---

## Tips and Best Practices

### Profiling Tips

1. **Profile in release mode**: Always use `--release` for accurate measurements
2. **Run multiple times**: Profile multiple times to account for variance
3. **Use consistent workloads**: Profile with same input sizes and parameters for comparisons
4. **Profile on consistent hardware**: Use same machine for baseline comparisons
5. **Minimize background processes**: Close other applications to reduce noise

### Interpretation Tips

1. **Look for patterns**: Identify repeated functions or call chains
2. **Check percentages**: Focus on functions consuming >5% of total time
3. **Consider call counts**: High call counts with low individual time might be optimizable
4. **Review recommendations**: Use suggested optimizations as starting points
5. **Validate improvements**: Always re-profile after optimizations to verify gains

### Optimization Tips

1. **Start with bottlenecks**: Optimize functions consuming most time first
2. **Measure impact**: Profile before and after each optimization
3. **Consider trade-offs**: Balance performance with code complexity
4. **Use appropriate strategies**: Match optimization strategy to bottleneck type
5. **Document changes**: Record baseline and notes for each optimization

---

## Troubleshooting

For common issues and solutions, see [Profiling Troubleshooting Guide](profiling-troubleshooting.md).

For setup issues, see [Profiling Setup Guide](profiling-setup-guide.md).

---

## Next Steps

- Review [Profiling Best Practices](profiling-best-practices.md) for optimization strategies
- Check [Profiling Troubleshooting Guide](profiling-troubleshooting.md) for common issues
- Explore [Profiling Examples](profiling-usage-guide.md#examples) for more use cases
