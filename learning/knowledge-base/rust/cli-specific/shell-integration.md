# Shell Integration

## Overview

Shell integration includes shell completion generation and other shell-specific features for CLI applications.

## Key Concepts

- **Shell Completion**: Auto-completion for commands and arguments
- **Completion Generators**: Tools for generating completions
- **Shell Scripts**: Integration with shell scripts
- **Exit Codes**: Proper exit code handling

## Shell Completion

### Generating Completions

```rust
use clap::{Parser, Subcommand};
use clap_complete::{generate, Generator, Shell};
use std::io;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Generate {
        #[arg(value_enum)]
        shell: Shell,
    },
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Generate { shell } => {
            generate(shell, &mut Cli::command(), "myapp", &mut io::stdout());
        }
    }
}
```

### Using Completions

```bash
# Generate completions
myapp generate bash > ~/.bash_completion.d/myapp

# Generate for zsh
myapp generate zsh > ~/.zsh/completions/_myapp

# Generate for fish
myapp generate fish > ~/.config/fish/completions/myapp.fish
```

## Exit Codes

### Proper Exit Codes

```rust
fn main() {
    match run() {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Application logic
    Ok(())
}
```

## Best Practices

1. **Generate completions** - Make it easy for users
2. **Use proper exit codes** - 0 for success, non-zero for errors
3. **Support common shells** - bash, zsh, fish
4. **Document shell integration** - Explain how to install completions
5. **Test completions** - Ensure they work correctly

## Related Topics

- [CLI Architecture](./cli-architecture.md) - Overall CLI design
- [Command Dispatch](./command-dispatch.md) - Routing commands
- [Configuration Management](./configuration-management.md) - Managing config
