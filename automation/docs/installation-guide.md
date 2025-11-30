# Installation Guide for workspace-tools

This guide provides step-by-step instructions for installing workspace-tools on all supported platforms.

## Table of Contents

1. [Quick Start](#quick-start)
2. [Platform-Specific Installation](#platform-specific-installation)
3. [Building from Source](#building-from-source)
4. [Verification](#verification)
5. [Troubleshooting](#troubleshooting)

## Quick Start

### Option 1: Pre-built Binaries (Recommended)

Download pre-built binaries from the [releases page](https://github.com/workspace-tools/workspace-tools/releases):

```bash
# Linux x86_64
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-linux-x86_64 -o wst
chmod +x wst
sudo mv wst /usr/local/bin/

# Linux aarch64
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-linux-aarch64 -o wst
chmod +x wst
sudo mv wst /usr/local/bin/

# macOS x86_64
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-macos-x86_64 -o wst
chmod +x wst
sudo mv wst /usr/local/bin/

# macOS aarch64 (Apple Silicon)
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-macos-aarch64 -o wst
chmod +x wst
sudo mv wst /usr/local/bin/

# Windows x86_64
# Download from: https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-windows-x86_64.exe
# Or use PowerShell:
Invoke-WebRequest -Uri "https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-windows-x86_64.exe" -OutFile "wst.exe"
# Move to a directory in your PATH
```

### Option 2: Install from Cargo

```bash
cargo install workspace-tools
```

### Option 3: Build from Source

```bash
git clone https://github.com/workspace-tools/workspace-tools.git
cd workspace-tools/automation
cargo install --path .
```

## Platform-Specific Installation

### Linux

#### Prerequisites

- **Ubuntu/Debian**:
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential curl
  ```

- **Fedora/RHEL**:
  ```bash
  sudo dnf install -y gcc curl
  ```

- **Arch**:
  ```bash
  sudo pacman -S base-devel curl
  ```

#### Installation Steps

1. **Download binary**:
   ```bash
   # For x86_64
   curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-linux-x86_64 -o wst
   
   # For aarch64
   curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-linux-aarch64 -o wst
   ```

2. **Make executable**:
   ```bash
   chmod +x wst
   ```

3. **Install globally**:
   ```bash
   sudo mv wst /usr/local/bin/
   ```

4. **Verify installation**:
   ```bash
   wst --version
   ```

#### Alternative: Install to Home Directory

If you don't have sudo access:

```bash
# Create bin directory
mkdir -p ~/.local/bin

# Download and install
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-linux-x86_64 -o ~/.local/bin/wst
chmod +x ~/.local/bin/wst

# Add to PATH (add to ~/.bashrc or ~/.zshrc)
export PATH="$HOME/.local/bin:$PATH"

# Verify
wst --version
```

### macOS

#### Prerequisites

- **Xcode Command Line Tools**:
  ```bash
  xcode-select --install
  ```

- **Homebrew** (optional):
  ```bash
  /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
  ```

#### Installation Steps

1. **Download binary**:
   ```bash
   # For Intel (x86_64)
   curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-macos-x86_64 -o wst
   
   # For Apple Silicon (aarch64)
   curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-macos-aarch64 -o wst
   ```

2. **Make executable**:
   ```bash
   chmod +x wst
   ```

3. **Install globally**:
   ```bash
   sudo mv wst /usr/local/bin/
   ```

4. **Verify installation**:
   ```bash
   wst --version
   ```

#### Alternative: Using Homebrew

```bash
# Tap the repository
brew tap workspace-tools/workspace-tools

# Install
brew install workspace-tools

# Verify
wst --version
```

#### Alternative: Install to Home Directory

```bash
# Create bin directory
mkdir -p ~/.local/bin

# Download and install
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-macos-x86_64 -o ~/.local/bin/wst
chmod +x ~/.local/bin/wst

# Add to PATH (add to ~/.zshrc or ~/.bash_profile)
export PATH="$HOME/.local/bin:$PATH"

# Verify
wst --version
```

### Windows

#### Prerequisites

- **Visual Studio Build Tools** (for building from source):
  - Download from [visualstudio.microsoft.com](https://visualstudio.microsoft.com/downloads/)
  - Select "Desktop development with C++" workload
  - Or use Visual Studio Community Edition

#### Installation Steps

1. **Download binary**:
   - Download `wst-windows-x86_64.exe` from [releases page](https://github.com/workspace-tools/workspace-tools/releases/latest)
   - Or use PowerShell:
     ```powershell
     Invoke-WebRequest -Uri "https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-windows-x86_64.exe" -OutFile "wst.exe"
     ```

2. **Add to PATH**:
   - Move `wst.exe` to a directory in your PATH
   - Or add the directory to your PATH:
     1. Open "Environment Variables" (search in Start menu)
     2. Click "Edit the system environment variables"
     3. Click "Environment Variables..."
     4. Under "User variables", click "New..."
     5. Variable name: `PATH`
     6. Variable value: `C:\path\to\wst\directory`
     7. Click OK

3. **Verify installation**:
   ```powershell
   wst --version
   ```

#### Alternative: Using Scoop

```powershell
# Install Scoop (if not already installed)
iwr -useb get.scoop.sh | iex

# Install workspace-tools
scoop install workspace-tools

# Verify
wst --version
```

#### Alternative: Using Chocolatey

```powershell
# Install Chocolatey (if not already installed)
# See https://chocolatey.org/install

# Install workspace-tools
choco install workspace-tools

# Verify
wst --version
```

## Building from Source

### Prerequisites

1. **Rust Toolchain** (1.70+):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Git**:
   ```bash
   # Ubuntu/Debian
   sudo apt-get install git
   
   # macOS
   brew install git
   
   # Windows
   # Download from https://git-scm.com/download/win
   ```

3. **Build Tools**:
   - **Linux**: `sudo apt-get install build-essential`
   - **macOS**: `xcode-select --install`
   - **Windows**: Visual Studio Build Tools

### Build Steps

1. **Clone repository**:
   ```bash
   git clone https://github.com/workspace-tools/workspace-tools.git
   cd workspace-tools/automation
   ```

2. **Build**:
   ```bash
   # Debug build
   cargo build
   
   # Release build (recommended)
   cargo build --release
   ```

3. **Install**:
   ```bash
   # Install to ~/.cargo/bin/
   cargo install --path .
   
   # Or copy binary manually
   cp target/release/wst /usr/local/bin/  # Linux/macOS
   copy target\release\wst.exe C:\path\to\bin\  # Windows
   ```

4. **Verify**:
   ```bash
   wst --version
   ```

## Verification

### Check Installation

```bash
# Show version
wst --version

# Show help
wst --help

# List available commands
wst --help
```

### Test Basic Functionality

```bash
# Test scaffold command
wst scaffold --help

# Test generate command
wst generate --help

# Test test command
wst test --help
```

### Verify Binary Location

```bash
# Linux/macOS
which wst

# Windows
where wst
```

## Troubleshooting

### Issue: "command not found"

**Solution**:
1. Verify installation:
   ```bash
   which wst  # Linux/macOS
   where wst  # Windows
   ```

2. Add to PATH if not found:
   - Linux/macOS: Add `~/.cargo/bin` to PATH
   - Windows: Add directory containing `wst.exe` to PATH

3. Restart terminal after adding to PATH

### Issue: "Permission denied"

**Solution**:
```bash
# Make binary executable
chmod +x /path/to/wst

# Or reinstall
cargo install --path .
```

### Issue: "Checksum mismatch"

**Solution**:
1. Verify checksum:
   ```bash
   sha256sum wst-linux-x86_64
   # Compare with checksum from releases page
   ```

2. Re-download if checksum doesn't match

### Issue: Build fails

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

3. Check for required build tools (see Prerequisites)

## Uninstallation

### If Installed via Cargo

```bash
cargo uninstall workspace-tools
```

### If Installed Manually

```bash
# Linux/macOS
sudo rm /usr/local/bin/wst

# Windows
# Delete wst.exe from its location
# Remove from PATH if added
```

## Next Steps

After installation, see:

- [Getting Started Guide](../GETTING_STARTED.md) - Step-by-step setup
- [CLI Command Reference](./cli-command-reference.md) - Available commands
- [Configuration Guide](./configuration-guide.md) - Configuration options
- [Troubleshooting Guide](./troubleshooting-guide.md) - Common issues

## See Also

- [README.md](../README.md) - Project overview
- [Cross-Platform Build Guide](./cross-platform-build-guide.md) - Building for multiple platforms
- [Packaging Distribution Guide](./packaging-distribution-guide.md) - Creating distribution packages
