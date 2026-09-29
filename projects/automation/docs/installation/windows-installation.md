# Windows Installation Guide

## System Requirements

Before installing the Workspace Automation Tools on Windows, ensure your system meets the following requirements:

- **Operating System**: Windows 10 (Build 1909) or later, Windows 11, or Windows Server 2019+
- **Disk Space**: Minimum 500 MB for binary and dependencies
- **RAM**: Minimum 512 MB (1 GB recommended)
- **Architecture**: x64 (64-bit)
- **Dependencies**:
  - Visual C++ Redistributable (usually pre-installed)
  - PowerShell 5.0 or later (or use Command Prompt)

## Download Instructions

### Option 1: Download Pre-built Binary

Pre-built binaries are available for Windows x64:

1. Visit the [releases page](https://github.com/workspace/automation/releases)
2. Download the binary: `wst-windows-x64.exe`
3. Save the binary to a location in your PATH (e.g., `C:\Program Files\Workspace Tools\`)

### Option 2: Build from Source

If you prefer to build from source:

1. Install Visual Studio Build Tools:
   - Download from [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)
   - Select "Desktop development with C++" workload
   - Include Windows SDK

2. Install Rust 1.75.0 or later:
   - Download from [rustup.rs](https://rustup.rs/)
   - Run the installer and follow the prompts
   - Choose "Proceed with installation" when prompted

3. Clone the repository:
   ```powershell
   git clone https://github.com/workspace/automation.git
   cd automation
   ```

4. Build the project:
   ```powershell
   cargo build --release
   ```

5. The binary will be at `target\release\wst.exe`

## Installation Steps

### Step 1: Download the Binary

Using PowerShell:

```powershell
# Download the binary
$url = "https://github.com/workspace/automation/releases/download/v1.0.0/wst-windows-x64.exe"
$output = "$env:TEMP\wst.exe"
Invoke-WebRequest -Uri $url -OutFile $output

# Verify download
Get-Item $output
```

Or using Command Prompt:

```cmd
# Download using curl (available in Windows 10+)
curl -L https://github.com/workspace/automation/releases/download/v1.0.0/wst-windows-x64.exe -o %TEMP%\wst.exe

# Verify download
dir %TEMP%\wst.exe
```

### Step 2: Install to System PATH

Choose one of the following options:

**Option A: Install to Program Files (system-wide, requires admin)**

Using PowerShell (as Administrator):

```powershell
# Create directory
New-Item -ItemType Directory -Path "C:\Program Files\Workspace Tools" -Force

# Copy binary
Copy-Item "$env:TEMP\wst.exe" "C:\Program Files\Workspace Tools\wst.exe"

# Add to PATH (requires admin)
$path = [Environment]::GetEnvironmentVariable("PATH", "Machine")
$newPath = $path + ";C:\Program Files\Workspace Tools"
[Environment]::SetEnvironmentVariable("PATH", $newPath, "Machine")

# Restart PowerShell to apply changes
```

**Option B: Install to user directory (no admin required)**

Using PowerShell:

```powershell
# Create directory
New-Item -ItemType Directory -Path "$env:USERPROFILE\AppData\Local\Programs\wst" -Force

# Copy binary
Copy-Item "$env:TEMP\wst.exe" "$env:USERPROFILE\AppData\Local\Programs\wst\wst.exe"

# Add to PATH (user-level)
$path = [Environment]::GetEnvironmentVariable("PATH", "User")
$newPath = $path + ";$env:USERPROFILE\AppData\Local\Programs\wst"
[Environment]::SetEnvironmentVariable("PATH", $newPath, "User")

# Restart PowerShell to apply changes
```

**Option C: Install to custom location**

Using PowerShell:

```powershell
# Copy to your preferred location
Copy-Item "$env:TEMP\wst.exe" "C:\path\to\your\location\wst.exe"

# Add to PATH
$path = [Environment]::GetEnvironmentVariable("PATH", "User")
$newPath = $path + ";C:\path\to\your\location"
[Environment]::SetEnvironmentVariable("PATH", $newPath, "User")

# Restart PowerShell to apply changes
```

### Step 3: Verify Installation

Open a new PowerShell or Command Prompt window and run:

```powershell
# Check if wst is in PATH
where wst

# Display version
wst --version

# Display help
wst --help
```

## Verification Steps

After installation, verify that everything is working correctly:

### Verification 1: Binary Execution

```powershell
wst --help
```

**Expected Output**: Help text showing available commands and options.

**Success Criteria**: Command executes without errors and displays help information.

### Verification 2: Version Check

```powershell
wst --version
```

**Expected Output**: Version number (e.g., `wst 1.0.0`)

**Success Criteria**: Version is displayed correctly.

### Verification 3: Command Availability

```powershell
wst --help | Select-String "^  [a-z]"
```

**Expected Output**: List of available commands (e.g., `scaffold`, `generate`, `test`, `lint`, etc.)

**Success Criteria**: All expected commands are listed.

### Verification 4: Test Execution

```powershell
# Run a simple command to verify functionality
wst scaffold --help
```

**Expected Output**: Help text for the scaffold command.

**Success Criteria**: Command executes without errors.

## Troubleshooting

### Issue: "wst is not recognized as an internal or external command"

**Cause**: The binary is not in your PATH or was not installed correctly.

**Solution:**

1. Verify the binary exists:
   ```powershell
   Test-Path "C:\Program Files\Workspace Tools\wst.exe"
   # or
   Test-Path "$env:USERPROFILE\AppData\Local\Programs\wst\wst.exe"
   ```

2. If not found, reinstall following the installation steps above.

3. If found, verify PATH:
   ```powershell
   $env:PATH
   ```

4. If the installation directory is not in PATH, add it and restart PowerShell:
   ```powershell
   $path = [Environment]::GetEnvironmentVariable("PATH", "User")
   $newPath = $path + ";C:\path\to\binary"
   [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
   ```

### Issue: "Access is denied"

**Cause**: The binary does not have execute permissions or is blocked by Windows.

**Solution:**

1. Check if file is blocked:
   ```powershell
   Get-Item "C:\Program Files\Workspace Tools\wst.exe" | Unblock-File
   ```

2. Verify permissions:
   ```powershell
   Get-Item "C:\Program Files\Workspace Tools\wst.exe" | Get-Acl
   ```

3. If needed, grant execute permissions:
   ```powershell
   # Run as Administrator
   icacls "C:\Program Files\Workspace Tools\wst.exe" /grant:r "%USERNAME%:F"
   ```

### Issue: "Windows Defender SmartScreen prevented an unrecognized app from starting"

**Cause**: Windows Defender is blocking the binary (security feature).

**Solution:**

1. Click "More info" in the SmartScreen dialog
2. Click "Run anyway"
3. Or disable SmartScreen for this file:
   ```powershell
   # Run as Administrator
   Get-Item "C:\Program Files\Workspace Tools\wst.exe" | Unblock-File
   ```

### Issue: "The application failed to initialize properly (0xc0000135)"

**Cause**: Visual C++ Redistributable is not installed.

**Solution:**

1. Download Visual C++ Redistributable:
   - [Visual C++ Redistributable for Visual Studio 2022](https://support.microsoft.com/en-us/help/2977003/the-latest-supported-visual-c-downloads)

2. Install the appropriate version:
   - For x64: Download and install the x64 version

3. Restart your computer

4. Try running wst again

### Issue: "error: linker 'link.exe' not found"

**Cause**: Visual Studio Build Tools are not installed (when building from source).

**Solution:**

1. Download Visual Studio Build Tools:
   - [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)

2. Run the installer and select:
   - "Desktop development with C++"
   - Include Windows SDK

3. Complete the installation

4. Restart PowerShell

5. Rebuild:
   ```powershell
   cargo clean
   cargo build --release
   ```

### Issue: "error: could not compile 'automation'"

**Cause**: Rust version is too old or dependencies are missing (when building from source).

**Solution:**

1. Update Rust:
   ```powershell
   rustup update
   ```

2. Verify Rust version:
   ```powershell
   rustc --version
   # Should be 1.75.0 or later
   ```

3. Clean and rebuild:
   ```powershell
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
