# Performance Profiling Troubleshooting Guide

This guide provides solutions for common issues encountered when using the performance profiling system.

## Table of Contents

1. [Installation Issues](#installation-issues)
2. [Profiling Execution Issues](#profiling-execution-issues)
3. [Data Collection Issues](#data-collection-issues)
4. [Report Generation Issues](#report-generation-issues)
5. [Baseline Issues](#baseline-issues)
6. [Performance Issues](#performance-issues)
7. [Platform-Specific Issues](#platform-specific-issues)
8. [Getting Help](#getting-help)

---

## Installation Issues

### Issue: "perf: command not found"

**Symptoms**: Error when running profiling commands

**Causes**:
- Profiling tools not installed
- Tools not in system PATH
- Incorrect installation

**Solutions**:

1. **Verify installation**:
   ```bash
   which perf
   which flamegraph
   ```

2. **Reinstall tools**:
   ```bash
   # Ubuntu/Debian
   sudo apt-get update
   sudo apt-get install -y linux-tools-generic flamegraph
   
   # Fedora/RHEL
   sudo dnf install -y perf flamegraph
   
   # macOS
   brew install perf flamegraph
   ```

3. **Add to PATH**:
   ```bash
   # If tools are installed but not in PATH
   export PATH="$PATH:/usr/lib/linux-tools/$(uname -r)"
   ```

4. **Check installation**:
   ```bash
   perf --version
   flamegraph --version
   ```

### Issue: "Permission denied" during tool installation

**Symptoms**: Cannot install profiling tools due to permissions

**Causes**:
- Insufficient permissions
- Sudo not available
- Package manager issues

**Solutions**:

1. **Use sudo**:
   ```bash
   sudo apt-get install -y linux-tools-generic flamegraph
   ```

2. **Check sudo access**:
   ```bash
   sudo -l
   ```

3. **Use alternative installation method**:
   ```bash
   # Build from source
   git clone https://github.com/brendangregg/FlameGraph.git
   export PATH="$PATH:$(pwd)/FlameGraph"
   ```

### Issue: "Unsupported platform" error

**Symptoms**: Profiling tools not available for your OS

**Causes**:
- Running on unsupported platform (Windows without WSL2)
- Missing platform-specific dependencies

**Solutions**:

1. **Use WSL2 on Windows**:
   ```bash
   # Install WSL2
   wsl --install
   
   # Inside WSL2, install tools
   sudo apt-get install -y linux-tools-generic flamegraph
   ```

2. **Use Docker**:
   ```bash
   docker run -it ubuntu:latest bash
   apt-get update
   apt-get install -y linux-tools-generic flamegraph
   ```

3. **Use alternative profiling tools**:
   - macOS: Use Instruments or DTrace
   - Windows: Use Windows Performance Analyzer

---

## Profiling Execution Issues

### Issue: "No samples collected" in profiling data

**Symptoms**: Profiling completes but generates empty or minimal data

**Causes**:
- Profiling duration too short
- Sample rate too low
- Profiling not enabled
- Process terminated early

**Solutions**:

1. **Increase profiling duration**:
   ```bash
   cargo run --release -- profile --workflow generation --duration 30s
   ```

2. **Increase sample rate**:
   ```bash
   cargo run --release -- profile --workflow generation --sample-rate 199
   ```

3. **Verify profiling is enabled**:
   ```bash
   export PROFILING_ENABLED=true
   cargo run --release -- profile --workflow generation
   ```

4. **Check process execution**:
   ```bash
   # Monitor process during profiling
   top -p $(pgrep -f "cargo run")
   ```

### Issue: "Permission denied" when running perf

**Symptoms**: Error when trying to profile: "Permission denied"

**Causes**:
- Insufficient permissions for profiling
- Kernel security restrictions
- SELinux or AppArmor restrictions

**Solutions**:

1. **Run with sudo**:
   ```bash
   sudo cargo run --release -- profile --workflow generation
   ```

2. **Enable unprivileged profiling** (Linux):
   ```bash
   # Temporarily enable
   echo 1 | sudo tee /proc/sys/kernel/perf_event_paranoid
   
   # Permanently enable (add to /etc/sysctl.conf)
   echo "kernel.perf_event_paranoid = 1" | sudo tee -a /etc/sysctl.conf
   sudo sysctl -p
   ```

3. **Check SELinux/AppArmor**:
   ```bash
   # Check SELinux status
   getenforce
   
   # Temporarily disable
   sudo setenforce 0
   
   # Check AppArmor status
   sudo aa-status
   ```

### Issue: Profiling hangs or takes too long

**Symptoms**: Profiling process doesn't complete or takes excessive time

**Causes**:
- Profiling duration too long
- Workflow is I/O bound
- System under heavy load
- Deadlock in profiling code

**Solutions**:

1. **Reduce profiling duration**:
   ```bash
   cargo run --release -- profile --workflow generation --duration 10s
   ```

2. **Reduce sample rate**:
   ```bash
   cargo run --release -- profile --workflow generation --sample-rate 49
   ```

3. **Check system load**:
   ```bash
   top
   iostat -x 1
   ```

4. **Kill hanging process**:
   ```bash
   pkill -f "cargo run.*profile"
   ```

### Issue: "Out of memory" during profiling

**Symptoms**: Profiling process killed due to memory exhaustion

**Causes**:
- Profiling data too large
- Memory leak in profiling code
- System memory insufficient

**Solutions**:

1. **Reduce sample rate**:
   ```bash
   cargo run --release -- profile --workflow generation --sample-rate 49
   ```

2. **Reduce profiling duration**:
   ```bash
   cargo run --release -- profile --workflow generation --duration 10s
   ```

3. **Reduce input size**:
   ```bash
   cargo run --release -- profile --workflow generation --input-size 100
   ```

4. **Increase system memory**:
   ```bash
   # Check available memory
   free -h
   
   # Add swap space if needed
   sudo fallocate -l 4G /swapfile
   sudo chmod 600 /swapfile
   sudo mkswap /swapfile
   sudo swapon /swapfile
   ```

---

## Data Collection Issues

### Issue: "Perf data file not found"

**Symptoms**: Error when trying to read profiling data

**Causes**:
- Profiling data not written to disk
- Incorrect output path
- File permissions issue

**Solutions**:

1. **Check output directory**:
   ```bash
   ls -la profiling/data/
   ```

2. **Verify output path**:
   ```bash
   cargo run --release -- profile --workflow generation --output profiling/reports/test
   ls -la profiling/reports/
   ```

3. **Check file permissions**:
   ```bash
   chmod 644 profiling/data/*.perf
   ```

### Issue: "Invalid perf data format"

**Symptoms**: Error when parsing profiling data

**Causes**:
- Corrupted profiling data
- Incompatible perf version
- Incomplete data collection

**Solutions**:

1. **Verify perf data**:
   ```bash
   perf report -i profiling/data/test.perf
   ```

2. **Regenerate profiling data**:
   ```bash
   rm profiling/data/*.perf
   cargo run --release -- profile --workflow generation
   ```

3. **Check perf version compatibility**:
   ```bash
   perf --version
   ```

### Issue: "No stack samples found"

**Symptoms**: Flamegraph generation fails with "No stack samples found"

**Causes**:
- Perf data collection failed
- Sample rate too low
- Profiling duration too short

**Solutions**:

1. **Verify perf data collection**:
   ```bash
   perf report -i profiling/data/test.perf
   ```

2. **Increase sample rate**:
   ```bash
   cargo run --release -- profile --workflow generation --sample-rate 199
   ```

3. **Increase profiling duration**:
   ```bash
   cargo run --release -- profile --workflow generation --duration 30s
   ```

---

## Report Generation Issues

### Issue: "Flamegraph generation failed"

**Symptoms**: Error when generating flamegraph visualization

**Causes**:
- Flamegraph tool not installed
- Invalid perf data
- Insufficient disk space

**Solutions**:

1. **Verify flamegraph installation**:
   ```bash
   flamegraph --version
   ```

2. **Reinstall flamegraph**:
   ```bash
   sudo apt-get install -y flamegraph
   ```

3. **Check disk space**:
   ```bash
   df -h profiling/
   ```

4. **Manually generate flamegraph**:
   ```bash
   perf script -i profiling/data/test.perf | flamegraph > profiling/reports/test-flamegraph.svg
   ```

### Issue: "Report generation timeout"

**Symptoms**: Report generation takes too long or times out

**Causes**:
- Large profiling dataset
- Slow disk I/O
- Complex analysis

**Solutions**:

1. **Reduce dataset size**:
   ```bash
   cargo run --release -- profile --workflow generation --duration 10s
   ```

2. **Check disk performance**:
   ```bash
   iostat -x 1
   ```

3. **Increase timeout**:
   ```bash
   export PROFILING_REPORT_TIMEOUT=300
   cargo run --release -- profile --workflow generation
   ```

### Issue: "HTML report not rendering"

**Symptoms**: HTML report opens but doesn't display correctly

**Causes**:
- Browser compatibility issue
- Corrupted HTML file
- Missing CSS/JavaScript

**Solutions**:

1. **Try different browser**:
   ```bash
   firefox profiling/reports/test-profile.html
   ```

2. **Regenerate report**:
   ```bash
   rm profiling/reports/test-profile.html
   cargo run --release -- profile --workflow generation
   ```

3. **Check HTML file**:
   ```bash
   file profiling/reports/test-profile.html
   head -20 profiling/reports/test-profile.html
   ```

---

## Baseline Issues

### Issue: "Baseline not found"

**Symptoms**: Error when comparing against baseline

**Causes**:
- Baseline not recorded
- Incorrect baseline ID
- Baseline file deleted

**Solutions**:

1. **List available baselines**:
   ```bash
   cargo run --release -- profile --list-baselines
   ```

2. **Record baseline**:
   ```bash
   cargo run --release -- profile --baseline --workflow generation
   ```

3. **Check baseline directory**:
   ```bash
   ls -la profiling/baselines/
   ```

### Issue: "Baseline comparison shows unexpected results"

**Symptoms**: Comparison results don't match expectations

**Causes**:
- Different workload parameters
- Different system configuration
- Baseline from different code version

**Solutions**:

1. **Verify baseline metadata**:
   ```bash
   cargo run --release -- profile --show-baseline v1.0.0
   ```

2. **Use same parameters**:
   ```bash
   # Record baseline with specific parameters
   cargo run --release -- profile --baseline --workflow generation --input-size 1000
   
   # Compare with same parameters
   cargo run --release -- profile --workflow generation --input-size 1000 --compare-baseline
   ```

3. **Check system configuration**:
   ```bash
   uname -a
   lscpu
   free -h
   ```

### Issue: "Cannot write baseline to version control"

**Symptoms**: Error when storing baseline in version control

**Causes**:
- Git not initialized
- No write permissions
- Disk space issue

**Solutions**:

1. **Initialize git repository**:
   ```bash
   git init
   ```

2. **Check write permissions**:
   ```bash
   ls -la profiling/baselines/
   chmod 755 profiling/baselines/
   ```

3. **Check disk space**:
   ```bash
   df -h
   ```

---

## Performance Issues

### Issue: Profiling overhead too high

**Symptoms**: Profiling adds significant overhead to execution time

**Causes**:
- Sample rate too high
- Memory profiling enabled
- Flamegraph generation enabled

**Solutions**:

1. **Reduce sample rate**:
   ```bash
   export PROFILING_SAMPLE_RATE=49
   cargo run --release -- profile --workflow generation
   ```

2. **Disable memory profiling**:
   ```bash
   export PROFILING_MEMORY=false
   cargo run --release -- profile --workflow generation
   ```

3. **Disable flamegraph generation**:
   ```bash
   export PROFILING_FLAMEGRAPH=false
   cargo run --release -- profile --workflow generation
   ```

### Issue: Profiling data too large

**Symptoms**: Profiling data files consume excessive disk space

**Causes**:
- Long profiling duration
- High sample rate
- Large number of functions

**Solutions**:

1. **Reduce profiling duration**:
   ```bash
   cargo run --release -- profile --workflow generation --duration 10s
   ```

2. **Reduce sample rate**:
   ```bash
   cargo run --release -- profile --workflow generation --sample-rate 49
   ```

3. **Clean up old data**:
   ```bash
   find profiling/data -mtime +7 -delete
   ```

---

## Platform-Specific Issues

### macOS Issues

#### Issue: "Instruments not available"

**Symptoms**: Profiling tools not available on macOS

**Causes**:
- Xcode Command Line Tools not installed
- Incompatible macOS version

**Solutions**:

1. **Install Xcode Command Line Tools**:
   ```bash
   xcode-select --install
   ```

2. **Use Homebrew tools**:
   ```bash
   brew install perf flamegraph
   ```

### Linux Issues

#### Issue: "Kernel too old for perf"

**Symptoms**: Perf version incompatible with kernel

**Causes**:
- Old kernel version
- Perf version mismatch

**Solutions**:

1. **Update kernel**:
   ```bash
   sudo apt-get update
   sudo apt-get upgrade
   ```

2. **Update perf**:
   ```bash
   sudo apt-get install -y linux-tools-generic
   ```

### Windows Issues

#### Issue: "Profiling not supported on Windows"

**Symptoms**: Profiling tools not available on Windows

**Causes**:
- Windows native profiling tools different from Linux
- WSL2 not installed

**Solutions**:

1. **Use WSL2**:
   ```bash
   wsl --install
   ```

2. **Use Windows Performance Analyzer**:
   - Install Windows Performance Toolkit
   - Use `wpr` and `wpa` commands

3. **Use Docker**:
   ```bash
   docker run -it ubuntu:latest bash
   ```

---

## Getting Help

### Diagnostic Commands

Run these commands to gather diagnostic information:

```bash
# Check system information
uname -a
lscpu
free -h

# Check tool versions
perf --version
flamegraph --version
rustc --version
cargo --version

# Check profiling configuration
cat profiling/config.toml

# Check recent profiling logs
tail -50 profiling/logs/profiling.log

# Check perf configuration
perf config list

# Test profiling with verbose output
perf record -v -F 99 -o profiling/data/test.perf sleep 1
```

### Collecting Debug Information

When reporting issues, include:

1. **System information**:
   ```bash
   uname -a
   lscpu
   free -h
   ```

2. **Tool versions**:
   ```bash
   perf --version
   flamegraph --version
   rustc --version
   ```

3. **Error messages**: Full error output from profiling command

4. **Profiling logs**: Contents of `profiling/logs/profiling.log`

5. **Configuration**: Contents of `profiling/config.toml`

### Reporting Issues

When reporting profiling issues:

1. Include diagnostic information from above
2. Provide exact command that failed
3. Include full error message
4. Describe expected vs. actual behavior
5. Include steps to reproduce

### Additional Resources

- **Perf Documentation**: `man perf`
- **Flamegraph Guide**: http://www.brendangregg.com/flamegraphs.html
- **Linux Profiling**: http://www.brendangregg.com/linuxperf.html
- **Rust Profiling**: https://nnethercote.github.io/perf-book/

---

## Quick Reference

| Issue | Quick Fix |
|-------|-----------|
| Tools not found | `sudo apt-get install -y linux-tools-generic flamegraph` |
| Permission denied | `echo 1 \| sudo tee /proc/sys/kernel/perf_event_paranoid` |
| No samples collected | Increase duration: `--duration 30s` |
| Out of memory | Reduce sample rate: `--sample-rate 49` |
| Flamegraph fails | Verify perf data: `perf report -i profiling/data/test.perf` |
| Baseline not found | List baselines: `cargo run --release -- profile --list-baselines` |
| Report timeout | Reduce dataset: `--duration 10s` |
| Profiling hangs | Kill process: `pkill -f "cargo run.*profile"` |
