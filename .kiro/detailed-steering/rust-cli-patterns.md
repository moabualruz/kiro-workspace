---
inclusion: fileMatch
fileMatchPattern: ['**/src/main.rs', '**/src/cli/**/*.rs', '**/src/commands/**/*.rs']
---

# Rust CLI Patterns

**Purpose**: Building command-line applications in Rust. Covers argument parsing, command structure, error handling, and user experience.

## Core Principles

User-friendly with helpful error messages (never raw stack traces). Composable with Unix conventions (exit codes, stdout/stderr). Consistent naming and behavior. Discoverable with comprehensive help text. Efficient startup and resource usage.

## Standards

| Aspect | Standard |
|--------|----------|
| **Argument Parsing** | clap v4 with `#[derive(Parser)]` derive macros |
| **Subcommands** | Hierarchical structure with `#[command(subcommand)]` |
| **Configuration** | Layered: CLI args → env vars → config file → defaults |
| **Error Handling** | Explicit error types with context; map to exit codes |
| **Output Formats** | Support text (default), JSON, YAML for automation |

## Decision Criteria

**Use Subcommands When**: CLI has 3+ distinct operations, operations have different arguments, help text would be too long for single command

**Don't Use Subcommands When**: CLI has only 1-2 operations, all operations share same arguments, subcommands create unnecessary nesting

**Support Interactive Mode When**: User needs complex input (multi-line, sensitive), command requires confirmation (destructive), CLI used interactively

**Don't Support Interactive Mode When**: Used in CI/CD pipelines, input can be provided via arguments/stdin, part of larger workflow

**Add Config Files When**: CLI has 5+ configurable options, users need environment defaults, configuration is complex/changes frequently

**Don't Add Config Files When**: CLI has only 1-2 options, options rarely changed, command-line arguments sufficient

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "CLI", "command line", "clap", "subcommands", "arguments", "terminal", "console", "interactive"

**CLI Enforcement**: 
- Use clap v4 with derive macros
- Implement proper error handling with exit codes
- Provide comprehensive help text
- Support multiple output formats

## Conditional Loading

**Always Load**: When building CLI applications, command-line tools, terminal interfaces

**Load When Needed** (trigger keywords in parentheses):

- **Rust Quality** (rust, quality, clippy): [rust-code-quality.md](./rust-code-quality.md)
- **Architecture** (architecture, patterns): [architecture-standards.md](./architecture-standards.md)
- **Configuration** (config, settings): [configuration-driven-architecture.md](./configuration-driven-architecture.md)
- **Error Handling** (errors, validation): Error handling patterns

## See Also

**Best Practices**: [Rust CLI Guide](../../learning/best-practices/rust/cli-design.md) | [Rust Code Quality](./rust-code-quality.md) | [Architecture Standards](./architecture-standards.md)

