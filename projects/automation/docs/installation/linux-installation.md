# Linux Installation Guide

## System Requirements

Before installing the Workspace Automation Tools on Linux, ensure your system meets the following requirements:

- **Operating System**: Ubuntu 20.04 LTS or later, Debian 11 or later, or other Linux distributions with glibc 2.31+
- **Disk Space**: Minimum 500 MB for binary and dependencies
- **RAM**: Minimum 512 MB (1 GB recommended)
- **Dependencies**:
  - `libc6` (glibc) 2.31 or later
  - `libssl3` or `libssl1.1` (for TLS support)
  - `pkg-config` (for building from source)
  - `build-essential` (for building from source)

## Download Instructions

### Option 1: Download Pre-built Binary

Pre-built binaries are available for x64 and ARM64 architectures:

1. Visit the [releases page](https://github.com/workspace/automation/releases)
2. Download the appropriate binary for your architecture:
   - **x64**: `wst-linux-x64`
   - **ARM64**: `wst-linux-arm64`
3. Save the binary to a location in your PATH (e.g., `/usr/local/bin/`)

### Option 2: Build from Source

If you prefer to build from source:

1. Install Rust 1.75.0 or later:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. Clone the repository:
   ```bash
   git clone https://github.com/workspace/automation.git
   cd automation
   ```

3. Build the project:
   ```bash
   cargo build --release
   ```

4. The binary will be at `target/release/wst`

## Installation Steps

### Step 1: Download the Binary

```bash
# Download the binary (replace with your architecture)
wget https://github.com/workspace/automation/releases/download/v1.0.0/wst-linux-x64 -O wst

# Make it executable
chmod +x wst
```

### Step 2: Install to System PATH

Choose one of the following options:

**Option A: Install to /usr/local/bin (system-wide)**

```bash
sudo mv wst /usr/local/bin/
```

**Option B: Install to ~/.local/bin (user-only)**

```bash
mkdir -p ~/.local/bin
mv wst ~/.local/bin/

# Add to PATH if not already there
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

**Option C: Install to custom location**

```bash
# Move to your preferred location
mv wst /path/to/your/location/

# Add to PATH
export PATH="/path/to/your/location:$PATH"
```

### Step 3: Verify Installation

```bash
# Check if wst is in PATH
which wst

# Display version
wst --version

# Display help
wst --help
```

## Verification Steps

After installation, verify that everything is working correctly:

### Verification 1: Binary Execution

```bash
wst --help
```

**Expected Output**: Help text showing available commands and options.

**Success Criteria**: Command executes without errors and displays help information.

### Verification 2: Version Check

```bash
wst --version
```

**Expected Output**: Version number (e.g., `wst 1.0.0`)

**Success Criteria**: Version is displayed correctly.

### Verification 3: Command Availability

```bash
wst --help | grep -E "^  [a-z]"
```

**Expected Output**: List of available commands (e.g., `scaffold`, `generate`, `test`, `lint`, etc.)

**Success Criteria**: All expected commands are listed.

### Verification 4: Test Execution

```bash
# Run a simple command to verify functionality
wst scaffold --help
```

**Expected Output**: Help text for the scaffold command.

**Success Criteria**: Command executes without errors.

## Troubleshooting

### Issue: "command not found: wst"

**Cause**: The binary is not in your PATH or was not installed correctly.

**Solution:**

1. Verify the binary exists:
   ```bash
   ls -la /usr/local/bin/wst
   # or
   ls -la ~/.local/bin/wst
   ```

2. If not found, reinstall following the installation steps above.

3. If found, verify PATH:
   ```bash
   echo $PATH
   ```

4. If the installation directory is not in PATH, add it:
   ```bash
   export PATH="/path/to/binary:$PATH"
   ```

### Issue: "Permission denied"

**Cause**: The binary does not have execute permissions.

**Solution:**

```bash
# Make the binary executable
chmod +x /usr/local/bin/wst

# Verify permissions
ls -la /usr/local/bin/wst
# Should show: -rwxr-xr-x (or similar with x permissions)
```

### Issue: "error while loading shared libraries: libssl.so.3"

**Cause**: Required SSL library is not installed.

**Solution:**

**Ubuntu/Debian**:
```bash
sudo apt-get update
sudo apt-get install libssl3
```

**Fedora/RHEL**:
```bash
sudo dnf install openssl-libs
```

**Alpine**:
```bash
apk add openssl
```

### Issue: "error while loading shared libraries: libc.so.6"

**Cause**: System glibc version is too old.

**Solution:**

1. Check your glibc version:
   ```bash
   ldd --version
   ```

2. If version is less than 2.31, upgrade your system:
   ```bash
   sudo apt-get update
   sudo apt-get upgrade
   ```

3. If you cannot upgrade, build from source instead:
   ```bash
   git clone https://github.com/workspace/automation.git
   cd automation
   cargo build --release
   ./target/release/wst --version
   ```

### Issue: Build fails with "error: linker 'cc' not found"

**Cause**: Build tools are not installed (when building from source).

**Solution:**

**Ubuntu/Debian**:
```bash
sudo apt-get install build-essential
```

**Fedora/RHEL**:
```bash
sudo dnf groupinstall "Development Tools"
```

**Alpine**:
```bash
apk add build-base
```

### Issue: "error: could not compile 'automation'"

**Cause**: Rust version is too old or dependencies are missing (when building from source).

**Solution:**

1. Update Rust:
   ```bash
   rustup update
   ```

2. Verify Rust version:
   ```bash
   rustc --version
   # Should be 1.75.0 or later
   ```

3. Clean and rebuild:
   ```bash
   cargo clean
   cargo build --release
   ```

## Next Steps

After successful installation:

1. **Read the Getting Started Guide**: See [Getting Started](../getting-started.md) for a quick-start walkthrough
2. **Explore Usage Examples**: See [Usage Examples](../usage-examples.md) for common use cases
3. **Configure the Tool**: See [Configuration](../configuration.md) for available options
4. **View Help**: Run `wst --help` for command-line help

## Support

If you encounter issues not covered in this guide:

1. Check the [Troubleshooting](#troubleshooting) section above
2. Review the [Getting Started Guide](../getting-started.md)
3. Check [GitHub Issues](https://github.com/workspace/automation/issues)
4. Ask in [GitHub Discussions](https://github.com/workspace/automation/discussions)

---

**Last Updated**: November 29, 2025  
**Status**: Active
