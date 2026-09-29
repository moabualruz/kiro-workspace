# macOS Installation Guide

## System Requirements

Before installing the Workspace Automation Tools on macOS, ensure your system meets the following requirements:

- **Operating System**: macOS 10.15 (Catalina) or later
- **Disk Space**: Minimum 500 MB for binary and dependencies
- **RAM**: Minimum 512 MB (1 GB recommended)
- **Architecture**: Intel x64 or Apple Silicon (ARM64/M1/M2/M3)
- **Dependencies**:
  - Xcode Command Line Tools (for building from source)
  - OpenSSL (usually pre-installed)

## Download Instructions

### Option 1: Download Pre-built Binary

Pre-built binaries are available for both Intel and Apple Silicon:

1. Visit the [releases page](https://github.com/workspace/automation/releases)
2. Download the appropriate binary for your architecture:
   - **Intel x64**: `wst-macos-x64`
   - **Apple Silicon (M1/M2/M3)**: `wst-macos-arm64`
3. Save the binary to a location in your PATH (e.g., `/usr/local/bin/`)

**Note**: To determine your architecture, run:
```bash
uname -m
# Output: x86_64 (Intel) or arm64 (Apple Silicon)
```

### Option 2: Build from Source

If you prefer to build from source:

1. Install Xcode Command Line Tools:
   ```bash
   xcode-select --install
   ```

2. Install Rust 1.75.0 or later:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

3. Clone the repository:
   ```bash
   git clone https://github.com/workspace/automation.git
   cd automation
   ```

4. Build the project:
   ```bash
   cargo build --release
   ```

5. The binary will be at `target/release/wst`

## Installation Steps

### Step 1: Download the Binary

```bash
# Determine your architecture
ARCH=$(uname -m)
if [ "$ARCH" = "arm64" ]; then
  BINARY="wst-macos-arm64"
else
  BINARY="wst-macos-x64"
fi

# Download the binary
curl -L https://github.com/workspace/automation/releases/download/v1.0.0/$BINARY -o wst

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
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
```

**Option C: Install to custom location**

```bash
# Move to your preferred location
mv wst /path/to/your/location/

# Add to PATH
export PATH="/path/to/your/location:$PATH"
```

### Step 3: Handle Gatekeeper (if needed)

If you get a security warning when running the binary:

```bash
# Remove quarantine attribute
xattr -d com.apple.quarantine /usr/local/bin/wst

# Or allow it through System Preferences:
# System Preferences > Security & Privacy > General > Allow apps downloaded from
```

### Step 4: Verify Installation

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

### Issue: "cannot be opened because the developer cannot be verified"

**Cause**: macOS Gatekeeper is blocking the binary (security feature).

**Solution:**

```bash
# Remove quarantine attribute
xattr -d com.apple.quarantine /usr/local/bin/wst

# Or allow through System Preferences:
# 1. Open System Preferences
# 2. Go to Security & Privacy
# 3. Click "General" tab
# 4. Click "Allow" next to the blocked app
```

### Issue: "Bad CPU type in executable"

**Cause**: Downloaded the wrong architecture (e.g., x64 binary on Apple Silicon).

**Solution:**

1. Check your architecture:
   ```bash
   uname -m
   # arm64 = Apple Silicon (M1/M2/M3)
   # x86_64 = Intel
   ```

2. Download the correct binary:
   - For Apple Silicon: `wst-macos-arm64`
   - For Intel: `wst-macos-x64`

3. Reinstall following the installation steps above.

### Issue: "dyld: Library not loaded: @rpath/libssl.dylib"

**Cause**: OpenSSL library is not found (usually when building from source).

**Solution:**

1. Install OpenSSL via Homebrew:
   ```bash
   brew install openssl
   ```

2. Link OpenSSL:
   ```bash
   export LDFLAGS="-L/usr/local/opt/openssl/lib"
   export CPPFLAGS="-I/usr/local/opt/openssl/include"
   ```

3. Rebuild:
   ```bash
   cargo clean
   cargo build --release
   ```

### Issue: "error: linker 'cc' not found"

**Cause**: Xcode Command Line Tools are not installed (when building from source).

**Solution:**

```bash
# Install Xcode Command Line Tools
xcode-select --install

# Verify installation
xcode-select -p
# Should output: /Applications/Xcode.app/Contents/Developer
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
