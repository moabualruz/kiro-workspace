---
inclusion: fileMatch
fileMatchPattern: ['**/src/main.rs', '**/src/cli/**/*.rs', '**/src/commands/**/*.rs']
---

# Rust CLI Patterns Steering

**Purpose**: Guidance on building command-line applications in Rust with best practices for argument parsing, configuration, and output formatting. For comprehensive details, see [Rust CLI Guide](../../best-practices/rust/cli-design.md).

---

## Core Principles

1. **User-Friendly**: CLIs should be intuitive with helpful error messages. Provide clear feedback for both success and failure cases. Never output raw stack traces to users.
2. **Composable**: Commands should work well with pipes and other CLI tools. Support both interactive and parameter modes. Respect Unix conventions (exit codes, stdout/stderr separation).
3. **Consistent**: Command structure and output format should be predictable. Use consistent naming, flag conventions, and behavior across all commands.
4. **Efficient**: CLIs should start quickly and use minimal resources. Avoid unnecessary allocations; lazy-load configuration only when needed.
5. **Discoverable**: Help text and documentation should be comprehensive. Every command must have `--help`. Include usage examples and link to detailed documentation.

---

## Implementation Standards

| Aspect | Standard | Details |
|--------|----------|---------|
| **Argument Parsing** | clap v4 derive macros | Use `#[derive(Parser)]` for type-safe parsing. Leverage clap's validation for required args, value constraints, and conflicts. Never use `unwrap()` on parsed values. |
| **Subcommands** | Hierarchical structure with clap | Use `#[command(subcommand)]` for nested commands. Keep command hierarchy shallow (2-3 levels max). Each subcommand should be a distinct operation. |
| **Configuration** | Layered: defaults → config file → env vars → CLI args | Support `~/.config/app/config.toml` or similar. CLI args override all. Document precedence clearly. Use `serde` for config deserialization. |
| **Output Formatting** | Multiple formats: text (default), JSON, YAML | Default to human-readable text. Support `--output json` or `--format json` for automation. Use `serde_json` for JSON output. |
| **Error Handling** | Custom error types with context | Use `thiserror` for error definitions. Include suggestions in error messages. Exit with appropriate codes (1 for general error, 2 for usage error). |
| **Interactive Input** | dialoguer crate for prompts | Use for confirmations, selections, and user input. Never force interactive mode; support non-interactive alternatives. |

---

## Decision Guide for AI Assistants

### When to Use Subcommands vs. Flags

**Use subcommands** when:
- Operations are fundamentally different (e.g., `generate`, `validate`, `deploy`)
- Each operation has its own set of arguments
- You want to organize related functionality hierarchically

**Use flags** when:
- Modifying behavior of a single operation (e.g., `--verbose`, `--dry-run`)
- Options are optional and rarely used
- Keeping command flat improves discoverability

**Example**:
```rust
// Good: Subcommands for different operations
app generate --template entity
app validate --strict
app deploy --environment prod

// Avoid: Too many flags for single command
app --generate --template entity --validate --strict --deploy --environment prod
```

### When to Support Multiple Output Formats

**Always support** when:
- Output is consumed by other tools or scripts
- Users need to parse or process the output
- Output is part of a pipeline

**Optional** when:
- Output is primarily for human consumption
- Output is simple (single value or status)
- Parsing is not a use case

**Implementation**:
```rust
#[derive(Parser)]
struct Args {
    #[arg(long, value_parser = ["text", "json", "yaml"])]
    format: Option<String>,
}
```

### When to Make Configuration Interactive

**Use interactive mode** when:
- First-time setup or initialization
- Complex configuration with many options
- User needs guidance on valid values

**Avoid interactive mode** when:
- Running in CI/CD or automated environments
- Configuration can be provided via flags or files
- User prefers non-interactive operation

**Pattern**: Always provide non-interactive alternative:
```rust
// Interactive
app init  // Prompts for configuration

// Non-interactive
app init --name myapp --template standard
```

### When to Add Verbose/Debug Output

**Add `--verbose` flag** when:
- Debugging is a common use case
- Users need to understand what the tool is doing
- Troubleshooting requires detailed information

**Implementation**:
```rust
#[derive(Parser)]
struct Args {
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,  // -v, -vv, -vvv for increasing verbosity
}
```

---

## Common Patterns and Anti-Patterns

### ✅ Good Patterns

**Clear error messages with context**:
```rust
// Good: Specific error with suggestion
Error: Configuration file not found at ~/.config/app/config.toml
Hint: Run 'app init' to create a default configuration
```

**Consistent flag naming**:
```rust
// Good: Consistent across commands
app generate --output file.rs
app validate --output report.json
app deploy --output log.txt
```

**Exit codes that matter**:
```rust
// Good: Meaningful exit codes
0 = success
1 = general error
2 = usage error (invalid arguments)
```

**Help text with examples**:
```rust
#[derive(Parser)]
struct Args {
    /// Output file path
    /// 
    /// Examples:
    ///   app generate --output src/generated.rs
    ///   app generate --output - (write to stdout)
    #[arg(short, long)]
    output: PathBuf,
}
```

### ❌ Anti-Patterns to Avoid

**Raw stack traces to users**:
```rust
// Bad: Exposes internal details
thread 'main' panicked at 'called `Result::unwrap()` on an `Err` value: ...'

// Good: User-friendly error message
Error: Failed to read configuration file: Permission denied
```

**Inconsistent command structure**:
```rust
// Bad: Inconsistent naming and behavior
app generate-code --input file.rs
app validate_schema --schema file.json
app deploy-app --env prod

// Good: Consistent structure
app generate --input file.rs
app validate --schema file.json
app deploy --environment prod
```

**Forcing interactive mode**:
```rust
// Bad: No way to automate
app init  // Always prompts, can't be scripted

// Good: Support both modes
app init  // Interactive
app init --name myapp --template standard  // Non-interactive
```

**Ignoring Unix conventions**:
```rust
// Bad: Doesn't follow Unix conventions
app command  // Prints to stderr on success
app command 2>&1  // Can't separate output

// Good: Follows Unix conventions
app command  // Prints to stdout on success
app command 2>errors.log  // Can separate output
```

---

## Integration with Other Steering

### With Rust Code Quality

- Apply [rust-code-quality.md](./rust-code-quality.md) standards to all CLI code
- Use `thiserror` for error types (not `anyhow` for libraries)
- Ensure zero clippy warnings in CLI code
- Document all public CLI types and functions

### With Module Organization

- Organize CLI code following [rust-module-organization.md](./rust-module-organization.md)
- Re-export command types from `cli/mod.rs`
- Use prelude pattern for commonly-used CLI types
- Keep CLI logic separate from business logic

### With Quality Standards

- Write tests for all command parsing logic
- Test error cases and edge cases
- Verify help text is accurate and complete
- Test output formatting for all supported formats

---

## See Also

- **Rust CLI Best Practices**: [best-practices/rust/cli-design.md](../../best-practices/rust/cli-design.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)
- **Rust Module Organization**: [.kiro/steering/rust-module-organization.md](./rust-module-organization.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Rust CLI Guide](../../best-practices/rust/cli-design.md).**
