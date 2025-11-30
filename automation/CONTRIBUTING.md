# Contributing to Workspace Tools

Thank you for your interest in contributing to Workspace Tools! This document provides guidelines and instructions for contributing to the project.

## Code of Conduct

This project adheres to the Contributor Covenant Code of Conduct. By participating, you are expected to uphold this code. Please report unacceptable behavior to the project maintainers.

## Getting Started

### Prerequisites

- **Rust 1.70+**: Install from [rustup.rs](https://rustup.rs/)
- **Git**: For version control
- **Platform-specific tools**:
  - **Windows**: Visual Studio Build Tools with Windows SDK
  - **Linux**: Build essentials (`build-essential` on Ubuntu/Debian)
  - **macOS**: Xcode Command Line Tools

### Setting Up Your Development Environment

1. **Fork the repository** on GitHub
2. **Clone your fork**:
   ```bash
   git clone https://github.com/YOUR_USERNAME/automation.git
   cd automation
   ```
3. **Add upstream remote**:
   ```bash
   git remote add upstream https://github.com/workspace-tools/automation.git
   ```
4. **Build the project**:
   ```bash
   cargo build
   ```
5. **Run tests**:
   ```bash
   cargo test --all
   ```
6. **Check code quality**:
   ```bash
   cargo clippy -- -D warnings
   cargo fmt --check
   ```

## Development Workflow

### Creating a Feature Branch

1. **Update your local main branch**:
   ```bash
   git fetch upstream
   git checkout main
   git rebase upstream/main
   ```

2. **Create a feature branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```

### Making Changes

1. **Write your code** following the [Code Quality Standards](#code-quality-standards)
2. **Write tests** for your changes
3. **Run tests locally**:
   ```bash
   cargo test --all
   ```
4. **Check code quality**:
   ```bash
   cargo clippy -- -D warnings
   cargo fmt
   ```
5. **Commit your changes** with clear, descriptive messages:
   ```bash
   git commit -m "feat: add new feature description"
   ```

### Submitting a Pull Request

1. **Push your branch** to your fork:
   ```bash
   git push origin feature/your-feature-name
   ```

2. **Create a Pull Request** on GitHub with:
   - Clear title describing the change
   - Description of what changed and why
   - Reference to any related issues (e.g., "Fixes #123")
   - Screenshots or examples if applicable

3. **Respond to feedback** from reviewers
4. **Keep your branch updated** if there are conflicts:
   ```bash
   git fetch upstream
   git rebase upstream/main
   git push --force-with-lease origin feature/your-feature-name
   ```

## Code Quality Standards

### Rust Code Style

- Follow [Rust naming conventions](https://rust-lang.github.io/api-guidelines/naming.html)
- Use `snake_case` for variables and functions
- Use `PascalCase` for types and traits
- Use `SCREAMING_SNAKE_CASE` for constants

### Code Quality Requirements

- **Zero compiler warnings**: All code must compile without warnings
- **Clippy compliance**: Run `cargo clippy -- -D warnings` and fix all warnings
- **Formatting**: Run `cargo fmt` to format code
- **Documentation**: All public APIs must have doc comments with examples
- **Tests**: Write tests for all new functionality

### Error Handling

- Use `Result<T, E>` for fallible operations
- Use `thiserror` for custom error types
- Never use `unwrap()` in library code
- Propagate errors with the `?` operator
- Provide context in error messages

### Module Organization

- Re-export public types in `mod.rs`
- Keep modules focused and well-organized
- Use prelude pattern for commonly-imported types
- Document module purpose and structure

## Testing

### Unit Tests

- Write unit tests in the same file as the code being tested
- Use `#[test]` attribute for test functions
- Test both success and error cases
- Aim for 80%+ code coverage

### Integration Tests

- Create integration tests in the `tests/` directory
- Test end-to-end workflows
- Test interactions between modules

### Running Tests

```bash
# Run all tests
cargo test --all

# Run tests with output
cargo test --all -- --nocapture

# Run specific test
cargo test test_name

# Run tests with coverage (requires tarpaulin)
cargo tarpaulin --out Html
```

## Documentation

### Code Documentation

- Use `///` for doc comments on public items
- Include examples in doc comments
- Link to related types and functions
- Document error conditions

Example:
```rust
/// Parses a configuration file.
///
/// # Arguments
///
/// * `path` - Path to the configuration file
///
/// # Returns
///
/// Returns a `Config` struct on success, or a `ConfigError` on failure.
///
/// # Examples
///
/// ```
/// use workspace_tools::config::parse_config;
/// use std::path::Path;
///
/// let config = parse_config(Path::new("config.toml"))?;
/// ```
pub fn parse_config(path: &Path) -> Result<Config, ConfigError> {
    // ...
}
```

### README and Guides

- Keep README.md up-to-date
- Document new features in appropriate guides
- Include examples and usage instructions
- Link to comprehensive documentation

## Commit Message Guidelines

Follow the [Conventional Commits](https://www.conventionalcommits.org/) format:

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

- `feat`: A new feature
- `fix`: A bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, missing semicolons, etc.)
- `refactor`: Code refactoring without feature changes
- `perf`: Performance improvements
- `test`: Adding or updating tests
- `chore`: Build process, dependencies, or tooling changes

### Examples

```
feat(cli): add support for JSON output format

Adds --output json flag to all commands for machine-readable output.
Implements JSON serialization for all response types.

Fixes #123
```

```
fix(parser): handle edge case in template parsing

Previously, templates with nested braces would fail to parse.
Now correctly handles arbitrary nesting levels.

Fixes #456
```

## Reporting Issues

### Bug Reports

Include:
- Clear description of the bug
- Steps to reproduce
- Expected behavior
- Actual behavior
- Environment (OS, Rust version, etc.)
- Relevant logs or error messages

### Feature Requests

Include:
- Clear description of the feature
- Use case and motivation
- Proposed implementation (if applicable)
- Examples of similar features in other tools

## Review Process

1. **Automated checks**: GitHub Actions runs tests and quality checks
2. **Code review**: At least one maintainer reviews the code
3. **Feedback**: Reviewers may request changes
4. **Approval**: Once approved, the PR can be merged
5. **Merge**: Maintainers merge the PR to main

## Release Process

Releases follow [Semantic Versioning](https://semver.org/):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes (backward compatible)

Release notes are generated from commit messages and pull requests.

## Questions?

- **Documentation**: Check the [README](README.md) and [docs/](docs/) directory
- **Issues**: Search existing issues or create a new one
- **Discussions**: Use GitHub Discussions for questions and ideas

## License

By contributing to this project, you agree that your contributions will be licensed under the MIT License.

---

Thank you for contributing to Workspace Tools!
