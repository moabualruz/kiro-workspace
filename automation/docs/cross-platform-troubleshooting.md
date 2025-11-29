# Cross-Platform Build Troubleshooting

## Common Issues and Solutions

### Toolchain Issues

#### Missing Toolchains

**Symptom:** Error message "Some required toolchains are missing"

**Cause:** Required Rust toolchains are not installed via rustup

**Solution:**

1. Check which toolchains are missing:
   ```bash
   automation dev build toolchain-status
   ```

2. Install missing toolchains:
   ```bash
   # For each missing toolchain, run:
   rustup target add <toolchain-identifier>
   
   # Examples:
   rustup target add x86_64-unknown-linux-gnu
   rustup target add x86_64-apple-darwin
   rustup target add aarch64-apple-darwin
   rustup target add x86_64-pc-windows-msvc
   ```

3. Verify toolchains are installed:
   ```bash
   rustup target list | grep installed
   ```

4. Retry the build:
   ```bash
   automation dev build cross-platform
   ```

#### Toolchain Installation Fails

**Symptom:** Error when running `rustup target add`

**Cause:** 
- Rustup is not installed
- Network connectivity issues
- Insufficient disk space

**Solution:**

1. Verify rustup is installed:
   ```bash
   rustup --version
   ```

2. If not installed, install Rust:
   ```bash
   # Visit https://rustup.rs/ for installation instructions
   ```

3. Update rustup:
   ```bash
   rustup self update
   ```

4. Check network connectivity:
   ```bash
   ping github.com
   ```

5. Ensure sufficient disk space:
   ```bash
   # Linux/macOS
   df -h
   
   # Windows
   Get-Volume
   ```

### Compilation Issues

#### Compilation Fails for Specific Target

**Symptom:** Error message "Build failed: [target] Compilation Failed"

**Cause:**
- Platform-specific code issues
- Missing dependencies
- Incompatible compiler flags
- Insufficient system resources

**Solution:**

1. Check the error message for specific details
2. Try building the target individually:
   ```bash
   cargo build --target <rustup-target> --release
   ```

3. Check for platform-specific code:
   ```bash
   grep -r "#\[cfg" src/
   ```

4. Verify dependencies are available:
   ```bash
   cargo tree --target <rustup-target>
   ```

5. Check system resources:
   ```bash
   # Linux/macOS
   free -h
   
   # Windows
   Get-Process | Measure-Object -Property WorkingSet -Sum
   ```

#### Linker Errors

**Symptom:** Error message "linker error" or "undefined reference"

**Cause:**
- Missing system libraries
- Incompatible linker settings
- Platform-specific linking issues

**Solution:**

1. Install required system libraries:
   ```bash
   # Ubuntu/Debian
   sudo apt-get install build-essential
   
   # macOS
   xcode-select --install
   
   # Windows
   # Install Visual Studio Build Tools
   ```

2. Check linker configuration:
   ```bash
   cat .cargo/config.toml
   ```

3. Try with verbose output:
   ```bash
   RUSTFLAGS="-v" cargo build --target <rustup-target> --release
   ```

#### Out of Memory

**Symptom:** Error message "out of memory" or build process killed

**Cause:**
- Insufficient RAM for compilation
- Too many parallel jobs

**Solution:**

1. Reduce parallel jobs:
   ```bash
   cargo build --target <rustup-target> -j 1
   ```

2. Increase available memory:
   - Close other applications
   - Increase swap space (if available)
   - Use a machine with more RAM

3. Enable incremental compilation:
   ```bash
   export CARGO_INCREMENTAL=1
   cargo build --target <rustup-target> --release
   ```

### Configuration Issues

#### Configuration File Not Found

**Symptom:** Error message "Failed to load build targets"

**Cause:**
- Configuration file doesn't exist
- Incorrect file path
- File permissions issue

**Solution:**

1. Verify configuration file exists:
   ```bash
   ls -la build-config.toml
   ```

2. Check file path:
   ```bash
   # Use absolute path if relative path doesn't work
   automation dev build cross-platform --config /full/path/to/build-config.toml
   ```

3. Check file permissions:
   ```bash
   # Linux/macOS
   chmod 644 build-config.toml
   
   # Windows
   # Right-click file → Properties → Security → Edit permissions
   ```

#### Invalid Configuration

**Symptom:** Error message "Failed to validate build targets"

**Cause:**
- Invalid TOML syntax
- Invalid field values
- Missing required fields

**Solution:**

1. Validate TOML syntax:
   ```bash
   # Use an online TOML validator or:
   python3 -c "import tomllib; tomllib.load(open('build-config.toml', 'rb'))"
   ```

2. Check for common errors:
   - Missing `[[targets]]` section headers
   - Incorrect field names
   - Invalid values for `os` or `arch`
   - Duplicate target names

3. Compare with example configuration:
   ```bash
   cat docs/cross-platform-configuration.md
   ```

4. Validate specific fields:
   ```bash
   # Check rustup_target is valid
   rustup target list | grep <rustup-target>
   ```

### Binary Verification Issues

#### Binary Verification Fails

**Symptom:** Error message "Verification failed"

**Cause:**
- Binary file doesn't exist
- Binary is corrupted
- Binary is not executable
- Platform incompatibility

**Solution:**

1. Check binary exists:
   ```bash
   ls -la target/release/automation-*
   ```

2. Check binary size:
   ```bash
   # Binary should be > 0 bytes
   du -h target/release/automation-*
   ```

3. Check binary is executable:
   ```bash
   # Linux/macOS
   file target/release/automation-linux-x86_64
   
   # Windows
   file target/release/automation-windows-x86_64.exe
   ```

4. Test binary manually:
   ```bash
   # Linux/macOS
   ./target/release/automation-linux-x86_64 --version
   ./target/release/automation-linux-x86_64 --help
   
   # Windows
   .\target\release\automation-windows-x86_64.exe --version
   .\target\release\automation-windows-x86_64.exe --help
   ```

#### Binary Doesn't Run on Target Platform

**Symptom:** Binary runs on build machine but not on target platform

**Cause:**
- Missing runtime dependencies
- Incompatible system libraries
- Platform-specific issues

**Solution:**

1. Check binary dependencies:
   ```bash
   # Linux
   ldd target/release/automation-linux-x86_64
   
   # macOS
   otool -L target/release/automation-macos-x86_64
   ```

2. Install missing dependencies:
   ```bash
   # Ubuntu/Debian
   sudo apt-get install <missing-library>
   
   # macOS
   brew install <missing-library>
   ```

3. Test on target platform:
   - Use a virtual machine or container
   - Test on actual hardware if available
   - Use CI/CD to test on multiple platforms

### Performance Issues

#### Build Takes Too Long

**Symptom:** Build takes significantly longer than expected

**Cause:**
- Slow disk I/O
- Insufficient CPU cores
- Network issues during dependency download
- Incremental compilation overhead

**Solution:**

1. Use SSD for faster I/O:
   - Move project to SSD if available
   - Check disk speed: `hdparm -t /dev/sda` (Linux)

2. Enable parallel compilation:
   ```bash
   export CARGO_BUILD_JOBS=$(nproc)
   ```

3. Use release mode:
   ```bash
   cargo build --target <rustup-target> --release
   ```

4. Cache dependencies:
   ```bash
   # First build takes longer, subsequent builds are faster
   cargo build --target <rustup-target> --release
   ```

5. Use incremental compilation:
   ```bash
   export CARGO_INCREMENTAL=1
   ```

#### High Memory Usage

**Symptom:** Build process uses excessive memory

**Cause:**
- Parallel compilation with many jobs
- Large dependencies
- Debug symbols

**Solution:**

1. Reduce parallel jobs:
   ```bash
   export CARGO_BUILD_JOBS=2
   ```

2. Use release mode (smaller debug info):
   ```bash
   cargo build --target <rustup-target> --release
   ```

3. Monitor memory usage:
   ```bash
   # Linux
   watch -n 1 free -h
   
   # macOS
   vm_stat 1
   ```

### Platform-Specific Issues

#### Linux Build Issues

**Common Problems:**
- Missing development tools
- Incompatible glibc version
- Missing system libraries

**Solutions:**
```bash
# Install development tools
sudo apt-get install build-essential

# Check glibc version
ldd --version

# Install missing libraries
sudo apt-get install libssl-dev pkg-config
```

#### macOS Build Issues

**Common Problems:**
- Xcode Command Line Tools not installed
- Incompatible deployment target
- ARM64 support on Intel Macs

**Solutions:**
```bash
# Install Xcode Command Line Tools
xcode-select --install

# Check deployment target
xcrun --show-sdk-version

# For ARM64 on Intel Mac, use Rosetta 2
# (ARM64 builds won't run natively on Intel Macs)
```

#### Windows Build Issues

**Common Problems:**
- Visual Studio Build Tools not installed
- Incompatible MSVC version
- Path issues with spaces

**Solutions:**
```powershell
# Install Visual Studio Build Tools
# Download from: https://visualstudio.microsoft.com/downloads/

# Check MSVC version
cl.exe

# Use quotes for paths with spaces
automation dev build cross-platform --config "C:\My Projects\build-config.toml"
```

## Debugging

### Enable Verbose Output

```bash
# Most commands support verbose output
automation dev build cross-platform --verbose
automation dev build verify --verbose
automation dev build toolchain-status --verbose
```

### Check Build Logs

```bash
# Cargo build logs
RUST_LOG=debug cargo build --target <rustup-target> --release

# Detailed error information
RUST_BACKTRACE=1 cargo build --target <rustup-target> --release
```

### Test Individual Targets

```bash
# Build single target
cargo build --target x86_64-unknown-linux-gnu --release

# Verify single binary
./target/release/automation-linux-x86_64 --version
```

## Getting Help

If you encounter issues not covered here:

1. Check the [Cross-Platform Builds Guide](./cross-platform-builds-guide.md)
2. Review the [Configuration Guide](./cross-platform-configuration.md)
3. Check Rust documentation: https://doc.rust-lang.org/
4. Check rustup documentation: https://rust-lang.github.io/rustup/
5. Report issues with detailed error messages and system information

## System Information for Bug Reports

When reporting issues, include:

```bash
# Rust version
rustc --version
cargo --version
rustup --version

# Installed targets
rustup target list --installed

# System information
uname -a                    # Linux/macOS
systeminfo                  # Windows

# Disk space
df -h                       # Linux/macOS
Get-Volume                  # Windows

# Memory
free -h                     # Linux
vm_stat                     # macOS
Get-ComputerInfo            # Windows
```

## See Also

- [Cross-Platform Builds Guide](./cross-platform-builds-guide.md)
- [Configuration Guide](./cross-platform-configuration.md)
- [Rust Documentation](https://doc.rust-lang.org/)
- [Rustup Documentation](https://rust-lang.github.io/rustup/)
