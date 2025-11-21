# Error Handling

## Overview

Error handling is a critical aspect of writing robust Rust applications. This guide covers practical strategies for handling errors effectively, including when to use `Result`, `Option`, `thiserror` for libraries, `anyhow` for applications, and how to add context to errors.

## Key Concepts

- **Result<T, E>**: Type for operations that might fail
- **Option<T>**: Type for values that might be absent
- **thiserror**: Library for defining custom error types
- **anyhow**: Library for flexible error handling with context
- **Error Context**: Adding information to errors for debugging
- **Panic vs Error**: When to panic vs return errors

## Patterns and Examples

### Result and Option Basics

```rust
// ✅ Correct: Using Result for fallible operations
fn parse_number(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.parse()
}

fn main() {
    match parse_number("42") {
        Ok(n) => println!("Parsed: {}", n),
        Err(e) => println!("Error: {}", e),
    }
}
```

```rust
// ✅ Correct: Using Option for values that might be absent
fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some("Alice".to_string())
    } else {
        None
    }
}

fn main() {
    match find_user(1) {
        Some(name) => println!("Found: {}", name),
        None => println!("User not found"),
    }
}
```

### Error Propagation with ?

```rust
// ✅ Correct: Using ? operator for error propagation
fn read_config(path: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(path)
}

fn parse_config(content: &str) -> Result<u32, std::num::ParseIntError> {
    content.trim().parse()
}

fn load_config(path: &str) -> Result<u32, Box<dyn std::error::Error>> {
    let content = read_config(path)?;
    let value = parse_config(&content)?;
    Ok(value)
}

fn main() {
    match load_config("config.txt") {
        Ok(value) => println!("Config: {}", value),
        Err(e) => println!("Error: {}", e),
    }
}
```

### Custom Error Types with thiserror

For libraries, use `thiserror` to define custom error types:

```rust
use thiserror::Error;

// ✅ Correct: Custom error type for a library
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error: {0}")]
    Parse(#[from] std::num::ParseIntError),
    
    #[error("Invalid config: {0}")]
    Invalid(String),
    
    #[error("Missing field: {0}")]
    MissingField(String),
}

fn load_config(path: &str) -> Result<u32, ConfigError> {
    let content = std::fs::read_to_string(path)?;
    
    if content.is_empty() {
        return Err(ConfigError::Invalid("Empty config".to_string()));
    }
    
    content.trim().parse().map_err(ConfigError::from)
}

fn main() {
    match load_config("config.txt") {
        Ok(value) => println!("Config: {}", value),
        Err(ConfigError::Io(e)) => println!("IO error: {}", e),
        Err(ConfigError::Parse(e)) => println!("Parse error: {}", e),
        Err(ConfigError::Invalid(msg)) => println!("Invalid: {}", msg),
        Err(ConfigError::MissingField(field)) => println!("Missing: {}", field),
    }
}
```

### Flexible Error Handling with anyhow

For applications, use `anyhow` for flexible error handling:

```rust
use anyhow::{Context, Result};

// ✅ Correct: Using anyhow for applications
fn load_config(path: &str) -> Result<u32> {
    let content = std::fs::read_to_string(path)
        .context(format!("Failed to read config from {}", path))?;
    
    if content.is_empty() {
        anyhow::bail!("Config file is empty");
    }
    
    content.trim().parse()
        .context("Failed to parse config as integer")
}

fn main() {
    match load_config("config.txt") {
        Ok(value) => println!("Config: {}", value),
        Err(e) => {
            eprintln!("Error: {:?}", e);
            std::process::exit(1);
        }
    }
}
```

### Adding Context to Errors

```rust
use anyhow::{Context, Result};

// ✅ Correct: Adding context at each level
fn fetch_user(id: u32) -> Result<String> {
    // Simulate API call
    if id == 0 {
        anyhow::bail!("Invalid user ID");
    }
    Ok(format!("User {}", id))
}

fn process_user(id: u32) -> Result<String> {
    let user = fetch_user(id)
        .context(format!("Failed to fetch user {}", id))?;
    Ok(user.to_uppercase())
}

fn main() {
    match process_user(0) {
        Ok(user) => println!("Processed: {}", user),
        Err(e) => {
            eprintln!("Error chain:");
            for (i, cause) in e.chain().enumerate() {
                eprintln!("  {}: {}", i, cause);
            }
        }
    }
}
```

### Panic vs Error

```rust
// ✅ Correct: Panic for programming errors
fn get_first_element(vec: &[i32]) -> i32 {
    vec[0]  // Panics if empty - programming error
}

// ✅ Correct: Return error for runtime issues
fn parse_user_input(input: &str) -> Result<i32, std::num::ParseIntError> {
    input.parse()  // Returns error if not a number
}

// ✅ Correct: Use expect() for obvious cases
fn main() {
    let vec = vec![1, 2, 3];
    let first = vec.first().expect("Vector should not be empty");
    println!("{}", first);
}
```

### Combining Multiple Error Types

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error: {0}")]
    Parse(#[from] std::num::ParseIntError),
    
    #[error("Validation error: {0}")]
    Validation(String),
}

fn load_and_parse(path: &str) -> Result<i32, AppError> {
    let content = std::fs::read_to_string(path)?;
    
    if content.is_empty() {
        return Err(AppError::Validation("Empty file".to_string()));
    }
    
    Ok(content.trim().parse()?)
}

fn main() {
    match load_and_parse("data.txt") {
        Ok(value) => println!("Value: {}", value),
        Err(e) => println!("Error: {}", e),
    }
}
```

### Error Recovery

```rust
use anyhow::Result;

// ✅ Correct: Recovering from errors
fn load_config_with_fallback(path: &str, default: u32) -> u32 {
    match std::fs::read_to_string(path) {
        Ok(content) => {
            match content.trim().parse() {
                Ok(value) => value,
                Err(_) => {
                    eprintln!("Failed to parse config, using default");
                    default
                }
            }
        }
        Err(_) => {
            eprintln!("Config file not found, using default");
            default
        }
    }
}

fn main() {
    let config = load_config_with_fallback("config.txt", 42);
    println!("Config: {}", config);
}
```

### Mapping Errors

```rust
// ✅ Correct: Transforming error types
fn parse_number(s: &str) -> Result<i32, String> {
    s.parse()
        .map_err(|e| format!("Failed to parse '{}': {}", s, e))
}

fn main() {
    match parse_number("not a number") {
        Ok(n) => println!("Number: {}", n),
        Err(e) => println!("Error: {}", e),
    }
}
```

## Best Practices

1. **Use Result for Fallible Operations**: Any operation that might fail should return `Result`
2. **Use Option for Absent Values**: Use `Option` when a value might not exist
3. **Use thiserror for Libraries**: Define custom error types with `thiserror`
4. **Use anyhow for Applications**: Use `anyhow` for flexible error handling in applications
5. **Add Context to Errors**: Use `.context()` to add information at each level
6. **Propagate Errors with ?**: Use the `?` operator for clean error propagation
7. **Panic for Programming Errors**: Panic when something that should never happen occurs
8. **Return Errors for Runtime Issues**: Return errors for issues that might happen at runtime
9. **Document Error Cases**: Document what errors a function can return
10. **Test Error Paths**: Write tests for error cases, not just success cases

## Common Pitfalls

### Pitfall 1: Ignoring Errors

```rust
// ❌ Wrong: Ignoring errors
fn main() {
    let _ = std::fs::read_to_string("config.txt");  // Error ignored
}

// ✅ Correct: Handle or propagate errors
fn main() {
    match std::fs::read_to_string("config.txt") {
        Ok(content) => println!("Config: {}", content),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

### Pitfall 2: Using unwrap() in Production

```rust
// ❌ Wrong: Using unwrap() in production code
fn load_config(path: &str) -> String {
    std::fs::read_to_string(path).unwrap()  // Panics on error
}

// ✅ Correct: Return Result
fn load_config(path: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(path)
}
```

### Pitfall 3: Losing Error Context

```rust
// ❌ Wrong: Losing error information
fn process(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|_| "Error".to_string())  // Lost details
}

// ✅ Correct: Preserve error context
fn process(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {}", path, e))
}
```

### Pitfall 4: Mixing Error Types Without Conversion

```rust
// ❌ Wrong: Mixing error types
fn process(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let value = content.parse()?;  // Different error type
    Ok(value)
}

// ✅ Correct: Use thiserror or anyhow
use anyhow::Result;

fn process(path: &str) -> Result<i32> {
    let content = std::fs::read_to_string(path)?;
    let value = content.parse()?;
    Ok(value)
}
```

## Related Topics

- **[Ownership and Borrowing](./ownership-and-borrowing.md)** - Error handling with borrowed data
- **[Pattern Matching](./pattern-matching.md)** - Matching on Result and Option
- **[CLI Error Messages](./cli-error-messages.md)** - User-friendly error messages in CLIs

## Summary

Effective error handling is essential for robust Rust applications:

1. Use `Result` for fallible operations and `Option` for absent values
2. Use `thiserror` for libraries and `anyhow` for applications
3. Add context to errors at each level for better debugging
4. Propagate errors with the `?` operator
5. Panic for programming errors, return errors for runtime issues
6. Test error paths, not just success cases
7. Document what errors functions can return

With these patterns, you'll write applications that handle errors gracefully and provide useful information when things go wrong.
