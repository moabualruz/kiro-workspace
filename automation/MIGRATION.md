# Migration from PowerShell to Rust

## Overview

The automation scripts have been rewritten in Rust to provide true cross-platform support across Windows, Linux, and macOS (both x64 and ARM architectures).

## What Changed

### Before (PowerShell)
- 5 separate `.ps1` scripts
- Windows-only (PowerShell required)
- Separate execution for each script
- Platform-specific commands

### After (Rust)
- Single unified CLI tool (`wst`)
- Cross-platform (Windows, Linux, macOS, x64, ARM)
- Compiled to native binaries
- Consistent behavior across platforms
- Better performance

## Command Mapping

| PowerShell Script | Rust Command |
|------------------|--------------|
| `scaffold-project.ps1` | `wst scaffold` |
| `generate-from-template.ps1` | `wst generate` |
| `run-all-tests.ps1` | `wst test` |
| `lint-all.ps1` | `wst lint` |
| `validate-schemas.ps1` | `wst validate-schemas` |

## Parameter Changes

### Scaffold

**PowerShell:**
```powershell
.\scaffold-project.ps1 -ProjectName "my-api" -Technology "typescript-nestjs" -Location "projects/my-api"
```

**Rust:**
```bash
wst scaffold --name my-api --technology typescript-nestjs --location projects/my-api
```

### Generate

**PowerShell:**
```powershell
.\generate-from-template.ps1 -TemplateType "domain/entity" -Language "TypeScript" -Name "User" -OutputPath "path/to/file.ts"
```

**Rust:**
```bash
wst generate --template domain/entity --language TypeScript --name User --output path/to/file.ts
```

### Test

**PowerShell:**
```powershell
.\run-all-tests.ps1 -ProjectFilter "api" -Verbose -StopOnFailure
```

**Rust:**
```bash
wst test --filter api --verbose --stop-on-failure
```

### Lint

**PowerShell:**
```powershell
.\lint-all.ps1 -ProjectFilter "api" -Fix -Verbose
```

**Rust:**
```bash
wst lint --filter api --fix --verbose
```

### Validate Schemas

**PowerShell:**
```powershell
.\validate-schemas.ps1 -SchemaPath "shared/product-1" -CheckBreaking -Verbose
```

**Rust:**
```bash
wst validate-schemas --path shared/product-1 --check-breaking --verbose
```

## Benefits of Rust Version

### 1. True Cross-Platform Support
- Works on Windows, Linux, and macOS
- Supports both x64 and ARM architectures
- Single binary for each platform

### 2. Better Performance
- Compiled to native code
- Faster execution
- Lower memory usage

### 3. No Runtime Dependencies
- No need for PowerShell on Linux/macOS
- No need for specific PowerShell version
- Just a single executable

### 4. Consistent Behavior
- Same behavior across all platforms
- No platform-specific quirks
- Predictable output

### 5. Better Error Handling
- Type-safe error handling
- Clear error messages
- Graceful degradation

### 6. Modern CLI Experience
- Interactive prompts with fuzzy selection
- Progress indicators
- Colored output
- Better help system

## Migration Steps

### For Users

1. **Build the Rust tool:**
   ```bash
   cd automation
   cargo build --release
   ```

2. **Replace PowerShell scripts with Rust commands:**
   - Instead of `.\scaffold-project.ps1`, use `wst scaffold`
   - Instead of `.\run-all-tests.ps1`, use `wst test`
   - etc.

3. **Update CI/CD pipelines:**
   - Replace PowerShell script calls with `wst` commands
   - See README.md for CI/CD examples

### For CI/CD

**Before (GitHub Actions):**
```yaml
- name: Run Tests
  run: pwsh ./automation/run-all-tests.ps1
```

**After (GitHub Actions):**
```yaml
- name: Build wst
  run: |
    cd automation
    cargo build --release

- name: Run Tests
  run: ./automation/target/release/wst test
```

Or use pre-built binaries:
```yaml
- name: Download wst
  run: |
    curl -L https://github.com/your-org/workspace-tools/releases/latest/download/wst-linux-x64 -o wst
    chmod +x wst

- name: Run Tests
  run: ./wst test
```

## Backward Compatibility

The PowerShell scripts have been moved to `legacy-powershell/` for reference, but they are deprecated. All new features will only be added to the Rust version.

See [`legacy-powershell/README.md`](legacy-powershell/README.md) for more information about the legacy scripts.

## Building for Multiple Platforms

### Local Development
```bash
# Build for your current platform
cargo build --release
```

### Cross-Compilation
```bash
# Install targets
rustup target add x86_64-unknown-linux-gnu
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin
rustup target add x86_64-pc-windows-gnu
rustup target add aarch64-unknown-linux-gnu

# Build for specific target
cargo build --release --target x86_64-unknown-linux-gnu
```

### Using Cross (for easier cross-compilation)
```bash
# Install cross
cargo install cross

# Build for Linux ARM64 from any platform
cross build --release --target aarch64-unknown-linux-gnu
```

## Distribution

### Option 1: Build from Source
Users can build from source on their platform:
```bash
cd automation
cargo build --release
```

### Option 2: Pre-built Binaries
Provide pre-built binaries for common platforms:
- `wst-windows-x64.exe`
- `wst-linux-x64`
- `wst-linux-arm64`
- `wst-macos-x64`
- `wst-macos-arm64`

### Option 3: Package Managers
Consider publishing to package managers:
- **Cargo**: `cargo install workspace-tools`
- **Homebrew** (macOS): `brew install workspace-tools`
- **Chocolatey** (Windows): `choco install workspace-tools`
- **Snap** (Linux): `snap install workspace-tools`

## Testing

The Rust version includes the same functionality as the PowerShell scripts:

```bash
# Test all commands
wst scaffold --help
wst generate --help
wst test --help
wst lint --help
wst validate-schemas --help

# Test interactive mode
wst scaffold
wst generate

# Test with parameters
wst test --filter my-project
wst lint --fix
```

## Future Enhancements

The Rust version makes it easier to add:
- Parallel execution
- Better progress indicators
- Configuration files
- Plugin system
- Auto-updates
- Shell completions
- Man pages

## Questions?

See:
- [README.md](README.md) - Full documentation
- [QUICKSTART.md](QUICKSTART.md) - Quick start guide
- [Cargo.toml](Cargo.toml) - Project configuration
