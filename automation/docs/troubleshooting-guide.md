# Troubleshooting Guide for workspace-tools

This guide provides solutions for common issues and problems you might encounter when using workspace-tools.

## Table of Contents

1. [Installation Issues](#installation-issues)
2. [Build Issues](#build-issues)
3. [Command Issues](#command-issues)
4. [Performance Issues](#performance-issues)
5. [Platform-Specific Issues](#platform-specific-issues)
6. [Getting Help](#getting-help)

## Installation Issues

### Issue: "Rust not found" or "cargo not found"

**Symptoms**: Command not found error when trying to run `cargo` or `rustc`

**Solution**:
1. Install Rust from [rustup.rs](https://rustup.rs/)
2. Verify installation:
   ```bash
   rustc --version
   cargo --version
   ```
3. Ensure `~/.cargo/bin` is in your PATH

### Issue: "Permission denied" when running binary

**Symptoms**: Cannot execute the compiled binary

**Solution**:
- **Linux/macOS**: Make binary executable
  ```bash
  chmod +x target/release/wst
  ```
- **Windows**: Run from PowerShell or Command Prompt with appropriate permissions

### Issue: "Visual Studio Build Tools not found" (Windows)

**Symptoms**: Build fails with MSVC linker error

**Solution**:
1. Install Visual Studio Build Tools from [visualstudio.microsoft.com](https://visualstudio.microsoft.com/downloads/)
2. Select "Desktop development with C++" workload
3. Restart your terminal
4. Retry build

## Build Issues

### Issue: "error: linker `cc` not found"

**Symptoms**: Build fails with linker error

**Solution**:
- **Ubuntu/Debian**:
  ```bash
  sudo apt-get install build-essential
  ```
- **macOS**:
  ```bash
  xcode-select --install
  ```
- **Windows**: Install Visual Studio Build Tools (see above)

### Issue: "error: could not compile `workspace-tools`"

**Symptoms**: Compilation fails with various errors

**Solution**:
1. Update Rust:
   ```bash
   rustup update
   ```
2. Clean and rebuild:
   ```bash
   cargo clean
   cargo build --release
   ```
3. Check for conflicting dependencies:
   ```bash
   cargo tree
   ```

### Issue: "error: failed to fetch repository"

**Symptoms**: Cargo cannot download dependencies

**Solution**:
1. Check internet connection
2. Try again (temporary network issue)
3. Configure Cargo to use different registry:
   ```bash
   # Edit ~/.cargo/config.toml
   [source.crates-io]
   registry = "https://github.com/rust-lang/crates.io-index"
   ```

### Issue: Out of memory during build

**Symptoms**: Build process crashes or hangs

**Solution**:
1. Reduce parallelism:
   ```bash
   cargo build -j 1
   ```
2. Use incremental compilation:
   ```bash
   export CARGO_INCREMENTAL=1
   cargo build
   ```
3. Increase available memory or close other applications

## Command Issues

### Issue: "command not found" when running `wst`

**Symptoms**: `wst` command is not recognized

**Solution**:
1. Ensure binary is in PATH:
   ```bash
   export PATH="$PATH:$(pwd)/target/release"
   ```
2. Or install globally:
   ```bash
   cargo install --path .
   ```
3. Verify installation:
   ```bash
   wst --version
   ```

### Issue: "No such file or directory" when running command

**Symptoms**: Command fails with file not found error

**Solution**:
1. Verify file/directory exists:
   ```bash
   ls -la <path>
   ```
2. Use absolute paths instead of relative paths
3. Check for typos in path

### Issue: "Permission denied" when running command

**Symptoms**: Command fails with permission error

**Solution**:
1. Check file permissions:
   ```bash
   ls -la <file>
   ```
2. Grant read/write permissions:
   ```bash
   chmod 644 <file>
   chmod 755 <directory>
   ```
3. Run with appropriate privileges (use `sudo` if necessary)

### Issue: Command hangs or takes too long

**Symptoms**: Command doesn't complete or takes excessive time

**Solution**:
1. Check for large files or directories:
   ```bash
   du -sh <path>
   ```
2. Use `--filter` to limit scope:
   ```bash
   wst test --filter api
   ```
3. Run with `--verbose` to see progress:
   ```bash
   wst test --verbose
   ```
4. Interrupt with Ctrl+C and try again

## Performance Issues

### Issue: Slow test execution

**Symptoms**: Tests take longer than expected

**Solution**:
1. Run tests in parallel:
   ```bash
   cargo test -- --test-threads=4
   ```
2. Use release mode:
   ```bash
   cargo test --release
   ```
3. Profile to identify bottlenecks:
   ```bash
   wst profile --workflow generation
   ```

### Issue: High memory usage

**Symptoms**: Process uses excessive memory

**Solution**:
1. Reduce parallelism:
   ```bash
   cargo test -- --test-threads=1
   ```
2. Process files in batches instead of all at once
3. Use streaming for large files
4. Monitor memory usage:
   ```bash
   top -p $(pgrep wst)
   ```

### Issue: Slow file operations

**Symptoms**: File reading/writing is slow

**Solution**:
1. Use buffered I/O:
   ```rust
   let reader = BufReader::new(file);
   ```
2. Batch operations:
   ```rust
   let mut batch = Vec::new();
   for item in items {
       batch.push(item);
       if batch.len() >= 1000 {
           process_batch(&batch)?;
           batch.clear();
       }
   }
   ```
3. Use async I/O for concurrent operations

## Platform-Specific Issues

### Windows Issues

#### Issue: "The system cannot find the path specified"

**Solution**:
1. Use forward slashes in paths:
   ```bash
   wst scaffold --location projects/my-api
   ```
2. Or use backslashes with escaping:
   ```bash
   wst scaffold --location projects\\my-api
   ```

#### Issue: Long path names cause errors

**Solution**:
1. Enable long path support:
   ```powershell
   New-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -Name "LongPathsEnabled" -Value 1 -PropertyType DWORD -Force
   ```
2. Or use shorter paths

#### Issue: PowerShell execution policy prevents script execution

**Solution**:
1. Check current policy:
   ```powershell
   Get-ExecutionPolicy
   ```
2. Set to allow scripts:
   ```powershell
   Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
   ```

### Linux Issues

#### Issue: "Permission denied" for home directory

**Solution**:
1. Check directory permissions:
   ```bash
   ls -ld ~
   ```
2. Fix permissions:
   ```bash
   chmod 755 ~
   ```

#### Issue: Locale issues with non-ASCII characters

**Solution**:
1. Set UTF-8 locale:
   ```bash
   export LANG=en_US.UTF-8
   export LC_ALL=en_US.UTF-8
   ```
2. Or add to shell profile:
   ```bash
   echo 'export LANG=en_US.UTF-8' >> ~/.bashrc
   ```

### macOS Issues

#### Issue: "xcrun: error: unable to find utility"

**Solution**:
1. Install Xcode Command Line Tools:
   ```bash
   xcode-select --install
   ```
2. Accept Xcode license:
   ```bash
   sudo xcode-select --reset
   ```

#### Issue: "clang: error: unsupported option"

**Solution**:
1. Update Xcode:
   ```bash
   sudo softwareupdate -i -a
   ```
2. Or install latest Xcode from App Store

## Getting Help

### Debugging Steps

1. **Enable verbose output**:
   ```bash
   wst --verbose <command>
   ```

2. **Check logs**:
   ```bash
   export RUST_LOG=debug
   wst <command>
   ```

3. **Run with backtrace**:
   ```bash
   export RUST_BACKTRACE=1
   wst <command>
   ```

4. **Check version compatibility**:
   ```bash
   wst --version
   rustc --version
   cargo --version
   ```

### Reporting Issues

When reporting issues, include:

1. **System information**:
   ```bash
   uname -a
   rustc --version
   cargo --version
   wst --version
   ```

2. **Reproduction steps**:
   - Exact commands run
   - Expected behavior
   - Actual behavior

3. **Error output**:
   ```bash
   wst --verbose <command> 2>&1 | tee error.log
   ```

4. **Relevant files**:
   - Configuration files
   - Project structure
   - Error logs

### Resources

- **GitHub Issues**: [workspace-tools/issues](https://github.com/workspace-tools/workspace-tools/issues)
- **Documentation**: [docs/](./README.md)
- **Rust Documentation**: [doc.rust-lang.org](https://doc.rust-lang.org/)
- **Cargo Documentation**: [doc.rust-lang.org/cargo](https://doc.rust-lang.org/cargo/)

### Common Solutions

| Problem | Solution |
|---------|----------|
| Build fails | `cargo clean && cargo build --release` |
| Tests fail | `cargo test --all` |
| Linting fails | `cargo clippy -- -D warnings` |
| Formatting issues | `cargo fmt` |
| Dependency issues | `cargo update` |
| Cache issues | `cargo clean` |

## See Also

- [Installation Guide](./installation-guide.md) - Installation instructions
- [Getting Started Guide](../GETTING_STARTED.md) - Step-by-step setup
- [CLI Command Reference](./cli-command-reference.md) - Command documentation
- [Configuration Guide](./configuration-guide.md) - Configuration options
