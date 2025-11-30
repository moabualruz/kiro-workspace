# Getting Started Guide for workspace-tools

This guide will help you get up and running with workspace-tools in 5 minutes.

## Table of Contents

1. [Installation](#installation)
2. [First Steps](#first-steps)
3. [Common Workflows](#common-workflows)
4. [Next Steps](#next-steps)

## Installation

### Quick Install

Choose your platform:

**Linux/macOS**:
```bash
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-linux-x86_64 -o wst
chmod +x wst
sudo mv wst /usr/local/bin/
```

**Windows**:
```powershell
Invoke-WebRequest -Uri "https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-windows-x86_64.exe" -OutFile "wst.exe"
# Move wst.exe to a directory in your PATH
```

**Or from Cargo**:
```bash
cargo install workspace-tools
```

### Verify Installation

```bash
wst --version
wst --help
```

## First Steps

### 1. Create Your First Project

```bash
# Interactive mode (recommended)
wst scaffold

# Or with parameters
wst scaffold --name my-api --technology typescript-nestjs
```

This will:
- Create a new project directory
- Set up the project structure
- Initialize git repository
- Install dependencies
- Run initial tests

### 2. Generate Code

```bash
# Generate a domain entity
wst generate --template domain/entity --language TypeScript --name User

# Or interactive mode
wst generate
```

This will:
- Create a new file with the generated code
- Apply language-specific conventions
- Replace placeholders with your values

### 3. Run Tests

```bash
# Run all tests
wst test

# Or filter by project
wst test --filter my-api
```

This will:
- Discover all projects
- Detect test frameworks
- Run tests
- Aggregate results

### 4. Lint Your Code

```bash
# Run all linters
wst lint

# Or auto-fix issues
wst lint --fix
```

This will:
- Discover all projects
- Detect linters
- Run linters
- Optionally auto-fix issues

## Common Workflows

### Workflow 1: Create and Test a New Project

```bash
# 1. Create project
wst scaffold --name my-service --technology typescript-nestjs

# 2. Generate entities
wst generate --template domain/entity --language TypeScript --name Product

# 3. Run tests
wst test --filter my-service

# 4. Lint code
wst lint --filter my-service --fix
```

### Workflow 2: Validate All Projects

```bash
# Run all checks
wst test && wst lint && wst validate-schemas

# Or with verbose output
wst test --verbose
wst lint --verbose
wst validate-schemas --verbose
```

### Workflow 3: Generate Training Dataset

```bash
# Generate dataset from workspace
wst dataset-builder --verbose

# Or with split-mode for specialized models
wst dataset-builder --split-mode --verbose

# Or with custom configuration
wst dataset-builder --config dataset-config.yaml --output-dir ./datasets
```

### Workflow 4: Profile for Performance

```bash
# Profile a workflow
wst profile --workflow generation

# Record baseline
wst profile --baseline --workflow generation --version v1.0.0

# Compare after optimization
wst profile --workflow generation --compare-baseline v1.0.0
```

## Command Quick Reference

| Command | Purpose | Example |
|---------|---------|---------|
| `scaffold` | Create new project | `wst scaffold --name my-api` |
| `generate` | Generate code | `wst generate --template domain/entity` |
| `test` | Run tests | `wst test --filter api` |
| `lint` | Run linters | `wst lint --fix` |
| `validate-schemas` | Validate schemas | `wst validate-schemas` |
| `dataset-builder` | Generate datasets | `wst dataset-builder --split-mode` |
| `profile` | Profile workflows | `wst profile --workflow generation` |

## Tips and Tricks

### 1. Use Interactive Mode

Most commands support interactive mode:

```bash
wst scaffold      # Interactive
wst generate      # Interactive
```

### 2. Filter by Project

Use `--filter` to limit scope:

```bash
wst test --filter api
wst lint --filter api
```

### 3. Verbose Output

Use `--verbose` to see details:

```bash
wst test --verbose
wst lint --verbose
```

### 4. JSON Output

Use `--json` for automation:

```bash
wst test --json > test-results.json
wst lint --json > lint-results.json
```

### 5. Auto-Fix Issues

Use `--fix` to automatically fix issues:

```bash
wst lint --fix
```

### 6. Stop on First Failure

Use `--stop-on-failure` for CI/CD:

```bash
wst test --stop-on-failure
wst lint --stop-on-failure
```

## Troubleshooting

### "command not found"

Make sure `wst` is in your PATH:

```bash
# Linux/macOS
which wst

# Windows
where wst
```

If not found, reinstall or add to PATH.

### "Permission denied"

Make binary executable:

```bash
chmod +x /path/to/wst
```

### Build fails

Update Rust and try again:

```bash
rustup update
cargo build --release
```

See [Troubleshooting Guide](./troubleshooting-guide.md) for more help.

## Next Steps

Now that you're up and running:

1. **Read the full documentation**:
   - [CLI Command Reference](./cli-command-reference.md) - All commands and options
   - [Architecture Overview](./architecture-overview.md) - How it works
   - [Configuration Guide](./configuration-guide.md) - Customize behavior

2. **Explore features**:
   - [Cross-Platform Build Guide](./cross-platform-build-guide.md) - Build for multiple platforms
   - [Packaging Distribution Guide](./packaging-distribution-guide.md) - Create distribution packages
   - [Profiling Guide](./profiling-guide.md) - Profile for performance

3. **Integrate with CI/CD**:
   - Use in GitHub Actions
   - Use in GitLab CI
   - Use in other CI/CD systems

4. **Contribute**:
   - [Contributing Guidelines](../CONTRIBUTING.md) - How to contribute
   - [Development Setup](./development-setup.md) - Set up development environment

## Common Questions

### Q: Can I use workspace-tools with my existing projects?

**A**: Yes! workspace-tools works with existing projects. Just run commands from your workspace root.

### Q: What technologies are supported?

**A**: Node.js, Rust, Go, Python, Java, Kotlin, PHP, and Flutter. See [CLI Command Reference](./cli-command-reference.md) for details.

### Q: Can I customize the behavior?

**A**: Yes! See [Configuration Guide](./configuration-guide.md) for customization options.

### Q: How do I report issues?

**A**: Report issues on [GitHub Issues](https://github.com/workspace-tools/workspace-tools/issues).

### Q: How do I contribute?

**A**: See [Contributing Guidelines](../CONTRIBUTING.md) for how to contribute.

## Resources

- **GitHub**: [workspace-tools/workspace-tools](https://github.com/workspace-tools/workspace-tools)
- **Documentation**: [docs/](./README.md)
- **Issues**: [GitHub Issues](https://github.com/workspace-tools/workspace-tools/issues)
- **Discussions**: [GitHub Discussions](https://github.com/workspace-tools/workspace-tools/discussions)

## See Also

- [Installation Guide](./installation-guide.md) - Detailed installation instructions
- [CLI Command Reference](./cli-command-reference.md) - Complete command documentation
- [Troubleshooting Guide](./troubleshooting-guide.md) - Common issues and solutions
- [README.md](../README.md) - Project overview
