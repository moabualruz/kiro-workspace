# CLI Output Formatting

## Overview

Effective output formatting is crucial for CLI usability. This guide covers colored output, structured formats (JSON, YAML), progress indicators, and tables. The key principle is to provide human-readable output by default while supporting machine-readable formats for scripting.

## Key Concepts

- **Colored Output**: Using ANSI colors for visual hierarchy
- **Structured Formats**: JSON, YAML, CSV for machine parsing
- **Progress Indicators**: Showing long-running operations
- **Tables**: Formatting tabular data
- **Terminal Capabilities**: Respecting terminal features

## Colored Output with `colored`

The `colored` crate provides simple ANSI color support:

```rust
use colored::*;

fn main() {
    println!("{}", "Success!".green());
    println!("{}", "Warning!".yellow());
    println!("{}", "Error!".red());
    println!("{}", "Info".blue());
    
    // Styles
    println!("{}", "Bold".bold());
    println!("{}", "Underlined".underline());
    println!("{}", "Dimmed".dimmed());
    
    // Combinations
    println!("{}", "Important".red().bold());
    println!("{}", "Subtle".dimmed().italic());
}
```

**Best Practices**:
- Use colors for emphasis, not information
- Respect `NO_COLOR` environment variable
- Test in light and dark terminals
- Provide fallback for non-color terminals

**Respecting NO_COLOR**:

```rust
use colored::*;

fn format_status(status: &str, success: bool) -> String {
    if std::env::var("NO_COLOR").is_ok() {
        status.to_string()
    } else if success {
        status.green().to_string()
    } else {
        status.red().to_string()
    }
}

fn main() {
    println!("{}", format_status("OK", true));
    println!("{}", format_status("FAILED", false));
}
```

## Structured Output Formats

### JSON Output

Use `serde_json` for JSON output:

```rust
use serde::{Serialize, Deserialize};
use serde_json::json;

#[derive(Serialize, Deserialize)]
struct Resource {
    id: u32,
    name: String,
    created_at: String,
}

fn main() {
    let resource = Resource {
        id: 1,
        name: "Example".to_string(),
        created_at: "2024-01-01".to_string(),
    };
    
    // Pretty print
    let json = serde_json::to_string_pretty(&resource).unwrap();
    println!("{}", json);
    
    // Compact
    let json = serde_json::to_string(&resource).unwrap();
    println!("{}", json);
}
```

**Output**:
```json
{
  "id": 1,
  "name": "Example",
  "created_at": "2024-01-01"
}
```

### YAML Output

Use `serde_yaml` for YAML output:

```rust
use serde_yaml;

fn main() {
    let resource = Resource {
        id: 1,
        name: "Example".to_string(),
        created_at: "2024-01-01".to_string(),
    };
    
    let yaml = serde_yaml::to_string(&resource).unwrap();
    println!("{}", yaml);
}
```

**Output**:
```yaml
id: 1
name: Example
created_at: 2024-01-01
```

### Format Selection

Support multiple output formats:

```rust
use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
enum OutputFormat {
    Human,
    Json,
    Yaml,
}

#[derive(Parser)]
struct Args {
    #[arg(short, long, value_enum, default_value = "human")]
    format: OutputFormat,
}

fn print_resource(resource: &Resource, format: OutputFormat) {
    match format {
        OutputFormat::Human => {
            println!("ID: {}", resource.id);
            println!("Name: {}", resource.name);
            println!("Created: {}", resource.created_at);
        }
        OutputFormat::Json => {
            let json = serde_json::to_string_pretty(resource).unwrap();
            println!("{}", json);
        }
        OutputFormat::Yaml => {
            let yaml = serde_yaml::to_string(resource).unwrap();
            println!("{}", yaml);
        }
    }
}

fn main() {
    let args = Args::parse();
    let resource = Resource {
        id: 1,
        name: "Example".to_string(),
        created_at: "2024-01-01".to_string(),
    };
    
    print_resource(&resource, args.format);
}
```

## Progress Indicators with `indicatif`

Show progress for long-running operations:

```rust
use indicatif::{ProgressBar, ProgressStyle};
use std::thread;
use std::time::Duration;

fn main() {
    // Simple progress bar
    let pb = ProgressBar::new(100);
    for i in 0..100 {
        pb.inc(1);
        thread::sleep(Duration::from_millis(10));
    }
    pb.finish_with_message("Done!");
    
    // Custom style
    let pb = ProgressBar::new(100);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .progress_chars("#>-")
    );
    
    for i in 0..100 {
        pb.inc(1);
        thread::sleep(Duration::from_millis(10));
    }
    pb.finish();
}
```

**Spinner for Indeterminate Progress**:

```rust
use indicatif::ProgressBar;
use std::thread;
use std::time::Duration;

fn main() {
    let pb = ProgressBar::new_spinner();
    pb.set_message("Processing...");
    
    for _ in 0..50 {
        pb.tick();
        thread::sleep(Duration::from_millis(100));
    }
    
    pb.finish_with_message("Complete!");
}
```

**Multi-Progress**:

```rust
use indicatif::{MultiProgress, ProgressBar};

fn main() {
    let m = MultiProgress::new();
    
    let pb1 = m.add(ProgressBar::new(100));
    let pb2 = m.add(ProgressBar::new(100));
    
    for i in 0..100 {
        pb1.inc(1);
        pb2.inc(1);
    }
}
```

## Tables with `tabled`

Format data as tables:

```rust
use tabled::{Table, Tabled};

#[derive(Tabled)]
struct Resource {
    id: u32,
    name: String,
    status: String,
}

fn main() {
    let resources = vec![
        Resource {
            id: 1,
            name: "Resource 1".to_string(),
            status: "Active".to_string(),
        },
        Resource {
            id: 2,
            name: "Resource 2".to_string(),
            status: "Inactive".to_string(),
        },
    ];
    
    let table = Table::new(resources).to_string();
    println!("{}", table);
}
```

**Output**:
```
+----+------------+----------+
| id | name       | status   |
+----+------------+----------+
| 1  | Resource 1 | Active   |
+----+------------+----------+
| 2  | Resource 2 | Inactive |
+----+------------+----------+
```

## Pretty Printing

Use `pretty_assertions` for readable output:

```rust
fn print_comparison(expected: &str, actual: &str) {
    if expected != actual {
        println!("Expected:");
        println!("{}", expected);
        println!("\nActual:");
        println!("{}", actual);
    }
}
```

## Terminal Capabilities

Detect and respect terminal features:

```rust
use atty::is;
use atty::Stream;

fn main() {
    if is(Stream::Stdout) {
        // Terminal supports colors
        println!("{}", "Colored output".green());
    } else {
        // Piped or redirected
        println!("Colored output");
    }
}
```

## Output Buffering

For performance with large outputs:

```rust
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    
    for i in 0..10000 {
        writeln!(handle, "Line {}", i)?;
    }
    
    Ok(())
}
```

## Common Pitfalls

### ❌ Hardcoding Colors

```rust
// Wrong: No way to disable colors
println!("{}", "Error".red());
```

### ✅ Respect NO_COLOR

```rust
// Right: Check environment variable
fn colored_output(text: &str, color: fn(&str) -> colored::ColoredString) -> String {
    if std::env::var("NO_COLOR").is_ok() {
        text.to_string()
    } else {
        color(text).to_string()
    }
}
```

### ❌ Mixing Formats

```rust
// Wrong: No way to choose format
println!("ID: {}", resource.id);
println!("Name: {}", resource.name);
```

### ✅ Support Multiple Formats

```rust
// Right: Support --format flag
match args.format {
    OutputFormat::Human => print_human(&resource),
    OutputFormat::Json => print_json(&resource),
    OutputFormat::Yaml => print_yaml(&resource),
}
```

## Related Topics

- [CLI Design](./cli-design.md) - Architecture patterns
- [CLI Argument Parsing](./cli-argument-parsing.md) - Clap v4 patterns
- [CLI Error Messages](./cli-error-messages.md) - User-friendly errors
- [CLI Interactive](./cli-interactive.md) - Interactive prompts
- [CLI Configuration](./cli-configuration.md) - Configuration management

