# Frequently Asked Questions (FAQ)

## General Questions

### Q: What is workspace-tools?

**A**: workspace-tools (wst) is a cross-platform CLI tool for managing multi-project workspaces. It provides commands for scaffolding projects, generating code, running tests, linting, validating schemas, and more.

### Q: What platforms are supported?

**A**: 
- **Linux**: x86_64, aarch64
- **macOS**: x86_64 (Intel), aarch64 (Apple Silicon)
- **Windows**: x86_64

### Q: What technologies are supported?

**A**: Node.js, Rust, Go, Python, Java, Kotlin, PHP, and Flutter. See [CLI Command Reference](./cli-command-reference.md) for details.

### Q: Is workspace-tools free?

**A**: Yes, workspace-tools is open-source and free to use.

### Q: Can I use workspace-tools with my existing projects?

**A**: Yes! workspace-tools works with existing projects. Just run commands from your workspace root.

### Q: How do I report bugs?

**A**: Report bugs on [GitHub Issues](https://github.com/workspace-tools/workspace-tools/issues).

### Q: How do I request features?

**A**: Request features on [GitHub Discussions](https://github.com/workspace-tools/workspace-tools/discussions).

## Installation Questions

### Q: How do I install workspace-tools?

**A**: See [Installation Guide](./installation-guide.md) for detailed instructions. Quick install:

```bash
# Linux/macOS
curl -L https://github.com/workspace-tools/workspace-tools/releases/latest/download/wst-linux-x86_64 -o wst
chmod +x wst
sudo mv wst /usr/local/bin/

# Or from Cargo
cargo install workspace-tools
```

### Q: Can I build from source?

**A**: Yes! See [Building from Source](./installation-guide.md#building-from-source) for instructions.

### Q: What are the system requirements?

**A**: 
- **Minimum**: 100 MB disk space, 512 MB RAM
- **Recommended**: 500 MB disk space, 2 GB RAM
- **Build from source**: Rust 1.70+, build tools

### Q: Can I install to a custom location?

**A**: Yes! Download the binary and place it anywhere in your PATH, or use `cargo install --path .` to install to `~/.cargo/bin/`.

### Q: How do I uninstall?

**A**: 
- If installed via Cargo: `cargo uninstall workspace-tools`
- If installed manually: Delete the binary from its location

## Usage Questions

### Q: How do I create a new project?

**A**: Use the `scaffold` command:

```bash
wst scaffold --name my-api --technology typescript-nestjs
```

Or use interactive mode:

```bash
wst scaffold
```

### Q: How do I generate code?

**A**: Use the `generate` command:

```bash
wst generate --template domain/entity --language TypeScript --name User
```

Or use interactive mode:

```bash
wst generate
```

### Q: How do I run tests?

**A**: Use the `test` command:

```bash
wst test
wst test --filter api
wst test --verbose
```

### Q: How do I lint my code?

**A**: Use the `lint` command:

```bash
wst lint
wst lint --fix
wst lint --filter api
```

### Q: How do I validate schemas?

**A**: Use the `validate-schemas` command:

```bash
wst validate-schemas
wst validate-schemas --path shared/
wst validate-schemas --check-breaking
```

### Q: How do I generate a training dataset?

**A**: Use the `dataset-builder` command:

```bash
wst dataset-builder
wst dataset-builder --split-mode
wst dataset-builder --config dataset-config.yaml
```

### Q: How do I profile for performance?

**A**: Use the `profile` command:

```bash
wst profile --workflow generation
wst profile --baseline --workflow generation --version v1.0.0
wst profile --workflow generation --compare-baseline v1.0.0
```

## Configuration Questions

### Q: How do I configure workspace-tools?

**A**: See [Configuration Guide](./configuration-guide.md) for detailed instructions. Configuration can be done via:
- Configuration files (YAML or TOML)
- Environment variables
- Command-line options

### Q: Can I customize the behavior?

**A**: Yes! Most commands support customization via options. See [CLI Command Reference](./cli-command-reference.md) for details.

### Q: How do I set up CI/CD integration?

**A**: See [CI/CD Integration Guide](./ci-cd-integration-guide.md) for examples with GitHub Actions, GitLab CI, and other systems.

## Troubleshooting Questions

### Q: I get "command not found" error

**A**: Make sure `wst` is in your PATH:

```bash
which wst  # Linux/macOS
where wst  # Windows
```

If not found, reinstall or add to PATH. See [Troubleshooting Guide](./troubleshooting-guide.md) for details.

### Q: I get "Permission denied" error

**A**: Make the binary executable:

```bash
chmod +x /path/to/wst
```

### Q: Build fails with linker error

**A**: Install build tools:

```bash
# Ubuntu/Debian
sudo apt-get install build-essential

# macOS
xcode-select --install

# Windows
# Install Visual Studio Build Tools
```

### Q: Tests are slow

**A**: Try these optimizations:

```bash
# Run in release mode
cargo test --release

# Run in parallel
cargo test -- --test-threads=4

# Filter to specific tests
wst test --filter api
```

### Q: I'm out of memory during build

**A**: Reduce parallelism:

```bash
cargo build -j 1
```

See [Troubleshooting Guide](./troubleshooting-guide.md) for more solutions.

## Performance Questions

### Q: How can I improve performance?

**A**: 
1. Use release builds: `cargo build --release`
2. Run tests in parallel: `cargo test -- --test-threads=4`
3. Use caching: Enable incremental compilation
4. Profile to identify bottlenecks: `wst profile --workflow generation`

### Q: How do I profile my code?

**A**: Use the `profile` command:

```bash
wst profile --workflow generation
wst profile --workflow generation --duration 30s
wst profile --workflow generation --compare-baseline v1.0.0
```

### Q: What are typical performance metrics?

**A**: Typical performance metrics:
- Scaffold: 1-5 seconds
- Generate: <1 second
- Test: Depends on project size (1-60 seconds)
- Lint: Depends on project size (1-30 seconds)
- Validate schemas: <5 seconds

## Security Questions

### Q: Is workspace-tools secure?

**A**: Yes, workspace-tools follows security best practices:
- No network access by default
- No code execution
- Input validation
- Secure error handling

### Q: Does workspace-tools collect data?

**A**: No, workspace-tools does not collect any data. It runs entirely locally.

### Q: Can I use workspace-tools in production?

**A**: Yes, workspace-tools is designed for production use. It's used in many production environments.

## Development Questions

### Q: How do I contribute?

**A**: See [Contributing Guidelines](../CONTRIBUTING.md) for how to contribute.

### Q: How do I set up a development environment?

**A**: See [Development Setup](./development-setup.md) for instructions.

### Q: How do I run tests?

**A**: 
```bash
cargo test
cargo test --all
cargo test --release
```

### Q: How do I build documentation?

**A**: 
```bash
cargo doc --no-deps --open
```

### Q: How do I submit a pull request?

**A**: See [Contributing Guidelines](../CONTRIBUTING.md) for the pull request process.

## Licensing Questions

### Q: What license is workspace-tools under?

**A**: workspace-tools is licensed under the MIT License. See [LICENSE](../LICENSE) for details.

### Q: Can I use workspace-tools commercially?

**A**: Yes, the MIT License allows commercial use.

### Q: Can I modify workspace-tools?

**A**: Yes, the MIT License allows modifications. See [LICENSE](../LICENSE) for details.

## Integration Questions

### Q: Can I integrate workspace-tools with my CI/CD pipeline?

**A**: Yes! See [CI/CD Integration Guide](./ci-cd-integration-guide.md) for examples.

### Q: Can I use workspace-tools with Docker?

**A**: Yes! You can use workspace-tools in Docker containers. See [Docker Integration Guide](./docker-integration-guide.md) for details.

### Q: Can I use workspace-tools with GitHub Actions?

**A**: Yes! See [GitHub Actions Integration](./ci-cd-integration-guide.md#github-actions) for examples.

### Q: Can I use workspace-tools with GitLab CI?

**A**: Yes! See [GitLab CI Integration](./ci-cd-integration-guide.md#gitlab-ci) for examples.

## More Questions?

If you have questions not answered here:

1. Check the [Documentation Index](../DOCUMENTATION_INDEX.md)
2. Search [GitHub Issues](https://github.com/workspace-tools/workspace-tools/issues)
3. Ask on [GitHub Discussions](https://github.com/workspace-tools/workspace-tools/discussions)
4. See [Troubleshooting Guide](./troubleshooting-guide.md) for common issues

## See Also

- [Installation Guide](./installation-guide.md) - Installation instructions
- [Getting Started Guide](./getting-started-guide.md) - Step-by-step setup
- [CLI Command Reference](./cli-command-reference.md) - Command documentation
- [Troubleshooting Guide](./troubleshooting-guide.md) - Common issues and solutions
- [README.md](../README.md) - Project overview
