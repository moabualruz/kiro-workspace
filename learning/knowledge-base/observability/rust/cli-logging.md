# CLI-Specific Logging Patterns

## Overview

Command-line applications have unique logging requirements. This guide covers patterns for user-friendly output, progress tracking, error reporting, and verbosity control specific to CLI tools.

## Key Concepts

- **User Output**: Messages for end users
- **Verbosity Levels**: Control output detail
- **Progress Indication**: Show operation progress
- **Error Reporting**: Clear error messages
- **Structured Output**: Machine-readable formats

## Basic CLI Logging

### User-Facing Output

Separate internal logging from user output:

```rust
use tracing::info;

fn main() {
    // Initialize logging (goes to stderr)
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    // User output (goes to stdout)
    println!("Processing file...");

    info!("Internal logging message");

    println!("Done!");
}
```

### Verbosity Control

Implement verbosity flags:

```rust
use clap::Parser;
use tracing_subscriber::filter::EnvFilter;

#[derive(Parser)]
struct Args {
    /// Increase verbosity (-v, -vv, -vvv)
    #[arg(short, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Quiet mode (no output)
    #[arg(short)]
    quiet: bool,
}

fn setup_logging(args: &Args) {
    let level = match (args.quiet, args.verbose) {
        (true, _) => "off",
        (false, 0) => "info",
        (false, 1) => "debug",
        (false, _) => "trace",
    };

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(level));

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_writer(std::io::stderr)
        .init();
}
```

## Progress Indication

### Using Indicatif

Add progress bars:

```toml
[dependencies]
indicatif = { workspace = true }
```

### Progress Bar

Show progress:

```rust
use indicatif::ProgressBar;

fn process_files(files: Vec<String>) {
    let pb = ProgressBar::new(files.len() as u64);

    for file in files {
        // Process file
        pb.inc(1);
    }

    pb.finish_with_message("Done!");
}
```

### Spinner

Show activity:

```rust
use indicatif::ProgressBar;

async fn long_operation() {
    let spinner = ProgressBar::new_spinner();
    spinner.set_message("Processing...");

    // Long operation
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

    spinner.finish_with_message("Complete!");
}
```

### Multi-Progress

Track multiple operations:

```rust
use indicatif::{MultiProgress, ProgressBar};

fn parallel_processing() {
    let m = MultiProgress::new();

    for i in 0..3 {
        let pb = m.add(ProgressBar::new(100));
        pb.set_message(format!("Task {}", i));

        for _ in 0..100 {
            pb.inc(1);
        }
    }
}
```

## Error Reporting

### User-Friendly Errors

Provide clear error messages:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct CliError {
    message: String,
    suggestion: Option<String>,
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Error: {}", self.message)?;
        if let Some(suggestion) = &self.suggestion {
            write!(f, "\nTry: {}", suggestion)?;
        }
        Ok(())
    }
}

impl Error for CliError {}

fn main() {
    match run() {
        Ok(_) => {},
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), CliError> {
    Err(CliError {
        message: "File not found".to_string(),
        suggestion: Some("Check the file path".to_string()),
    })
}
```

### Exit Codes

Use appropriate exit codes:

```rust
fn main() {
    match run() {
        Ok(_) => std::process::exit(0),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
```

## Structured Output

### JSON Output

Support JSON output:

```rust
use serde::Serialize;
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    json: bool,
}

#[derive(Serialize)]
struct Result {
    status: String,
    data: String,
}

fn main() {
    let args = Args::parse();

    let result = Result {
        status: "success".to_string(),
        data: "processed".to_string(),
    };

    if args.json {
        println!("{}", serde_json::to_string(&result).unwrap());
    } else {
        println!("Status: {}", result.status);
        println!("Data: {}", result.data);
    }
}
```

### YAML Output

Support YAML output:

```rust
use serde::Serialize;

#[derive(Serialize)]
struct Result {
    status: String,
    data: String,
}

fn main() {
    let result = Result {
        status: "success".to_string(),
        data: "processed".to_string(),
    };

    println!("{}", serde_yaml::to_string(&result).unwrap());
}
```

## Colored Output

### Using Colored Crate

Add colors:

```toml
[dependencies]
colored = "2.1"
```

### Colored Messages

Use colors for emphasis:

```rust
use colored::*;

fn main() {
    println!("{}", "Success!".green());
    println!("{}", "Warning!".yellow());
    println!("{}", "Error!".red());
}
```

### Status Indicators

Use colors for status:

```rust
use colored::*;

fn print_status(status: &str, message: &str) {
    match status {
        "success" => println!("{} {}", "✓".green(), message),
        "warning" => println!("{} {}", "⚠".yellow(), message),
        "error" => println!("{} {}", "✗".red(), message),
        _ => println!("{} {}", "•", message),
    }
}
```

## Logging Patterns

### Request Logging

Log CLI operations:

```rust
use tracing::info;

async fn process_file(path: &str) {
    info!(file = path, "Starting file processing");

    // Process file

    info!(file = path, "File processing completed");
}
```

### Error Logging

Log errors with context:

```rust
use tracing::error;

fn risky_operation() -> Result<(), Box<dyn std::error::Error>> {
    match operation() {
        Ok(result) => Ok(result),
        Err(err) => {
            error!(
                error = %err,
                operation = "risky_operation",
                "Operation failed"
            );
            Err(err)
        }
    }
}
```

### Performance Logging

Track operation timing:

```rust
use tracing::info;
use std::time::Instant;

fn process_data(data: &[u8]) {
    let start = Instant::now();

    // Process data

    let elapsed = start.elapsed();
    info!(
        size_bytes = data.len(),
        duration_ms = elapsed.as_millis(),
        "Data processing completed"
    );
}
```

## Best Practices

### Output Separation

Keep output streams separate:

```rust
// ✅ Correct - logging to stderr
tracing_subscriber::fmt()
    .with_writer(std::io::stderr)
    .init();

// ✅ Correct - results to stdout
println!("Result: {}", result);

// ❌ Wrong - mixing streams
eprintln!("Result: {}", result);
```

### User Experience

Provide clear feedback:

```rust
// ✅ Good - clear progress
println!("Processing file...");
// ... work ...
println!("Done!");

// ❌ Bad - no feedback
// ... work ...
println!("Done!");
```

### Error Messages

Make errors actionable:

```rust
// ✅ Good - actionable
eprintln!("Error: File not found at {}", path);
eprintln!("Try: Check the file path and try again");

// ❌ Bad - vague
eprintln!("Error: Failed");
```

## Common Patterns

### Quiet Mode

Support quiet operation:

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short)]
    quiet: bool,
}

fn main() {
    let args = Args::parse();

    if !args.quiet {
        println!("Starting operation...");
    }

    // Operation

    if !args.quiet {
        println!("Complete!");
    }
}
```

### Dry Run

Support dry-run mode:

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    dry_run: bool,
}

fn main() {
    let args = Args::parse();

    if args.dry_run {
        println!("Dry run mode - no changes will be made");
    }

    // Operation
}
```

### Confirmation Prompts

Ask for confirmation:

```rust
use std::io::{self, Write};

fn confirm(message: &str) -> bool {
    print!("{} (y/n): ", message);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_lowercase() == "y"
}
```

## Troubleshooting

### Output Not Appearing

Ensure output is flushed:

```rust
use std::io::Write;

println!("Message");
std::io::stdout().flush().unwrap();
```

### Progress Bar Issues

Ensure terminal support:

```rust
use indicatif::ProgressBar;

fn main() {
    if atty::is(atty::Stream::Stdout) {
        // Terminal - show progress bar
        let pb = ProgressBar::new(100);
        // ...
    } else {
        // Not a terminal - skip progress bar
    }
}
```

## Related Topics

- **[Structured Logging](./structured-logging.md)** - Logging framework
- **[Observability Setup](./observability-setup.md)** - Complete setup
- **[CLI Design](../../best-practices/rust/cli-design.md)** - CLI design patterns

## Resources

- [Indicatif Documentation](https://docs.rs/indicatif)
- [Colored Documentation](https://docs.rs/colored)
- [Clap Documentation](https://docs.rs/clap)

