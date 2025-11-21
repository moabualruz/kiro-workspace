# Legacy PowerShell Scripts (Deprecated)

⚠️ **These scripts are deprecated and maintained for reference only.**

## Status

These PowerShell scripts have been replaced by the cross-platform Rust CLI tool (`wst`).

**Use the Rust tool instead:**

```bash
# Instead of PowerShell scripts
wst scaffold
wst generate
wst test
wst lint
wst validate-schemas
```

## Why Deprecated?

The PowerShell scripts had limitations:

- Windows-only (required PowerShell)
- Not available on Linux/macOS without PowerShell Core
- Separate execution for each script
- Platform-specific commands and behaviors

## Replacement

All functionality has been reimplemented in Rust with improvements:

- ✅ Cross-platform (Windows, Linux, macOS)
- ✅ Native binaries (x64 and ARM)
- ✅ Better performance
- ✅ Consistent behavior across platforms
- ✅ No runtime dependencies
- ✅ Modern CLI with interactive prompts
- ✅ Colored output and progress indicators

## Migration Guide

See [`../MIGRATION.md`](../MIGRATION.md) for detailed migration instructions from PowerShell to Rust.

## Scripts in This Folder

| PowerShell Script | Rust Command | Description |
|------------------|--------------|-------------|
| `scaffold-project.ps1` | `wst scaffold` | Project scaffolding from boilerplates |
| `generate-from-template.ps1` | `wst generate` | Code generation from templates |
| `run-all-tests.ps1` | `wst test` | Test runner across all projects |
| `lint-all.ps1` | `wst lint` | Linter runner with auto-fix |
| `validate-schemas.ps1` | `wst validate-schemas` | Schema validation |

## If You Need PowerShell

If you absolutely need to use these scripts:

1. They are Windows PowerShell 5.1+ compatible
2. They will not receive updates or bug fixes
3. New features will only be added to the Rust tool
4. Consider migrating to the Rust tool for better cross-platform support

## Getting Started with Rust Tool

```bash
# Build the tool
cd ..
cargo build --release

# Use the tool
./target/release/wst --help

# Or install globally
cargo install --path .
```

See [`../QUICKSTART.md`](../QUICKSTART.md) for more information.

## Support

For issues or questions about the Rust tool, see the main documentation:

- [`../README.md`](../README.md) - Main documentation
- [`../QUICKSTART.md`](../QUICKSTART.md) - Quick start guide
- [`../EXAMPLES.md`](../EXAMPLES.md) - Usage examples

These legacy scripts are provided as-is with no support.
