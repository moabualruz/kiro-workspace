# Ricecoder CLI Foundation - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The CLI module provides the command-line interface for RiceCoder, including command routing, shell completion, beautiful terminal UX, and chat mode integration.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                      CLI Application                         │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Command   │  │   Shell     │  │    Interactive      │ │
│  │   Router    │  │ Completion  │  │      Mode           │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Output    │  │   Input     │  │    Progress         │ │
│  │  Formatter  │  │   Handler   │  │    Indicators       │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### CommandRouter
- Parses command-line arguments using `clap`
- Routes to appropriate command handlers
- Supports subcommands and multi-call binary pattern

### ShellCompletion
- Generates completions for bash, zsh, fish, PowerShell
- Dynamic completion based on project context
- Completion for spec names, template names, provider names

### InteractiveMode
- REPL-style interactive session
- History support with persistence
- Context-aware suggestions

### OutputFormatter
- Styled output with colors (using `colored` or `owo-colors`)
- Syntax highlighting for code blocks
- Progress spinners and bars
- Error formatting with suggestions

### InputHandler
- Multi-line input support
- Readline-style editing
- History navigation

## Commands

| Command | Description | Handler |
|---------|-------------|---------|
| `init` | Initialize project | `InitCommand` |
| `gen` | Generate code from spec | `GenCommand` |
| `chat` | Interactive chat mode | `ChatCommand` |
| `refactor` | Refactor existing code | `RefactorCommand` |
| `review` | Review code | `ReviewCommand` |
| `config` | Manage configuration | `ConfigCommand` |
| `help` | Display help | Built-in |
| `version` | Display version | Built-in |

## Data Models

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ricecoder")]
#[command(about = "Terminal-first, spec-driven coding assistant")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
    
    #[arg(short, long, global = true)]
    pub verbose: bool,
    
    #[arg(short, long, global = true)]
    pub quiet: bool,
    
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
    /// Initial message to send
    pub message: Option<String>,
    
    /// Provider to use
    #[arg(short, long)]
    pub provider: Option<String>,
    
    /// Model to use
    #[arg(short, long)]
    pub model: Option<String>,
}
```

## Multi-Call Binary Pattern

```rust
fn main() {
    let binary_name = std::env::args()
        .next()
        .and_then(|s| Path::new(&s).file_stem().map(|s| s.to_string_lossy().to_string()));
    
    match binary_name.as_deref() {
        Some("ricecoder-gen") => run_gen_command(),
        Some("ricecoder-chat") => run_chat_command(),
        Some("ricecoder-init") => run_init_command(),
        _ => run_main_cli(),
    }
}
```

## Output Styling

```rust
pub struct OutputStyle {
    pub success: Style,
    pub error: Style,
    pub warning: Style,
    pub info: Style,
    pub code: Style,
    pub prompt: Style,
}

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

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Command Routing Completeness
*For any* valid command string, the router SHALL either execute the appropriate handler or return a helpful error message.
**Validates: Requirements 1.1, 1.2**

### Property 2: Shell Completion Consistency
*For any* partial command input, shell completion SHALL return only valid completions that would result in executable commands.
**Validates: Requirements 1.4**

### Property 3: Output Formatting Idempotence
*For any* output content, formatting the same content twice SHALL produce identical results.
**Validates: Requirements 3.1**

---

## Error Handling

- All errors return `Result<T, CliError>`
- `CliError` includes context and suggestions
- User-friendly messages with technical details in verbose mode

## Testing Strategy

### Unit Tests
- Command parsing tests
- Output formatting tests
- Completion generation tests

### Property-Based Tests
- Command routing completeness
- Shell completion validity
- Output formatting consistency

### Integration Tests
- End-to-end command execution
- Interactive mode testing

---

## Dependencies

- `clap` - Command-line argument parsing
- `colored` or `owo-colors` - Terminal colors
- `indicatif` - Progress indicators
- `rustyline` - Readline support
- `syntect` - Syntax highlighting
