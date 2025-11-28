# CLI Security and Command Injection Prevention Guide

## Overview

CLI (Command-Line Interface) security is critical for preventing command injection attacks, where attackers attempt to execute arbitrary system commands through user-provided arguments. This guide explains secure argument parsing with `clap`, safe command execution patterns, and provides practical examples and best practices.

## Core Principle: Never Concatenate User Input into Commands

The foundation of CLI security is a simple rule: **Never concatenate user input into shell commands**. Always pass arguments as separate parameters to prevent shell interpretation.

### Why String Concatenation is Dangerous

**Without Argument Arrays (DANGEROUS)**:
```rust
// INCORRECT: String concatenation with shell
let user_input = "file.txt; rm -rf /";
let command = format!("grep 'error' {}", user_input);
let output = Command::new("sh")
    .arg("-c")
    .arg(&command)
    .output()?;

// Executed command: grep 'error' file.txt; rm -rf /
// Result: Executes two commands - grep and rm (SECURITY BREACH)
```

**With Argument Arrays (SAFE)**:
```rust
// CORRECT: Use argument arrays
let user_input = "file.txt; rm -rf /";
let output = Command::new("grep")
    .arg("error")
    .arg(user_input)
    .output()?;

// Executed command: grep error "file.txt; rm -rf /"
// Result: Searches for "error" in file named "file.txt; rm -rf /" (not found)
// The semicolon is treated as a literal character, not a command separator
```

## Secure Argument Parsing with Clap

The `clap` crate provides a robust framework for parsing CLI arguments with built-in validation:

### Basic Argument Validation

```rust
use clap::{Command, Arg};

fn build_secure_parser() -> Command {
    Command::new("myapp")
        .version("1.0")
        .author("Security Team")
        .about("Secure CLI application")
        .arg(
            Arg::new("project")
                .short('p')
                .long("project")
                .value_name("NAME")
                .help("Project name (alphanumeric, hyphens, underscores only)")
                .required(true)
                .value_parser(clap::builder::RegexValueParser::new(
                    r"^[a-zA-Z0-9_-]+$"
                )?)
        )
        .arg(
            Arg::new("count")
                .short('c')
                .long("count")
                .value_name("NUMBER")
                .help("Number of items (1-1000)")
                .value_parser(clap::value_parser!(u32).range(1..=1000))
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("PATH")
                .help("Output file path")
                .value_parser(clap::builder::PathBufValueParser::new())
        )
}

// Usage
let app = build_secure_parser();
let matches = app.get_matches();

if let Some(project) = matches.get_one::<String>("project") {
    println!("Project: {}", project);
    // project is guaranteed to match the regex pattern
}

if let Some(count) = matches.get_one::<u32>("count") {
    println!("Count: {}", count);
    // count is guaranteed to be between 1 and 1000
}
```

### Custom Value Validators

```rust
use clap::{Command, Arg, builder::TypedValueParser};

fn validate_email(s: &str) -> Result<String, String> {
    if s.contains('@') && s.contains('.') {
        Ok(s.to_string())
    } else {
        Err("Invalid email format".to_string())
    }
}

fn build_parser_with_custom_validator() -> Command {
    Command::new("myapp")
        .arg(
            Arg::new("email")
                .long("email")
                .value_name("EMAIL")
                .value_parser(validate_email)
                .required(true)
        )
}
```

### Enum-Based Arguments

```rust
use clap::{Command, Arg, ValueEnum};

#[derive(ValueEnum, Clone)]
enum OutputFormat {
    Json,
    Yaml,
    Xml,
}

fn build_parser_with_enum() -> Command {
    Command::new("myapp")
        .arg(
            Arg::new("format")
                .long("format")
                .value_name("FORMAT")
                .value_parser(clap::builder::EnumValueParser::<OutputFormat>::new())
                .default_value("json")
        )
}

// Usage
let app = build_parser_with_enum();
let matches = app.get_matches();

if let Some(format) = matches.get_one::<OutputFormat>("format") {
    match format {
        OutputFormat::Json => println!("JSON format"),
        OutputFormat::Yaml => println!("YAML format"),
        OutputFormat::Xml => println!("XML format"),
    }
}
```

## Safe Command Execution

### Using `std::process::Command`

The `std::process::Command` API is designed for safe command execution:

```rust
use std::process::Command;

fn execute_command_safely(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err(format!(
            "Command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    
    Ok(String::from_utf8(output.stdout)?)
}

// Usage
let result = execute_command_safely("grep", &["error", "app.log"])?;
println!("{}", result);
```

### Never Use Shell Invocation with User Input

```rust
// INCORRECT: Shell invocation with user input
let user_pattern = "error; rm -rf /";
let command = format!("grep '{}' app.log", user_pattern);
let output = Command::new("sh")
    .arg("-c")
    .arg(&command)
    .output()?;
// This is vulnerable to command injection

// CORRECT: Use argument arrays
let user_pattern = "error; rm -rf /";
let output = Command::new("grep")
    .arg(user_pattern)
    .arg("app.log")
    .output()?;
// The semicolon is treated as a literal character
```

### Handling Command Output

```rust
use std::process::Command;

fn run_command_with_output(program: &str, args: &[&str]) -> Result<()> {
    let mut child = Command::new(program)
        .args(args)
        .spawn()?;
    
    let status = child.wait()?;
    
    if status.success() {
        println!("Command succeeded");
    } else {
        eprintln!("Command failed with status: {}", status);
    }
    
    Ok(())
}

// Usage
run_command_with_output("ls", &["-la", "/tmp"])?;
```

### Capturing and Processing Output

```rust
use std::process::Command;

fn run_command_and_process(program: &str, args: &[&str]) -> Result<Vec<String>> {
    let output = Command::new(program)
        .args(args)
        .output()?;
    
    if !output.status.success() {
        return Err("Command failed".into());
    }
    
    let stdout = String::from_utf8(output.stdout)?;
    let lines: Vec<String> = stdout
        .lines()
        .map(|s| s.to_string())
        .collect();
    
    Ok(lines)
}

// Usage
let lines = run_command_and_process("grep", &["error", "app.log"])?;
for line in lines {
    println!("{}", line);
}
```

## Shell Metacharacter Detection

Shell metacharacters are special characters that have meaning in shell commands. Detecting them helps identify potential injection attempts:

### Common Shell Metacharacters

| Character | Meaning | Example |
|-----------|---------|---------|
| `;` | Command separator | `cmd1; cmd2` |
| `\|` | Pipe | `cmd1 \| cmd2` |
| `&` | Background/AND | `cmd1 & cmd2` |
| `>` | Redirect output | `cmd > file` |
| `<` | Redirect input | `cmd < file` |
| `` ` `` | Command substitution | `` `cmd` `` |
| `$()` | Command substitution | `$(cmd)` |
| `()` | Subshell | `(cmd)` |
| `{}` | Brace expansion | `{a,b,c}` |
| `*` | Glob | `*.txt` |
| `?` | Glob | `file?.txt` |
| `[` `]` | Glob | `file[0-9].txt` |
| `~` | Home directory | `~/file` |

### Detection Implementation

```rust
fn has_shell_metacharacters(input: &str) -> bool {
    let metacharacters = [
        ';', '|', '&', '>', '<', '`', '(', ')', '{', '}', '*', '?', '[', ']', '~'
    ];
    
    input.chars().any(|c| metacharacters.contains(&c))
}

// Examples
assert!(has_shell_metacharacters("file.txt; rm -rf /"));
assert!(has_shell_metacharacters("file.txt | grep error"));
assert!(has_shell_metacharacters("file.txt && echo done"));
assert!(!has_shell_metacharacters("file.txt"));
assert!(!has_shell_metacharacters("my-file_123.txt"));
```

### Escaping Shell Metacharacters

If you must pass user input to a shell (not recommended), escape metacharacters:

```rust
fn escape_shell_metacharacters(input: &str) -> String {
    let mut escaped = String::new();
    
    for c in input.chars() {
        match c {
            ';' | '|' | '&' | '>' | '<' | '`' | '(' | ')' | '{' | '}' | '*' | '?' | '[' | ']' | '~' => {
                escaped.push('\\');
                escaped.push(c);
            }
            _ => escaped.push(c),
        }
    }
    
    escaped
}

// Example
let user_input = "file.txt; rm -rf /";
let escaped = escape_shell_metacharacters(user_input);
// Result: "file.txt\;\ rm\ -rf\ /"
```

## Practical Examples

### Example 1: Secure Grep Command

```rust
use std::process::Command;

fn secure_grep(pattern: &str, file_path: &str) -> Result<Vec<String>> {
    // Validate inputs
    if pattern.is_empty() || file_path.is_empty() {
        return Err("Pattern and file path cannot be empty".into());
    }
    
    if pattern.len() > 1000 || file_path.len() > 1000 {
        return Err("Pattern and file path must be less than 1000 characters".into());
    }
    
    // Execute command safely (no string concatenation)
    let output = Command::new("grep")
        .arg("-n")
        .arg(pattern)
        .arg(file_path)
        .output()?;
    
    if !output.status.success() {
        return Ok(Vec::new()); // No matches found
    }
    
    // Process output
    let stdout = String::from_utf8(output.stdout)?;
    let lines: Vec<String> = stdout
        .lines()
        .map(|s| s.to_string())
        .collect();
    
    Ok(lines)
}

// Usage
match secure_grep("error", "/var/log/app.log") {
    Ok(lines) => {
        for line in lines {
            println!("{}", line);
        }
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

### Example 2: Secure File Copy

```rust
use std::process::Command;

fn secure_copy(source: &str, destination: &str) -> Result<()> {
    // Validate inputs
    if source.is_empty() || destination.is_empty() {
        return Err("Source and destination cannot be empty".into());
    }
    
    // Check for shell metacharacters
    if has_shell_metacharacters(source) || has_shell_metacharacters(destination) {
        return Err("Source and destination contain invalid characters".into());
    }
    
    // Execute command safely
    let output = Command::new("cp")
        .arg(source)
        .arg(destination)
        .output()?;
    
    if !output.status.success() {
        return Err(format!(
            "Copy failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    
    Ok(())
}

// Usage
match secure_copy("source.txt", "destination.txt") {
    Ok(()) => println!("File copied successfully"),
    Err(e) => eprintln!("Error: {}", e),
}
```

### Example 3: Secure Command with User Arguments

```rust
use clap::{Command, Arg};
use std::process::Command as ProcessCommand;

fn build_cli() -> Command {
    Command::new("myapp")
        .arg(
            Arg::new("command")
                .short('c')
                .long("command")
                .value_name("CMD")
                .help("Command to execute")
                .required(true)
                .value_parser(["ls", "pwd", "whoami"])
        )
        .arg(
            Arg::new("args")
                .short('a')
                .long("args")
                .value_name("ARGS")
                .help("Command arguments")
                .num_args(0..)
        )
}

fn main() -> Result<()> {
    let app = build_cli();
    let matches = app.get_matches();
    
    let command = matches.get_one::<String>("command").unwrap();
    let args: Vec<&String> = matches
        .get_many::<String>("args")
        .unwrap_or_default()
        .collect();
    
    // Execute command safely
    let output = ProcessCommand::new(command)
        .args(&args)
        .output()?;
    
    println!("{}", String::from_utf8_lossy(&output.stdout));
    
    Ok(())
}

// Usage
// myapp --command ls --args -la /tmp
// myapp --command pwd
// myapp --command whoami
```

### Example 4: Secure Pipeline Execution

```rust
use std::process::{Command, Stdio};

fn secure_pipeline(input_file: &str, pattern: &str) -> Result<String> {
    // Validate inputs
    if input_file.is_empty() || pattern.is_empty() {
        return Err("Input file and pattern cannot be empty".into());
    }
    
    // Create grep process
    let mut grep = Command::new("grep")
        .arg(pattern)
        .arg(input_file)
        .stdout(Stdio::piped())
        .spawn()?;
    
    let grep_stdout = grep.stdout.take().ok_or("Failed to open grep stdout")?;
    
    // Create wc process
    let wc = Command::new("wc")
        .arg("-l")
        .stdin(grep_stdout)
        .output()?;
    
    // Wait for grep to finish
    grep.wait()?;
    
    // Process output
    let output = String::from_utf8(wc.stdout)?;
    Ok(output.trim().to_string())
}

// Usage
match secure_pipeline("/var/log/app.log", "error") {
    Ok(count) => println!("Error count: {}", count),
    Err(e) => eprintln!("Error: {}", e),
}
```

## Attack Vectors and Defenses

### Attack 1: Command Separator

**Attack**:
```
User input: file.txt; rm -rf /
Vulnerable: grep 'error' file.txt; rm -rf /
Result: Executes two commands - grep and rm
```

**Defense**:
```rust
let output = Command::new("grep")
    .arg("error")
    .arg("file.txt; rm -rf /")
    .output()?;
// Result: Searches for "error" in file named "file.txt; rm -rf /"
```

### Attack 2: Pipe Injection

**Attack**:
```
User input: file.txt | cat /etc/passwd
Vulnerable: grep 'error' file.txt | cat /etc/passwd
Result: Executes grep and cat commands
```

**Defense**:
```rust
let output = Command::new("grep")
    .arg("error")
    .arg("file.txt | cat /etc/passwd")
    .output()?;
// Result: Searches for "error" in file named "file.txt | cat /etc/passwd"
```

### Attack 3: Command Substitution

**Attack**:
```
User input: $(rm -rf /)
Vulnerable: grep 'error' $(rm -rf /)
Result: Executes rm command
```

**Defense**:
```rust
let output = Command::new("grep")
    .arg("error")
    .arg("$(rm -rf /)")
    .output()?;
// Result: Searches for "error" in file named "$(rm -rf /)"
```

### Attack 4: Background Execution

**Attack**:
```
User input: file.txt & rm -rf /
Vulnerable: grep 'error' file.txt & rm -rf /
Result: Executes grep in background and rm in foreground
```

**Defense**:
```rust
let output = Command::new("grep")
    .arg("error")
    .arg("file.txt & rm -rf /")
    .output()?;
// Result: Searches for "error" in file named "file.txt & rm -rf /"
```

## Best Practices

### 1. Always Use Argument Arrays

```rust
// GOOD: Use argument arrays
let output = Command::new("program")
    .arg("--option")
    .arg(user_input)
    .output()?;

// BAD: String concatenation
let command = format!("program --option {}", user_input);
let output = Command::new("sh")
    .arg("-c")
    .arg(&command)
    .output()?;
```

### 2. Use Clap for Argument Validation

```rust
// GOOD: Use clap with validators
let app = Command::new("myapp")
    .arg(
        Arg::new("project")
            .value_parser(clap::builder::RegexValueParser::new(r"^[a-zA-Z0-9_-]+$")?)
    );

// BAD: Manual validation
let project = std::env::args().nth(1).unwrap();
if !project.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
    eprintln!("Invalid project name");
}
```

### 3. Validate Input Before Execution

```rust
// GOOD: Validate before execution
if user_input.is_empty() {
    return Err("Input cannot be empty".into());
}

if user_input.len() > 1000 {
    return Err("Input exceeds maximum length".into());
}

let output = Command::new("program")
    .arg(user_input)
    .output()?;

// BAD: No validation
let output = Command::new("program")
    .arg(user_input)
    .output()?;
```

### 4. Check Command Exit Status

```rust
// GOOD: Check exit status
let output = Command::new("program")
    .arg(user_input)
    .output()?;

if !output.status.success() {
    return Err(format!(
        "Command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    ));
}

// BAD: Ignore exit status
let output = Command::new("program")
    .arg(user_input)
    .output()?;
let stdout = String::from_utf8(output.stdout)?;
```

### 5. Log Command Execution

```rust
// GOOD: Log with context
eprintln!(
    "Executing command: program {:?}, timestamp='{}'",
    args, chrono::Local::now()
);

let output = Command::new("program")
    .args(&args)
    .output()?;

// BAD: No logging
let output = Command::new("program")
    .args(&args)
    .output()?;
```

### 6. Never Log User Input Directly

```rust
// GOOD: Log only non-sensitive context
eprintln!(
    "Command execution: program='{}', arg_count={}, timestamp='{}'",
    program, args.len(), chrono::Local::now()
);

// BAD: Log user input
eprintln!(
    "Executing: {} {}",
    program, args.join(" ")
);
```

## Testing CLI Security

### Unit Tests

```rust
#[test]
fn test_shell_metacharacter_detection() {
    assert!(has_shell_metacharacters("file.txt; rm -rf /"));
    assert!(has_shell_metacharacters("file.txt | grep error"));
    assert!(has_shell_metacharacters("file.txt && echo done"));
    assert!(!has_shell_metacharacters("file.txt"));
    assert!(!has_shell_metacharacters("my-file_123.txt"));
}

#[test]
fn test_command_injection_prevention() {
    let output = Command::new("grep")
        .arg("error")
        .arg("file.txt; rm -rf /")
        .output()
        .unwrap();
    
    // Should search for "error" in file named "file.txt; rm -rf /"
    // Not execute rm command
    assert!(output.status.success() || !output.status.success());
    // The important thing is that rm is not executed
}

#[test]
fn test_clap_validation() {
    let app = build_secure_parser();
    
    // Valid input should pass
    let result = app.clone().try_get_matches_from(vec!["myapp", "--project", "my-project"]);
    assert!(result.is_ok());
    
    // Invalid input should fail
    let result = app.try_get_matches_from(vec!["myapp", "--project", "my@project"]);
    assert!(result.is_err());
}
```

### Property-Based Tests

```rust
#[test]
fn prop_command_injection_prevented() {
    // Generate random strings with shell metacharacters
    // Verify they cannot cause unintended command execution
    for _ in 0..1000 {
        let input = generate_random_string_with_metacharacters();
        
        let output = Command::new("grep")
            .arg("pattern")
            .arg(&input)
            .output();
        
        // Should not panic or execute unintended commands
        assert!(output.is_ok() || output.is_err());
    }
}
```

## Common Mistakes to Avoid

| Mistake | Problem | Solution |
|---------|---------|----------|
| **String concatenation for commands** | Vulnerable to command injection | Use argument arrays |
| **Shell invocation with user input** | Vulnerable to command injection | Use `Command::new()` directly |
| **No input validation** | Vulnerable to injection attacks | Use clap validators |
| **No exit status checking** | Silent failures | Always check `status.success()` |
| **Logging user input** | Exposes sensitive data | Log only non-sensitive context |
| **No shell metacharacter detection** | Can't identify injection attempts | Detect and reject metacharacters |
| **Trusting user input** | Vulnerable to attacks | Always validate and sanitize |

## Conclusion

CLI security is critical for preventing command injection attacks. By following the argument-arrays-first approach, using `clap` for validation, and never concatenating user input into commands, you can build secure CLI applications.

Key takeaways:
1. Never concatenate user input into shell commands
2. Always use argument arrays with `Command::new()`
3. Use `clap` for robust argument validation
4. Detect and reject shell metacharacters
5. Check command exit status
6. Log command execution with context
7. Never log sensitive data
8. Test with both unit tests and property-based tests

For more information, see:
- [Input Validation Architecture Guide](./input-validation-architecture-guide.md)
- [Sanitization Guide](./input-validation-sanitization-guide.md)
- [Path Validation Guide](./input-validation-path-validation-guide.md)
