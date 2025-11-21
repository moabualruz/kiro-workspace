# Task 6 Research: CLI-Specific Best Practices

## Design Sections Reviewed

From `design.md`:

- **CLI Design Component**: Command-line interface patterns and architecture
- **CLI Argument Parsing Component**: Clap v4 derive macros, subcommands, shell completion
- **CLI Output Formatting Component**: Colored output, progress bars, JSON/YAML formatting
- **CLI Error Messages Component**: User-friendly error handling, exit codes, context
- **CLI Interactive Component**: Interactive prompts with dialoguer/inquire, REPL with rustyline
- **CLI Configuration Component**: Configuration management, environment variables, config files

## Requirements Reviewed

From `requirements.md`:

### Requirement 9: CLI Application Design

- 9.1: Clap v4 derive macros, command hierarchies, subcommands, flags, arguments with modern patterns
- 9.2: Input validation, interactive prompts with dialoguer/inquire, shell completion with clap_complete
- 9.3: Structured output formats (JSON, YAML), progress indicators with indicatif, colored output with colored crate
- 9.4: User-friendly error messages, exit codes, error recovery, context with anyhow/thiserror
- 9.5: Terminal UI patterns, event handling, state management, REPL-like interfaces with rustyline

## Best Practices Researched

### 1. Clap v4 Argument Parsing

**Modern Approach**:

- Use derive macros (not builder pattern)
- Declarative syntax with attributes
- Automatic help generation
- Type-safe argument parsing
- Subcommand hierarchies

**Key Features**:

- `#[derive(Parser)]` for CLI structs
- `#[command]` for command metadata
- `#[arg]` for argument configuration
- `#[subcommand]` for subcommands
- Value validation with custom types
- Default values and environment variables

**Best Practices**:

- Use strong types for arguments (not strings)
- Implement `ValueEnum` for choices
- Use `#[arg(value_parser)]` for custom parsing
- Leverage type system for validation
- Document with `#[doc]` attributes

**Example Pattern**:

```rust
#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A CLI tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new resource
    Create {
        #[arg(short, long)]
        name: String,
        
        #[arg(short, long, value_parser = clap::value_parser!(u32))]
        count: u32,
    },
}
```

### 2. Shell Completion Generation

**clap_complete Crate**:

- Generate completions for bash, zsh, fish, powershell
- Build script integration
- Runtime generation option
- Automatic subcommand completion

**Best Practices**:

- Generate completions at build time
- Include in distribution
- Support multiple shells
- Test completions work correctly

**Implementation**:

```rust
// In build.rs
use clap_complete::{generate_to, shells};

let mut cmd = Cli::command();
generate_to(shells::Bash, &mut cmd, "myapp", "target/completions")?;
```

### 3. Interactive Prompts

**dialoguer vs inquire**:

- `dialoguer` - Simpler, more mature
- `inquire` - More modern, better UX
- Both support text input, selections, confirmations

**Best Practices**:

- Use for user confirmation
- Provide sensible defaults
- Show validation errors clearly
- Support non-interactive mode (for scripts)

**Example Pattern**:

```rust
use inquire::Select;

let options = vec!["Option 1", "Option 2", "Option 3"];
let answer = Select::new("Choose:", options).prompt()?;
```

### 4. Output Formatting

**Colored Output**:

- `colored` crate for ANSI colors
- Respect NO_COLOR environment variable
- Use colors for emphasis, not information
- Ensure readable in light/dark terminals

**Structured Output**:

- JSON with `serde_json`
- YAML with `serde_yaml`
- Tables with `prettytable` or `tabled`
- CSV with `csv` crate

**Progress Indicators**:

- `indicatif` for progress bars
- Support for spinners
- Multi-progress support
- Respect NO_COLOR for progress bars

**Best Practices**:

- Default to human-readable output
- Support `--json` flag for machine-readable
- Use colors for visual hierarchy
- Show progress for long operations
- Respect terminal capabilities

### 5. Error Messages

**User-Friendly Errors**:

- Clear, actionable error messages
- Suggest solutions when possible
- Include context (what were you doing?)
- Use appropriate exit codes

**Exit Codes**:

- 0 = success
- 1 = general error
- 2 = misuse of command
- 64-78 = specific error codes (sysexits)

**Error Context**:

- Use `anyhow::Context` for error chains
- Include relevant information
- Avoid technical jargon
- Suggest next steps

**Example Pattern**:

```rust
fn main() -> Result<()> {
    let result = run();
    match result {
        Ok(_) => std::process::exit(0),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
```

### 6. Configuration Management

**Configuration Sources** (in priority order):

1. Command-line arguments (highest priority)
2. Environment variables
3. Configuration files
4. Defaults (lowest priority)

**Configuration Files**:

- TOML for human-readable config
- YAML for complex structures
- JSON for programmatic generation
- Use `config` crate for merging

**Best Practices**:

- Support multiple config file locations
- Merge configurations properly
- Validate configuration
- Provide example config files
- Document all options

**Example Pattern**:

```rust
#[derive(Deserialize)]
struct Config {
    #[serde(default)]
    server: ServerConfig,
    
    #[serde(default)]
    logging: LoggingConfig,
}

impl Config {
    fn load() -> Result<Self> {
        let config = config::Config::builder()
            .add_source(config::File::with_name("config"))
            .add_source(config::Environment::with_prefix("APP"))
            .build()?;
        config.try_deserialize()
    }
}
```

### 7. REPL and Interactive Interfaces

**rustyline for REPL**:

- Line editing with history
- Tab completion
- Syntax highlighting
- Persistent history

**Terminal UI**:

- `ratatui` for TUI applications
- `crossterm` for terminal control
- Event handling for user input
- State management for UI

**Best Practices**:

- Provide both interactive and batch modes
- Support piping for scripting
- Handle terminal resize events
- Graceful shutdown

### 8. Command Dispatch Patterns

**Trait-Based Dispatch**:

- Define command trait
- Implement for each command
- Dispatch based on enum
- Extensible architecture

**Example Pattern**:

```rust
trait Command {
    fn execute(&self) -> Result<()>;
}

impl Command for CreateCommand {
    fn execute(&self) -> Result<()> {
        // Implementation
    }
}

match cli.command {
    Commands::Create(cmd) => cmd.execute()?,
    Commands::Delete(cmd) => cmd.execute()?,
}
```

### 9. Testing CLI Applications

**Snapshot Testing**:

- Use `snapbox` for CLI output testing
- Capture stdout/stderr
- Compare against snapshots
- Detect regressions

**Integration Testing**:

- Test full CLI workflows
- Use temporary directories
- Mock external services
- Test error cases

**Example Pattern**:

```rust
#[test]
fn test_help_output() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help");
    cmd.assert_success()
        .stdout(predicate::str::contains("Usage:"));
}
```

### 10. Real-World Examples from Automation Tool

The automation tool demonstrates:

- **Command dispatch** with subcommands
- **Error handling** with context
- **Configuration management** with environment variables
- **Output formatting** with colors and JSON
- **Progress indicators** for long operations
- **Interactive prompts** for user confirmation
- **Testing** with snapshot testing

## Recommended Approach

### cli-design.md

- Overview of CLI architecture
- Command dispatch patterns
- Subcommand hierarchies
- State management
- Real-world examples

### cli-argument-parsing.md

- Clap v4 derive macros
- Argument types and validation
- Subcommands and groups
- Shell completion generation
- Environment variable integration

### cli-output-formatting.md

- Colored output with colored crate
- Structured output (JSON, YAML)
- Progress indicators with indicatif
- Tables and formatting
- Respecting terminal capabilities

### cli-error-messages.md

- User-friendly error messages
- Exit codes and conventions
- Error context and chains
- Suggesting solutions
- Logging errors

### cli-interactive.md

- Interactive prompts with dialoguer/inquire
- REPL with rustyline
- Terminal UI with ratatui
- Event handling
- State management

### cli-configuration.md

- Configuration file formats
- Environment variables
- Command-line overrides
- Configuration merging
- Validation and defaults

## Implementation Considerations

- All documents should include practical code examples
- Include both correct and incorrect patterns (marked)
- Reference automation tool examples where applicable
- Link to related documents in best-practices/rust/
- Include testing examples
- Follow style-guides/rust.md conventions
- Ensure examples compile and run correctly

## Gaps or Concerns

- Need to ensure examples compile and run correctly
- Need to verify clap v4 patterns are current
- Need to ensure interactive patterns work cross-platform
- Need to balance comprehensiveness with readability

## Sources

- Clap documentation: <https://docs.rs/clap/>
- Clap examples: <https://github.com/clap-rs/clap/tree/master/examples>
- Indicatif: <https://docs.rs/indicatif/>
- Dialoguer: <https://docs.rs/dialoguer/>
- Inquire: <https://docs.rs/inquire/>
- Rustyline: <https://docs.rs/rustyline/>
- Ratatui: <https://docs.rs/ratatui/>
- Snapbox: <https://docs.rs/snapbox/>
- Automation tool codebase: Real-world examples
