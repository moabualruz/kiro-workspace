# Agent Guidelines

## Build Commands
- **Build**: `cargo build`
- **Release build**: `cargo build --release`
- **Check**: `cargo check`

## Test Commands
- **Run all tests**: `cargo test`
- **Run specific test**: `cargo test test_name`
- **Run tests with output**: `cargo test -- --nocapture`
- **Run benchmarks**: `cargo bench`

## Lint and Format
- **Format code**: `cargo fmt`
- **Check formatting**: `cargo fmt -- --check`
- **Lint**: `cargo clippy`
- **Lint with warnings as errors**: `cargo clippy -- -D warnings`

## Agent Steering Rules
Refer to .kiro/steering/ directory for comprehensive agent behavior guidelines, including:
- Workspace governance and project isolation
- Architecture standards and configuration-driven patterns
- Code quality and review standards
- Language-specific conventions
- Operations and observability
See .kiro/steering/INDEX.md for the complete index.

## Code Style Guidelines
- **Naming**: snake_case for functions/variables, PascalCase for types, SCREAMING_SNAKE_CASE for constants
- **Error Handling**: Use Result<T, E>; avoid unwrap(); use thiserror for custom errors
- **Imports**: Group by std, external, internal; use absolute paths
- **Formatting**: 4 spaces, 100 char lines, rustfmt
- **Types**: Implement Debug/Clone; use newtype pattern; prefer associated types

## Cursor Rules
None configured.

## Copilot Instructions
None configured.