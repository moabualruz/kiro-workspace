# Interactive CLI Patterns

## Overview

Interactive CLIs provide a more engaging user experience through prompts, confirmations, and REPL-like interfaces. This guide covers interactive prompts with `dialoguer` and `inquire`, REPL interfaces with `rustyline`, and terminal UI patterns with `ratatui`.

## Key Concepts

- **Interactive Prompts**: Asking users for input
- **Confirmations**: Yes/no decisions
- **Selections**: Choosing from options
- **REPL**: Read-Eval-Print Loop
- **Terminal UI**: Full-screen interactive applications

## Interactive Prompts with `dialoguer`

The `dialoguer` crate provides simple interactive prompts:

```rust
use dialoguer::Input;

fn main() -> Result<()> {
    let name: String = Input::new()
        .with_prompt("What is your name?")
        .interact_text()?;
    
    println!("Hello, {}!", name);
    Ok(())
}
```

**Text Input with Validation**:

```rust
use dialoguer::Input;

fn main() -> Result<()> {
    let port: u16 = Input::new()
        .with_prompt("Enter port number")
        .with_initial_text("8080")
        .validate_with(|input: &String| {
            match input.parse::<u16>() {
                Ok(port) if port > 1024 => Ok(()),
                Ok(_) => Err("Port must be > 1024"),
                Err(_) => Err("Invalid port number"),
            }
        })
        .interact_text()?;
    
    println!("Using port: {}", port);
    Ok(())
}
```

**Confirmation Prompts**:

```rust
use dialoguer::Confirm;

fn main() -> Result<()> {
    let confirmed = Confirm::new()
        .with_prompt("Are you sure?")
        .default(false)
        .interact()?;
    
    if confirmed {
        println!("Proceeding...");
    } else {
        println!("Cancelled");
    }
    Ok(())
}
```

**Selection from Options**:

```rust
use dialoguer::Select;

fn main() -> Result<()> {
    let options = vec!["Option 1", "Option 2", "Option 3"];
    
    let selection = Select::new()
        .with_prompt("Choose an option")
        .items(&options)
        .default(0)
        .interact()?;
    
    println!("You selected: {}", options[selection]);
    Ok(())
}
```

**Multi-Select**:

```rust
use dialoguer::MultiSelect;

fn main() -> Result<()> {
    let options = vec!["Feature A", "Feature B", "Feature C"];
    
    let selections = MultiSelect::new()
        .with_prompt("Select features")
        .items(&options)
        .interact()?;
    
    println!("Selected: {:?}", selections.iter().map(|&i| options[i]).collect::<Vec<_>>());
    Ok(())
}
```

## Interactive Prompts with `inquire`

The `inquire` crate provides more modern prompts:

```rust
use inquire::Text;

fn main() -> Result<()> {
    let name = Text::new("What is your name?")
        .with_initial_value("John")
        .prompt()?;
    
    println!("Hello, {}!", name);
    Ok(())
}
```

**Select with Search**:

```rust
use inquire::Select;

fn main() -> Result<()> {
    let options = vec!["Option 1", "Option 2", "Option 3"];
    
    let selection = Select::new("Choose an option", options)
        .with_page_size(10)
        .prompt()?;
    
    println!("You selected: {}", selection);
    Ok(())
}
```

**Multi-Select**:

```rust
use inquire::MultiSelect;

fn main() -> Result<()> {
    let options = vec!["Feature A", "Feature B", "Feature C"];
    
    let selections = MultiSelect::new("Select features", options)
        .prompt()?;
    
    println!("Selected: {:?}", selections);
    Ok(())
}
```

**Confirmation**:

```rust
use inquire::Confirm;

fn main() -> Result<()> {
    let confirmed = Confirm::new("Are you sure?")
        .with_default(false)
        .prompt()?;
    
    if confirmed {
        println!("Proceeding...");
    } else {
        println!("Cancelled");
    }
    Ok(())
}
```

## REPL with `rustyline`

Build a Read-Eval-Print Loop:

```rust
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

fn main() -> rustyline::Result<()> {
    let mut rl = DefaultEditor::new()?;
    
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                rl.add_history_entry(line.as_str())?;
                
                // Process command
                match line.trim() {
                    "quit" | "exit" => break,
                    "help" => println!("Available commands: help, quit, exit"),
                    cmd => println!("Unknown command: {}", cmd),
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                break;
            }
            Err(ReadlineError::Eof) => {
                println!("^D");
                break;
            }
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        }
    }
    
    Ok(())
}
```

**REPL with Command Dispatch**:

```rust
use rustyline::DefaultEditor;

enum Command {
    Create { name: String },
    List,
    Delete { id: u32 },
    Quit,
}

fn parse_command(input: &str) -> Option<Command> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    
    match parts.get(0)? {
        &"create" => {
            let name = parts.get(1)?.to_string();
            Some(Command::Create { name })
        }
        &"list" => Some(Command::List),
        &"delete" => {
            let id = parts.get(1)?.parse().ok()?;
            Some(Command::Delete { id })
        }
        &"quit" => Some(Command::Quit),
        _ => None,
    }
}

fn execute_command(cmd: Command) {
    match cmd {
        Command::Create { name } => println!("Creating: {}", name),
        Command::List => println!("Listing items"),
        Command::Delete { id } => println!("Deleting item {}", id),
        Command::Quit => println!("Goodbye!"),
    }
}

fn main() -> rustyline::Result<()> {
    let mut rl = DefaultEditor::new()?;
    
    loop {
        match rl.readline(">> ") {
            Ok(line) => {
                rl.add_history_entry(line.as_str())?;
                
                if let Some(cmd) = parse_command(&line) {
                    if matches!(cmd, Command::Quit) {
                        execute_command(cmd);
                        break;
                    }
                    execute_command(cmd);
                } else {
                    println!("Unknown command. Type 'help' for available commands.");
                }
            }
            Err(_) => break,
        }
    }
    
    Ok(())
}
```

## Non-Interactive Mode

Support both interactive and non-interactive modes:

```rust
use clap::Parser;
use dialoguer::Confirm;

#[derive(Parser)]
struct Args {
    /// Non-interactive mode (use defaults)
    #[arg(short, long)]
    non_interactive: bool,
    
    /// Default answer for confirmations
    #[arg(short, long)]
    yes: bool,
}

fn confirm_action(message: &str, args: &Args) -> Result<bool> {
    if args.non_interactive || args.yes {
        Ok(true)
    } else {
        Ok(Confirm::new()
            .with_prompt(message)
            .default(false)
            .interact()?)
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    
    if confirm_action("Proceed with operation?", &args)? {
        println!("Proceeding...");
    } else {
        println!("Cancelled");
    }
    
    Ok(())
}
```

## Terminal UI with `ratatui`

Build full-screen interactive applications:

```rust
use ratatui::{
    backend::CrosstermBackend,
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io;

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    
    terminal.draw(|f| {
        let block = Block::default()
            .title("My App")
            .borders(Borders::ALL);
        
        let paragraph = Paragraph::new("Hello, World!")
            .block(block);
        
        f.render_widget(paragraph, f.size());
    })?;
    
    Ok(())
}
```

## Event Handling

Handle user input in interactive applications:

```rust
use crossterm::event::{self, Event, KeyCode};
use std::time::Duration;

fn main() -> io::Result<()> {
    loop {
        if crossterm::event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('c') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => break,
                    KeyCode::Enter => println!("Enter pressed"),
                    _ => {}
                }
            }
        }
    }
    
    Ok(())
}
```

## Common Pitfalls

### ❌ No Non-Interactive Mode

```rust
// Wrong: Can't be used in scripts
let name = Input::new()
    .with_prompt("Name")
    .interact_text()?;
```

### ✅ Support Non-Interactive Mode

```rust
// Right: Check for non-interactive flag
if args.non_interactive {
    let name = "default".to_string();
} else {
    let name = Input::new()
        .with_prompt("Name")
        .interact_text()?;
}
```

### ❌ No Defaults

```rust
// Wrong: User must always answer
let confirmed = Confirm::new()
    .with_prompt("Continue?")
    .interact()?;
```

### ✅ Provide Defaults

```rust
// Right: Sensible defaults
let confirmed = Confirm::new()
    .with_prompt("Continue?")
    .default(true)
    .interact()?;
```

### ❌ No Validation

```rust
// Wrong: Accept any input
let port: String = Input::new()
    .with_prompt("Port")
    .interact_text()?;
```

### ✅ Validate Input

```rust
// Right: Validate before accepting
let port: u16 = Input::new()
    .with_prompt("Port")
    .validate_with(|input: &String| {
        input.parse::<u16>()
            .map(|_| ())
            .map_err(|_| "Invalid port number")
    })
    .interact_text()?;
```

## Related Topics

- [CLI Design](./cli-design.md) - Architecture patterns
- [CLI Argument Parsing](./cli-argument-parsing.md) - Clap v4 patterns
- [CLI Output Formatting](./cli-output-formatting.md) - Colors and formatting
- [CLI Error Messages](./cli-error-messages.md) - User-friendly errors
- [CLI Configuration](./cli-configuration.md) - Configuration management

