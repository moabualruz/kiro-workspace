# CLI Error Messages and Exit Codes

## Overview

Error handling in CLIs is critical for user experience. This guide covers writing user-friendly error messages, using appropriate exit codes, providing error context, and suggesting solutions. Good error messages help users understand what went wrong and how to fix it.

## Key Concepts

- **User-Friendly Messages**: Clear, actionable error descriptions
- **Exit Codes**: Standard codes for different error types
- **Error Context**: Information about what was being done
- **Error Chains**: Showing the root cause
- **Suggestions**: Helping users fix the problem

## Exit Codes

Standard exit codes for CLIs:

```rust
fn main() {
    match run() {
        Ok(_) => std::process::exit(0),           // Success
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);                 // General error
        }
    }
}

fn run() -> Result<()> {
    // Implementation
    Ok(())
}
```

**Standard Exit Codes**:
- `0` - Success
- `1` - General error
- `2` - Misuse of command (invalid arguments)
- `64` - Input data error
- `65` - Data format error
- `66` - Cannot open input
- `67` - Addressee unknown
- `68` - Host name unknown
- `69` - Service unavailable
- `70` - Internal software error
- `71` - System error
- `72` - Critical OS file missing
- `73` - Can't create output file
- `74` - Input/output error
- `75` - Temporary failure
- `76` - Protocol error
- `77` - Permission denied
- `78` - Configuration error

**Using Custom Exit Codes**:

```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {}", e);
            ExitCode::from(1)
        }
    }
}
```

## User-Friendly Error Messages

Write clear, actionable error messages:

```rust
use anyhow::{Context, Result};

fn create_resource(name: &str) -> Result<()> {
    // ❌ Bad: Technical and unclear
    // Err(anyhow::anyhow!("Invalid input"))
    
    // ✅ Good: Clear and actionable
    if name.is_empty() {
        anyhow::bail!("Resource name cannot be empty. Please provide a name with --name");
    }
    
    if name.len() > 100 {
        anyhow::bail!("Resource name is too long (max 100 characters). Provided: {}", name.len());
    }
    
    if !name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
        anyhow::bail!("Resource name can only contain letters, numbers, hyphens, and underscores");
    }
    
    Ok(())
}
```

**Error Message Guidelines**:
- Be specific about what went wrong
- Explain what was expected
- Suggest how to fix it
- Use simple language
- Avoid technical jargon

## Error Context

Add context to errors:

```rust
use anyhow::{Context, Result};
use std::fs;

fn load_config(path: &str) -> Result<String> {
    fs::read_to_string(path)
        .context(format!("Failed to read configuration file: {}", path))?
        .parse()
        .context("Configuration file is not valid TOML")?
}

fn main() {
    match load_config("config.toml") {
        Ok(config) => println!("Loaded config"),
        Err(e) => {
            eprintln!("Error: {}", e);
            
            // Print error chain
            let mut source = e.source();
            while let Some(err) = source {
                eprintln!("Caused by: {}", err);
                source = err.source();
            }
        }
    }
}
```

**Output**:
```
Error: Failed to read configuration file: config.toml
Caused by: No such file or directory (os error 2)
```

## Error Chains

Show the full error chain for debugging:

```rust
use std::error::Error;

fn print_error_chain(e: &dyn Error) {
    eprintln!("Error: {}", e);
    
    let mut source = e.source();
    let mut depth = 1;
    
    while let Some(err) = source {
        eprintln!("{}Caused by: {}", "  ".repeat(depth), err);
        source = err.source();
        depth += 1;
    }
}

fn main() {
    if let Err(e) = run() {
        print_error_chain(e.as_ref());
        std::process::exit(1);
    }
}
```

## Custom Error Types

Define custom errors with context:

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("File not found: {path}")]
    FileNotFound { path: String },
    
    #[error("Invalid input: {message}. Expected: {expected}")]
    InvalidInput { message: String, expected: String },
    
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

fn main() -> Result<(), AppError> {
    // Usage
    Err(AppError::FileNotFound {
        path: "config.toml".to_string(),
    })
}
```

## Suggesting Solutions

Help users fix problems:

```rust
use anyhow::{bail, Result};

fn validate_port(port: u16) -> Result<()> {
    if port < 1024 {
        bail!(
            "Port {} is reserved. Please use a port >= 1024.\n\
             Tip: On Linux, you may need to run with sudo to use ports < 1024",
            port
        );
    }
    Ok(())
}

fn validate_file_path(path: &str) -> Result<()> {
    if !std::path::Path::new(path).exists() {
        bail!(
            "File not found: {}\n\
             Tip: Check the file path and try again.\n\
             Tip: Use --help to see available options",
            path
        );
    }
    Ok(())
}
```

## Verbose Error Output

Provide verbose mode for debugging:

```rust
use clap::Parser;
use anyhow::Result;

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    
    match run() {
        Ok(_) => Ok(()),
        Err(e) => {
            if args.verbose {
                // Print full error chain with backtrace
                eprintln!("Error: {}", e);
                let mut source = e.source();
                while let Some(err) = source {
                    eprintln!("Caused by: {}", err);
                    source = err.source();
                }
                
                // Print backtrace if available
                if let Some(backtrace) = e.backtrace() {
                    eprintln!("\nBacktrace:\n{}", backtrace);
                }
            } else {
                eprintln!("Error: {}", e);
                eprintln!("Use --verbose for more details");
            }
            Err(e)
        }
    }
}

fn run() -> Result<()> {
    // Implementation
    Ok(())
}
```

## Structured Error Output

For machine parsing:

```rust
use serde::Serialize;
use serde_json::json;

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    code: u32,
    details: Option<String>,
}

fn print_error_json(message: &str, code: u32, details: Option<&str>) {
    let error = ErrorResponse {
        error: message.to_string(),
        code,
        details: details.map(|s| s.to_string()),
    };
    
    if let Ok(json) = serde_json::to_string(&error) {
        eprintln!("{}", json);
    }
}

fn main() {
    print_error_json("File not found", 64, Some("config.toml"));
}
```

**Output**:
```json
{"error":"File not found","code":64,"details":"config.toml"}
```

## Common Pitfalls

### ❌ Vague Error Messages

```rust
// Wrong: User doesn't know what went wrong
anyhow::bail!("Error");
anyhow::bail!("Invalid input");
anyhow::bail!("Failed");
```

### ✅ Specific Error Messages

```rust
// Right: Clear and actionable
anyhow::bail!("Configuration file not found at: {}. Create it with: myapp init", path);
anyhow::bail!("Port {} is already in use. Try a different port or kill the process using it", port);
anyhow::bail!("Database connection failed: {}. Check your connection string", error);
```

### ❌ Panicking in Production

```rust
// Wrong: Crashes with unhelpful message
let config = load_config().expect("Failed to load config");
```

### ✅ Proper Error Handling

```rust
// Right: Graceful error handling
let config = load_config()
    .context("Failed to load configuration")?;
```

### ❌ Ignoring Errors

```rust
// Wrong: Silent failures
let _ = save_file(data);
```

### ✅ Handle Errors Explicitly

```rust
// Right: Explicit error handling
save_file(data)
    .context("Failed to save file")?;
```

## Related Topics

- [CLI Design](./cli-design.md) - Architecture patterns
- [CLI Argument Parsing](./cli-argument-parsing.md) - Clap v4 patterns
- [CLI Output Formatting](./cli-output-formatting.md) - Colors and formatting
- [CLI Interactive](./cli-interactive.md) - Interactive prompts
- [CLI Configuration](./cli-configuration.md) - Configuration management
- [Error Handling](./error-handling.md) - General error patterns

