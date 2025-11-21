# Rust CLI Tool Demo

A comprehensive demonstration of building full-featured CLI applications in Rust.

## Features

### 1. Argument Parsing with Clap v4

Using derive macros for clean, type-safe argument parsing:

```rust
#[derive(Parser)]
struct Cli {
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}
```

### 2. Subcommands

Hierarchical command structure:

```bash
cli-demo process <FILE> --operation uppercase
cli-demo analyze <DATA> --analysis-type stats
cli-demo config show
```

### 3. Output Formatting

Multiple output formats:

```bash
cli-demo --format text analyze "hello world"
cli-demo --format json analyze "hello world"
```

### 4. Error Handling

Comprehensive error handling with thiserror:

```rust
#[derive(Error, Debug)]
pub enum CliError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
}
```

## Running the Demo

```bash
# Build the CLI
cargo build --release

# Run with help
cargo run -- --help

# Process a file
echo "hello world" > test.txt
cargo run -- process test.txt --operation uppercase

# Analyze data
cargo run -- analyze "hello world" --analysis-type stats

# Show configuration
cargo run -- config show

# Use JSON output
cargo run -- --format json analyze "test data"

# Verbose mode
cargo run -- --verbose analyze "test"
```

## Key Concepts

### Clap v4 Derive Macros

Clean, declarative argument parsing:

```rust
#[derive(Parser)]
#[command(name = "cli-demo")]
#[command(about = "A demonstration of Rust CLI best practices")]
struct Cli {
    #[arg(short, long)]
    verbose: bool,
}
```

### Global Arguments

Arguments available to all subcommands:

```rust
#[arg(short, long, global = true)]
verbose: bool,
```

### Subcommand Handling

Pattern matching on subcommands:

```rust
match cli.command {
    Commands::Process { input, output, operation } => {
        handle_process(&input, output, &operation)?;
    }
    Commands::Analyze { data, analysis_type } => {
        handle_analyze(&data, &analysis_type)?;
    }
}
```

### Error Propagation

Using `?` operator for clean error handling:

```rust
fn main() -> Result<(), CliError> {
    let content = fs::read_to_string(input)?;
    // ...
    Ok(())
}
```

## Performance Considerations

### Startup Time

- Clap parsing: Minimal overhead
- Lazy initialization: Load only what's needed
- Binary size: ~5-10MB for typical CLI

### Memory Usage

- Argument parsing: Minimal memory
- File processing: Streaming for large files
- Output formatting: Efficient serialization

## Best Practices Demonstrated

### 1. Help Text

Automatic help generation:

```bash
cargo run -- --help
cargo run -- process --help
```

### 2. Error Messages

User-friendly error messages:

```
error: the following required arguments were not provided:
  <FILE>

USAGE:
    cli-demo process <FILE>
```

### 3. Exit Codes

Proper exit codes for scripting:

```bash
cargo run -- process nonexistent.txt
echo $?  # Non-zero exit code
```

### 4. Verbose Mode

Optional detailed output:

```bash
cargo run -- --verbose process test.txt
```

## Testing

The project includes tests:

```bash
cargo test
```

Tests verify:
- Argument parsing works
- Output formatting works
- Error handling works

## Further Reading

- [Clap Documentation](https://docs.rs/clap/)
- [Rust CLI Best Practices](https://rust-cli.github.io/book/)
- [Building CLI Tools in Rust](https://www.rust-lang.org/what/wg-cli/)

## License

MIT
