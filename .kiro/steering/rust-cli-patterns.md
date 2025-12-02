---
inclusion: fileMatch
fileMatchPattern: ['**/src/main.rs', '**/src/cli/**/*.rs', '**/src/commands/**/*.rs']
---

# Rust CLI Patterns Steering

**Purpose**: High-level guidance for building command-line applications in Rust. Covers argument parsing, command structure, error handling, and user experience. For comprehensive details, see [Rust CLI Guide](../../best-practices/rust/cli-design.md).

---

## Core Principles

1. **User-Friendly**: CLIs must be intuitive with helpful error messages. Never output raw stack traces to users; always wrap errors with context and actionable guidance.

2. **Composable**: Commands should work well with pipes and other CLI tools. Respect Unix conventions: exit codes (0 = success, non-zero = failure), stdout for output, stderr for errors.

3. **Consistent**: Command structure and output format must be predictable. Use consistent naming (kebab-case for flags), flag conventions (`--flag` for options, `-f` for short forms), and behavior across all commands.

4. **Discoverable**: Help text must be comprehensive and accurate. Every command must have `--help` and `--version`. Include usage examples for complex features.

5. **Efficient**: CLIs should start quickly and use minimal resources. Lazy-load configuration only when needed. Respect user's terminal capabilities (colors, width).

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Argument Parsing** | clap v4 with `#[derive(Parser)]` derive macros | [CLI Guide - Parsing](../../best-practices/rust/cli-design.md#argument-parsing) |
| **Subcommands** | Hierarchical structure with `#[command(subcommand)]` | [CLI Guide - Subcommands](../../best-practices/rust/cli-design.md#subcommands) |
| **Configuration** | Layered: CLI args → env vars → config file → defaults | [CLI Guide - Configuration](../../best-practices/rust/cli-design.md#configuration) |
| **Error Handling** | Explicit error types with context; map to exit codes | [CLI Guide - Errors](../../best-practices/rust/cli-design.md#error-handling) |
| **Output Formats** | Support text (default), JSON, YAML for automation | [CLI Guide - Output](../../best-practices/rust/cli-design.md#output-formatting) |

---

## Decision Criteria

### When to Use Subcommands

Use subcommands when:

- CLI has 3+ distinct operations (e.g., `ricecoder agent run`, `ricecoder agent list`)
- Operations have different arguments or options
- Help text would be too long for a single command

Don't use subcommands when:

- CLI has only 1-2 operations
- All operations share the same arguments
- Subcommands would create unnecessary nesting

### When to Support Interactive Mode

Support interactive mode when:

- User needs to provide complex input (multi-line, sensitive data)
- Command requires user confirmation (destructive operations)
- CLI is used interactively (not in scripts)

Don't support interactive mode when:

- Command is used in CI/CD pipelines
- Input can be provided via arguments or stdin
- Command is part of a larger workflow

### When to Add Configuration Files

Add config files when:

- CLI has 5+ configurable options
- Users need to set defaults for their environment
- Configuration is complex or changes frequently

Don't add config files when:

- CLI has only 1-2 options
- Options are rarely changed
- Command-line arguments are sufficient

---

## See Also

- **Rust CLI Best Practices**: [best-practices/rust/cli-design.md](../../best-practices/rust/cli-design.md) - Comprehensive patterns and examples
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Code quality standards
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Error handling and configuration

---

**For detailed guidance, examples, implementation details, and best practices, see the [Rust CLI Guide](../../best-practices/rust/cli-design.md).**

