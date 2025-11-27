# Performance Profiling Setup Guide

This guide provides step-by-step instructions for setting up and configuring the performance profiling system for the automation tool.

## Table of Contents

1. [Prerequisites](#prerequisites)
2. [Tool Installation](#tool-installation)
3. [Configuration](#configuration)
4. [Verification](#verification)
5. [Troubleshooting](#troubleshooting)

---

## Prerequisites

Before setting up profiling, ensure you have:

- **Rust 1.70+**: Required for building the profiling infrastructure
- **Linux/macOS**: Profiling tools are primarily available on Unix-like systems
- **Windows**: Limited profiling support; consider using WSL2 for full functionality
- **Administrator/sudo access**: Required for installing system profiling tools

### System Requirements

| Component | Requirement | Notes |
|-----------|-------------|-------|
| **CPU** | Any modern processor | Profiling works on x86_64 and ARM64 |
| **Memory** | 2GB minimum | Profiling data can consume 50-100MB per run |
| **Disk Space** | 500MB minimum | For profiling data, reports, and baselines |
| **OS** | Linux, macOS, or WSL2 | Windows native support is limited |

---

## Tool Installation

### Linux (Ubuntu/Debian)

Install the required profiling tools:

```bash
# Update package manager
sudo apt-get update

# Install perf (Linux performance analysis tool)
sudo apt-get install -y linux-tools-generic

# Install flamegraph (visualization tool)
sudo apt-get install -y flamegraph

# Verify installation
perf --version
flamegraph --version
```

### Linux (Fedora/RHEL)

```bash
# Install perf
sudo dnf install -y perf

# Install flamegraph
sudo dnf install -y flamegraph

# Verify installation
perf --version
flamegraph --version
```

### macOS

```bash
# Install Homebrew (if not already installed)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install perf (via Homebrew)
brew install perf

# Install flamegraph
brew install flamegraph

# Verify installation
perf --version
flamegraph --version
```

### Windows (WSL2)

If using Windows Subsystem for Linux 2:

```bash
# Inside WSL2 terminal, follow Linux installation steps
sudo apt-get update
sudo apt-get install -y linux-tools-generic flamegraph

# Verify installation
perf --version
flamegraph --version
```

### Building from Source

If package manager installation fails, build from source:

```bash
# Clone flamegraph repository
git clone https://github.com/brendangregg/FlameGraph.git
cd FlameGraph

# Add to PATH
export PATH="$PATH:$(pwd)"

# Verify
flamegraph.pl --version
```

---

## Configuration

### Environment Variables

Configure profiling behavior with environment variables:

```bash
# Enable profiling (default: false)
export PROFILING_ENABLED=true

# Set profiling output directory
export PROFILING_OUTPUT_DIR=./profiling/reports

# Set sample rate (samples per second, default: 99)
export PROFILING_SAMPLE_RATE=99

# Enable memory profiling (default: false)
export PROFILING_MEMORY=true

# Set flamegraph output format (default: svg)
export PROFILING_FLAMEGRAPH_FORMAT=svg
```

### Configuration File

Create a profiling configuration file at `profiling/config.toml`:

```toml
[profiling]
# Enable profiling
enabled = true

# Output directory for profiling data
output_directory = "./profiling/reports"

# Sample rate (samples per second)
sample_rate = 99

# Enable memory profiling
enable_memory_profiling = false

# Enable flamegraph generation
enable_flamegraph = true

# Flamegraph output format (svg, png, pdf)
flamegraph_format = "svg"

# Profiling data retention (days)
retention_days = 90

[profiling.thresholds]
# Bottleneck threshold (percentage of total time)
bottleneck_threshold = 5.0

# Flamegraph minimum threshold (percentage of total time)
flamegraph_min_threshold = 1.0

# Top-N functions to report
top_n_functions = 10
```

### Profiling Directory Structure

Create the profiling directory structure:

```bash
# Create profiling directories
mkdir -p profiling/baselines
mkdir -p profiling/reports
mkdir -p profiling/data

# Create README
cat > profiling/README.md << 'EOF'
# Performance Profiling Data

This directory contains profiling data, reports, and baselines for the automation tool.

## Directory Structure

- `baselines/`: Baseline metrics for performance comparison
- `reports/`: Generated profiling reports and visualizations
- `data/`: Raw profiling data files

## Baseline Format

Baselines are stored as JSON files with the following naming convention:
`baseline-YYYYMMDD-vX.Y.Z.json`

Example: `baseline-20241121-v1.0.0.json`

## Report Format

Reports are generated in markdown and HTML formats:
- `YYYYMMDD-workflow-type.md`: Markdown report
- `YYYYMMDD-workflow-type.html`: HTML report
- `YYYYMMDD-workflow-type-flamegraph.svg`: Flamegraph visualization

## Baseline Index

See `baseline-index.md` for a complete list of all recorded baselines.
EOF
```

---

## Verification

### Verify Tool Installation

Check that all required tools are installed and accessible:

```bash
# Check perf installation
perf --version

# Check flamegraph installation
flamegraph --version

# Check Rust installation
rustc --version
cargo --version
```

### Run Sample Profiling

Test the profiling system with a sample workflow:

```bash
# Navigate to automation directory
cd automation

# Build the project
cargo build --release

# Run profiling on a sample workflow
cargo run --release -- profile --workflow sample --output profiling/reports/sample-profile

# Verify output files were created
ls -la profiling/reports/
```

### Verify Flamegraph Generation

Check that flamegraph generation works:

```bash
# Generate a test flamegraph
perf record -F 99 -o profiling/data/test.perf sleep 1
perf script -i profiling/data/test.perf | flamegraph > profiling/reports/test-flamegraph.svg

# Verify SVG was created
file profiling/reports/test-flamegraph.svg
```

---

## Troubleshooting

### Common Issues and Solutions

#### Issue: "perf: command not found"

**Cause**: Profiling tools not installed or not in PATH

**Solution**:
```bash
# Reinstall perf
sudo apt-get install -y linux-tools-generic

# Add to PATH if needed
export PATH="$PATH:/usr/lib/linux-tools/$(uname -r)"
```

#### Issue: "Permission denied" when running perf

**Cause**: Insufficient permissions for profiling

**Solution**:
```bash
# Run with sudo
sudo perf record -F 99 -o profiling/data/test.perf sleep 1

# Or enable unprivileged profiling (Linux)
echo 1 | sudo tee /proc/sys/kernel/perf_event_paranoid
```

#### Issue: "flamegraph: command not found"

**Cause**: Flamegraph not installed or not in PATH

**Solution**:
```bash
# Reinstall flamegraph
sudo apt-get install -y flamegraph

# Or build from source
git clone https://github.com/brendangregg/FlameGraph.git
export PATH="$PATH:$(pwd)/FlameGraph"
```

#### Issue: "No samples collected" in profiling data

**Cause**: Sample rate too low or profiling duration too short

**Solution**:
```bash
# Increase sample rate
export PROFILING_SAMPLE_RATE=199

# Increase profiling duration
cargo run --release -- profile --workflow sample --duration 10s
```

#### Issue: Flamegraph generation fails with "No stack samples found"

**Cause**: Perf data collection failed or no samples recorded

**Solution**:
```bash
# Verify perf data was collected
perf report -i profiling/data/test.perf

# Try with higher sample rate
perf record -F 199 -o profiling/data/test.perf sleep 5
```

#### Issue: Out of memory during profiling

**Cause**: Profiling data too large for available memory

**Solution**:
```bash
# Reduce sample rate
export PROFILING_SAMPLE_RATE=49

# Reduce profiling duration
cargo run --release -- profile --workflow sample --duration 5s

# Increase system memory or use streaming analysis
```

### Getting Help

If you encounter issues not covered here:

1. Check the [Profiling Troubleshooting Guide](profiling-troubleshooting.md) for detailed solutions
2. Review profiling logs: `profiling/logs/profiling.log`
3. Run diagnostic checks: `cargo run --release -- profile --diagnose`
4. Check system configuration: `perf config list`

### Diagnostic Commands

Run these commands to diagnose profiling issues:

```bash
# Check perf configuration
perf config list

# Check system profiling limits
cat /proc/sys/kernel/perf_event_paranoid

# Check available profiling events
perf list

# Test profiling with verbose output
perf record -v -F 99 -o profiling/data/test.perf sleep 1

# Analyze perf data
perf report -i profiling/data/test.perf
```

---

## Next Steps

After completing setup:

1. Read the [Profiling Usage Guide](profiling-usage-guide.md) to learn how to profile workflows
2. Review [Profiling Best Practices](profiling-best-practices.md) for optimization strategies
3. Check [Profiling Examples](profiling-usage-guide.md#examples) for practical usage patterns
4. Set up baseline metrics: `cargo run --release -- profile --baseline --workflow sample`

---

## Additional Resources

- **Perf Documentation**: [man perf](https://man7.org/linux/man-pages/man1/perf.1.html)
- **Flamegraph Guide**: [Brendan Gregg's Flamegraph](http://www.brendangregg.com/flamegraphs.html)
- **Linux Profiling**: [Linux Performance Analysis](http://www.brendangregg.com/linuxperf.html)
- **Rust Profiling**: [Rust Performance Book](https://nnethercote.github.io/perf-book/)
