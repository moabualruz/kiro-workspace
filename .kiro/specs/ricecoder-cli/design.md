# Ricecoder CLI Foundation - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The CLI module provides the command-line interface for RiceCoder, including command routing, shell completion, beautiful terminal UX similar to Claude Code and OpenCode, and chat mode integration with spec awareness. The binary is named `rice` for ease of typing, with branded prompts using the `r[` visual identity.

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                      CLI Application (rice)                       │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │   Command    │  │   Shell      │  │    Interactive       │   │
│  │   Router     │  │  Completion  │  │      Chat Mode       │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │   Output     │  │   Input      │  │    Progress &        │   │
│  │  Formatter   │  │   Handler    │  │    Streaming         │   │
│  │  (Styled)    │  │  (Multi-line)│  │    Output            │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │   Branding   │  │   Spec       │  │    Knowledge Base    │   │
│  │   & Visual   │  │   Context    │  │    Integration       │   │
│  │   Identity   │  │   Loader     │  │                      │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

## Components

### CommandRouter

- Parses command-line arguments using `clap`
- Routes to appropriate command handlers
- Supports subcommands and multi-call binary pattern
- Reuses patterns from `automation/src/cli/router.rs`

### ShellCompletion

- Generates completions for bash, zsh, fish, PowerShell
- Dynamic completion based on project context
- Completion for spec names, template names, provider names
- Reuses patterns from `automation/src/cli/completion.rs`

### InteractiveMode (Chat)

- REPL-style interactive session with spec awareness
- History support with persistence
- Context-aware suggestions from project specs and knowledge base
- Supports switching between chat and task-driven modes
- Loads project specs and knowledge base on startup

### OutputFormatter

- Styled output with colors (using `owo-colors` for cross-platform support)
- Syntax highlighting for code blocks (using `syntect`)
- Progress spinners and bars (using `indicatif`)
- Error formatting with suggestions and context
- Branded prompts using `r[` visual identity
- Reuses patterns from `automation/src/utils/colors.rs`

### InputHandler

- Multi-line input support (using `rustyline`)
- Readline-style editing with history
- History navigation and persistence
- Reuses patterns from `automation/src/cli/prompts.rs`

### BrandingManager

- Loads ASCII logo from `.branding/Ascii1.txt`
- Displays branding on CLI startup and version command
- Supports SVG/PNG logos when terminal supports images
- Fallback to simple text branding for limited terminals
- Manages visual identity throughout CLI

### SpecContextLoader

- Loads project specs from `.kiro/specs/` directory
- Loads global knowledge base
- Provides context to chat mode for spec-aware suggestions
- Enables code generation aligned with project specifications

## Commands

| Command | Description | Handler | Invocation |
|---------|-------------|---------|-----------|
| `init` | Initialize project with ricecoder config | `InitCommand` | `rice init` or `rice-init` |
| `gen` | Generate code from specification | `GenCommand` | `rice gen` or `rice-gen` |
| `chat` | Interactive chat mode with spec awareness | `ChatCommand` | `rice chat` or `rice-chat` |
| `refactor` | Refactor existing code | `RefactorCommand` | `rice refactor` or `rice-refactor` |
| `review` | Review code for improvements | `ReviewCommand` | `rice review` or `rice-review` |
| `config` | Manage configuration settings | `ConfigCommand` | `rice config` or `rice-config` |
| `help` | Display help information | Built-in | `rice help` or `rice --help` |
| `version` | Display version with branding | Built-in | `rice --version` |

## Data Models

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rice")]
#[command(about = "Terminal-first, spec-driven coding assistant")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Verbose output with detailed information
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Minimize output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Preview changes without applying them
    #[arg(long, global = true)]
    pub dry_run: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Init(InitArgs),
    Gen(GenArgs),
    Chat(ChatArgs),
    Refactor(RefactorArgs),
    Review(ReviewArgs),
    Config(ConfigArgs),
    Completions(CompletionsArgs),
}

#[derive(Args)]
pub struct ChatArgs {
    /// Initial message to send (optional)
    pub message: Option<String>,

    /// AI provider to use
    #[arg(short, long)]
    pub provider: Option<String>,

    /// Model to use
    #[arg(short, long)]
    pub model: Option<String>,
}

/// Branded prompt for interactive mode
pub const BRANDED_PROMPT: &str = "r[ > ";

/// Output styling configuration
pub struct OutputStyle {
    pub success: Style,
    pub error: Style,
    pub warning: Style,
    pub info: Style,
    pub code: Style,
    pub prompt: Style,
}
```

## Multi-Call Binary Pattern

The CLI supports both subcommand and standalone binary invocation:

```rust
fn main() {
    let binary_name = std::env::args()
        .next()
        .and_then(|s| Path::new(&s).file_stem().map(|s| s.to_string_lossy().to_string()));

    match binary_name.as_deref() {
        Some("rice-gen") => run_gen_command(),
        Some("rice-chat") => run_chat_command(),
        Some("rice-init") => run_init_command(),
        Some("rice-refactor") => run_refactor_command(),
        Some("rice-review") => run_review_command(),
        Some("rice-config") => run_config_command(),
        _ => run_main_cli(),  // rice command with subcommands
    }
}
```

**Rationale**: Allows both `rice gen` and `rice-gen` to work identically, supporting different user preferences and shell integration patterns.

## Output Styling

```rust
impl Default for OutputStyle {
    fn default() -> Self {
        Self {
            success: Style::new().green().bold(),
            error: Style::new().red().bold(),
            warning: Style::new().yellow(),
            info: Style::new().blue(),
            code: Style::new().cyan(),
            prompt: Style::new().magenta().bold(),
        }
    }
}
```

**Design Decision**: Uses `owo-colors` for cross-platform color support (Windows, macOS, Linux). Styled output provides visual feedback similar to Claude Code and OpenCode.

**Design Decision**: Uses `owo-colors` for cross-platform color support (Windows, macOS, Linux). Styled output provides visual feedback similar to Claude Code and OpenCode.

## Streaming Output and Progress

For long-running operations, the CLI displays:

- **Spinners**: Using `indicatif` for indeterminate progress
- **Progress bars**: For operations with known duration
- **Streaming output**: Real-time display of agent thinking and code generation
- **Status updates**: Clear indication of current operation

**Example**:

```text
r[ > Generating code...
  ⠋ Analyzing specifications...
  ✓ Loaded 3 specs
  ⠙ Generating implementation...
  ✓ Generated 5 files
```

## Branding and Visual Identity

The CLI displays branding in several contexts:

1. **Startup**: ASCII logo from `.branding/Ascii1.txt`
2. **Version**: `rice --version` shows version with branding
3. **Prompts**: Interactive prompts use `r[` visual identity
4. **Errors**: Error messages include branding context
5. **Terminal Support**: Detects terminal capabilities and uses SVG/PNG logos when available, falls back to ASCII

**Design Decision**: Branding is loaded once at startup and cached for performance. Terminal capability detection ensures graceful degradation on limited terminals.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Command Routing Completeness

*For any* valid command string, the router SHALL either execute the appropriate handler or return a helpful error message with suggestions.
**Validates: Requirements 1.1, 1.2**

### Property 2: Shell Completion Consistency

*For any* partial command input, shell completion SHALL return only valid completions that would result in executable commands.
**Validates: Requirements 1.4**

### Property 3: Output Formatting Idempotence

*For any* output content, formatting the same content twice SHALL produce identical results.
**Validates: Requirements 3.1**

### Property 4: Multi-Call Binary Equivalence

*For any* command, invoking it as `rice <command>` SHALL produce identical results to invoking it as `rice-<command>`.
**Validates: Requirements 6.1, 6.2, 6.4**

### Property 5: Spec Context Loading

*For any* project with specs in `.kiro/specs/`, entering chat mode SHALL load all available specs and make them accessible for context-aware suggestions.
**Validates: Requirements 4.2, 4.3**

### Property 6: Error Message Helpfulness

*For any* invalid command, the error message SHALL include the invalid command, a suggestion of valid alternatives, and a link to help documentation.
**Validates: Requirements 1.2, 5.1**

---

## Error Handling

- All errors return `Result<T, CliError>`
- `CliError` includes context, suggestions, and documentation links
- User-friendly messages with technical details in verbose mode
- Errors are styled with the error color and include helpful context
- Reuses patterns from `automation/src/cli/error.rs`

## Chat Mode with Spec Integration

### Spec Context Loading

On startup, chat mode:

1. Detects project root (`.kiro/` directory)
2. Loads all specs from `.kiro/specs/`
3. Loads global knowledge base
4. Makes context available to chat handler
5. Enables spec-aware suggestions and code generation

### Mode Switching

Users can switch between chat and task-driven modes:

- `@specs` - Reference specific specs
- `@kb` - Reference knowledge base
- `/task` - Switch to task-driven mode
- `/exit` - Exit chat mode

## Testing Strategy

### Unit Tests

- Command parsing tests
- Output formatting tests
- Completion generation tests
- Branding loading tests
- Spec context loading tests

### Property-Based Tests

- Command routing completeness (Property 1)
- Shell completion validity (Property 2)
- Output formatting consistency (Property 3)
- Multi-call binary equivalence (Property 4)
- Spec context loading (Property 5)
- Error message helpfulness (Property 6)

### Integration Tests

- End-to-end command execution
- Interactive chat mode with spec context
- Multi-call binary invocation
- Branding display on startup

---

## Dependencies

- `clap` - Command-line argument parsing
- `owo-colors` - Cross-platform terminal colors
- `indicatif` - Progress indicators and spinners
- `rustyline` - Readline support with history
- `syntect` - Syntax highlighting for code blocks
- `serde` / `serde_json` - Configuration serialization
- `tokio` - Async runtime (for streaming output)

## Code Reuse Strategy

This design reuses patterns and code from `automation/src/cli/`:

- Command routing patterns from `router.rs`
- Argument parsing patterns from `parser.rs`
- Interactive prompts from `prompts.rs`
- Shell completion from `completion.rs`
- CLI error handling from `error.rs`
- Terminal colors from `utils/colors.rs`

**Rationale**: Ensures consistency with existing automation CLI and reduces duplication. See [ricecoder-reuse.md](../../../.kiro/steering/ricecoder-reuse.md) for full guidance.
