# Quick Start Guide

## Installation

### 1. Build the Tool

```bash
cd automation
cargo build --release
```

The binary will be at `target/release/wst` (or `wst.exe` on Windows).

### 2. Add to PATH (Optional)

**Linux/macOS:**
```bash
# Copy to a directory in your PATH
sudo cp target/release/wst /usr/local/bin/

# Or add to your shell profile
echo 'export PATH="$PATH:$(pwd)/target/release"' >> ~/.bashrc
source ~/.bashrc
```

**Windows:**
```powershell
# Copy to a directory in your PATH
Copy-Item target\release\wst.exe C:\Windows\System32\

# Or add the directory to your PATH
$env:PATH += ";$(Get-Location)\target\release"
```

### 3. Verify Installation

```bash
wst --version
wst --help
```

## First Steps

### Create Your First Project

```bash
# Interactive mode - follow the prompts
wst scaffold

# Or specify parameters
wst scaffold --name my-api --technology typescript-nestjs
```

### Generate Code from Templates

```bash
# Interactive mode
wst generate

# Or specify parameters
wst generate --template domain/entity --language TypeScript --name User
```

### Run Tests

```bash
# Test all projects
wst test

# Test specific project
wst test --filter my-api

# Verbose output
wst test --verbose
```

### Lint Your Code

```bash
# Lint all projects
wst lint

# Auto-fix issues
wst lint --fix

# Lint specific project
wst lint --filter my-api --fix
```

### Validate Schemas

```bash
# Validate all schemas in shared/
wst validate-schemas

# Validate specific path
wst validate-schemas --path shared/product-1/schemas
```

## Tips

1. **Interactive Mode**: Most commands support interactive mode - just run them without parameters and follow the prompts.

2. **Help**: Use `--help` on any command to see all available options:
   ```bash
   wst scaffold --help
   wst generate --help
   ```

3. **Filtering**: Use `--filter` to work with specific projects:
   ```bash
   wst test --filter api
   wst lint --filter backend
   ```

4. **Verbose Output**: Add `--verbose` to see detailed output:
   ```bash
   wst test --verbose
   wst lint --verbose
   ```

5. **Reports**: All commands generate JSON reports with timestamps for later analysis.

## Next Steps

- Read the full [README.md](README.md) for detailed documentation
- Explore available boilerplates in `/boilerplates/`
- Check out templates in `/templates/`
- Review best practices in `/best-practices/`

## Getting Help

```bash
# General help
wst --help

# Command-specific help
wst scaffold --help
wst generate --help
wst test --help
wst lint --help
wst validate-schemas --help
```

## Common Issues

### "Command not found"

Make sure the binary is in your PATH or use the full path:
```bash
./automation/target/release/wst scaffold
```

### "Permission denied" (Linux/macOS)

Make the binary executable:
```bash
chmod +x target/release/wst
```

### Build errors

Update Rust and try again:
```bash
rustup update
cargo clean
cargo build --release
```
