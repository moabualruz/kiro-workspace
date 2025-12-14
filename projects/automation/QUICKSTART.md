# Quick Start Guide

Get up and running with Workspace Tools in minutes.

## For Windows Users (Recommended)

If you're on Windows and have WSL installed, use cross-compilation for the most reliable builds:

```bash
# One-time setup (if needed)
wsl bash automation/setup-wsl-build.sh

# Build Windows executable from WSL
wsl bash automation/build-windows.sh

# Or build release version
wsl bash automation/build-windows.sh --release
```

**Output:** `automation/target/x86_64-pc-windows-gnu/debug/wst.exe`

**Run it:**

```powershell
.\automation\target\x86_64-pc-windows-gnu\debug\wst.exe --help
```

## For Linux Users

```bash
cd automation
cargo build --release
./target/release/wst --help
```

## For macOS Users

```bash
cd automation
cargo build --release
./target/release/wst --help
```

## First Commands to Try

```bash
# Show version
wst --version

# List available commands
wst --help

# Scaffold a new project (interactive)
wst scaffold

# Run tests across all projects
wst test

# Lint all projects
wst lint

# Validate shared schemas
wst validate-schemas
```

## Need More Details?

- **Build Instructions:** See [BUILD.md](BUILD.md) for all build options
- **Full Documentation:** See [README.md](README.md) for complete command reference
- **MCP Integration:** See [MCP.md](MCP.md) for AI assistant integration

## Troubleshooting

### Windows Linker Errors

If you see errors like `linking with link.exe failed`, use the WSL cross-compilation method above.

### "cargo: command not found"

Install Rust from [rustup.rs](https://rustup.rs/)

### WSL Not Found

Install WSL: `wsl --install` in PowerShell (as Administrator)

### Permission Denied (Linux/macOS)

Make the binary executable: `chmod +x target/release/wst`
