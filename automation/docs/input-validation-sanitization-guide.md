# Input Validation Sanitization Guide

## Overview

Sanitization is the process of removing or neutralizing potentially dangerous characters or sequences from user input. This guide explains the allowlist-based validation approach, context-specific sanitization techniques, and provides practical examples for each context.

## Core Principle: Allowlist-Based Validation

The foundation of secure input sanitization is **allowlist-based validation**, not blocklist-based validation.

### Allowlist vs. Blocklist

**Allowlist-Based (CORRECT)**:
- Explicitly define what is acceptable
- Reject everything that doesn't match the allowlist
- More secure because it's explicit and complete
- Example: "Only alphanumeric characters, hyphens, and underscores are allowed"

```rust
let allowed = Regex::new(r"^[a-zA-Z0-9_-]+$")?;
if !allowed.is_match(input) {
    return Err("Invalid format");
}
```

**Blocklist-Based (INCORRECT)**:
- Try to exclude known-bad patterns
- Inherently incomplete; misses unknown attack vectors
- Difficult to maintain as new attack techniques emerge
- Example: "No `../`, `..\\`, or `~` characters allowed"

```rust
if input.contains("../") || input.contains("..\\") || input.contains("~") {
    return Err("Invalid format");
}
// But what about other traversal techniques? This is incomplete.
```

## Context-Specific Sanitization

Sanitization is context-dependent. The same input may need different sanitization depending on where it's used. The system supports five primary contexts:

### 1. HTML Context

**Purpose**: Prevent XSS (Cross-Site Scripting) attacks by escaping HTML special characters.

**Dangerous Characters**:
- `<` (less-than) - starts HTML tags
- `>` (greater-than) - ends HTML tags
- `&` (ampersand) - starts HTML entities
- `"` (double quote) - breaks HTML attributes
- `'` (single quote) - breaks HTML attributes

**Escaping Rules**:
| Character | Escape Sequence | HTML Entity |
|-----------|-----------------|-------------|
| `<` | `&lt;` | `&#60;` |
| `>` | `&gt;` | `&#62;` |
| `&` | `&amp;` | `&#38;` |
| `"` | `&quot;` | `&#34;` |
| `'` | `&#39;` | `&#39;` |

**Example**:
```rust
use automation::infrastructure::security::InputSanitizer;

let user_comment = "<script>alert('XSS')</script>";
let safe_html = InputSanitizer::sanitize_html(user_comment);
// Result: "&lt;script&gt;alert(&#39;XSS&#39;)&lt;/script&gt;"

// Safe to use in HTML
let html = format!("<div class='comment'>{}</div>", safe_html);
// Result: "<div class='comment'>&lt;script&gt;alert(&#39;XSS&#39;)&lt;/script&gt;</div>"
```

**When to Use**:
- Displaying user-generated content in web pages
- Rendering user comments, reviews, or feedback
- Showing user-provided text in HTML templates
- Any time user input is embedded in HTML

**Best Practices**:
- Always escape user input before displaying in HTML
- Use HTML escaping libraries, not manual escaping
- Escape on output, not on input (preserve original data)
- Consider using Content Security Policy (CSP) headers for additional protection

### 2. SQL Context

**Purpose**: Prevent SQL Injection attacks by using parameterized queries.

**Key Principle**: Never concatenate user input into SQL strings. Always use parameterized queries with placeholders.

**Dangerous Patterns**:
- String concatenation: `"SELECT * FROM users WHERE id = " + user_id`
- String interpolation: `f"SELECT * FROM users WHERE id = {user_id}"`
- Format strings: `format!("SELECT * FROM users WHERE id = {}", user_id)`

**Correct Approach**:
```rust
// CORRECT: Parameterized query
let user = sqlx::query_as::<_, User>(
    "SELECT * FROM users WHERE id = ?"
)
.bind(user_id)
.fetch_one(&pool)
.await?;

// INCORRECT: String concatenation
let query = format!("SELECT * FROM users WHERE id = {}", user_id);
let user = sqlx::query_as::<_, User>(&query)
    .fetch_one(&pool)
    .await?;
```

**Attack Example**:
```
User input: 1 OR 1=1
Vulnerable query: SELECT * FROM users WHERE id = 1 OR 1=1
Result: Returns all users instead of just user 1

With parameterized query:
SELECT * FROM users WHERE id = ?
Parameter: "1 OR 1=1"
Result: Searches for user with id = "1 OR 1=1" (not found)
```

**When to Use**:
- All database queries with user-provided values
- Building dynamic SQL queries
- Any time user input is used in a database operation

**Best Practices**:
- Always use parameterized queries (prepared statements)
- Never concatenate user input into SQL strings
- Use ORM frameworks that support parameterized queries
- Validate input type before binding (e.g., ensure ID is numeric)
- Use principle of least privilege for database accounts

### 3. Shell Context

**Purpose**: Prevent Command Injection attacks by using argument arrays instead of string concatenation.

**Key Principle**: Never concatenate user input into shell commands. Always pass arguments as separate parameters.

**Dangerous Patterns**:
- String concatenation: `"program --option " + user_input`
- Shell invocation: `Command::new("sh").arg("-c").arg(command_string)`
- System calls: `system("program --option " + user_input)`

**Correct Approach**:
```rust
// CORRECT: Use argument arrays
let output = Command::new("program")
    .arg("--option")
    .arg(user_input)
    .output()?;

// INCORRECT: String concatenation with shell
let command = format!("program --option {}", user_input);
let output = Command::new("sh")
    .arg("-c")
    .arg(&command)
    .output()?;
```

**Attack Example**:
```
User input: file.txt; rm -rf /
Vulnerable command: program --option file.txt; rm -rf /
Result: Executes two commands - program and rm

With argument array:
Command::new("program").arg("--option").arg("file.txt; rm -rf /")
Result: Passes "file.txt; rm -rf /" as a literal argument, not a command
```

**Shell Metacharacters to Avoid**:
- `;` (command separator)
- `|` (pipe)
- `&` (background/AND)
- `>` (redirect output)
- `<` (redirect input)
- `` ` `` (command substitution)
- `$()` (command substitution)
- `()` (subshell)
- `{}` (brace expansion)
- `*` (glob)
- `?` (glob)
- `[` `]` (glob)
- `~` (home directory)

**When to Use**:
- Executing system commands with user-provided arguments
- Running external programs
- Any time user input is passed to a system command

**Best Practices**:
- Always use argument arrays, never string concatenation
- Use `Command::new()` and `.arg()` methods
- Never invoke shell (`sh -c`) with user input
- Validate argument format before passing to command
- Log all command executions for audit trails

### 4. JSON Context

**Purpose**: Prevent JSON parsing errors and injection by properly escaping JSON special characters.

**Dangerous Characters**:
- `"` (double quote) - breaks JSON strings
- `\` (backslash) - escape character
- Control characters (newline, tab, etc.) - invalid in JSON strings

**Escaping Rules**:
| Character | Escape Sequence |
|-----------|-----------------|
| `"` | `\"` |
| `\` | `\\` |
| `/` | `\/` (optional) |
| Backspace | `\b` |
| Form feed | `\f` |
| Newline | `\n` |
| Carriage return | `\r` |
| Tab | `\t` |

**Example**:
```rust
use serde_json::json;

let user_input = r#"Hello "World" \n Newline"#;

// CORRECT: Use JSON serialization
let json = json!({
    "message": user_input
});
// Result: {"message":"Hello \"World\" \\n Newline"}

// INCORRECT: Manual string concatenation
let json_str = format!(r#"{{"message":"{}"}}"#, user_input);
// Result: {"message":"Hello "World" \n Newline"} - INVALID JSON
```

**When to Use**:
- Serializing user input to JSON
- Building JSON responses with user data
- Storing user input in JSON format
- Any time user input is included in JSON

**Best Practices**:
- Always use JSON serialization libraries (serde_json, etc.)
- Never manually construct JSON strings
- Validate JSON structure after parsing
- Use strict JSON parsing (reject invalid JSON)

### 5. Filesystem Context

**Purpose**: Prevent path traversal attacks by validating and canonicalizing file paths.

**Dangerous Patterns**:
- Relative path traversal: `../../../etc/passwd`
- Windows path traversal: `..\..\..\..\windows\system32`
- Symbolic link escapes: `/allowed/dir/link -> /etc/passwd`
- Absolute paths: `/etc/passwd` (escapes intended directory)

**Correct Approach**:
```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

// CORRECT: Canonicalize and check boundaries
let validator = PathValidator::new(PathBuf::from("/allowed/directory"))?;
let safe_path = validator.validate_path(user_path)?;
let contents = std::fs::read_to_string(&safe_path)?;

// INCORRECT: Check boundaries without canonicalization
if user_path.starts_with("/allowed/directory") {
    let contents = std::fs::read_to_string(user_path)?;
}
// This doesn't handle relative paths or symlinks correctly.
```

**Attack Examples**:
```
Attack 1: Relative path traversal
User input: ../../etc/passwd
Without canonicalization: /allowed/directory/../../etc/passwd = /etc/passwd
With canonicalization: /etc/passwd (outside boundaries, rejected)

Attack 2: Symbolic link escape
User input: link (where link -> /etc/passwd)
Without symlink resolution: /allowed/directory/link = /etc/passwd
With symlink resolution: /etc/passwd (outside boundaries, rejected)

Attack 3: Absolute path
User input: /etc/passwd
Without boundary check: /etc/passwd (outside boundaries)
With boundary check: Rejected (not within /allowed/directory)
```

**When to Use**:
- Accepting file paths from users (CLI arguments, API parameters)
- Reading or writing files based on user input
- Listing directory contents based on user input
- Any file operation with user-provided paths

**Best Practices**:
- Always canonicalize paths to absolute form
- Always check that canonical path is within allowed directory
- Resolve symlinks and verify they don't escape boundaries
- Use `PathValidator` component for consistent validation
- Log all path validation failures for security audits

## Edge Case Handling

Edge cases are inputs that fall outside normal usage patterns. The system must handle them securely without throwing unhandled exceptions.

### Empty Strings

**Problem**: Empty strings may bypass validation or cause unexpected behavior.

**Handling**:
```rust
if input.is_empty() {
    return Err("Input cannot be empty");
}
```

### Null/None Values

**Problem**: Null values may cause null pointer exceptions or unexpected behavior.

**Handling**:
```rust
let input = input.ok_or("Input cannot be null")?;
```

### Maximum Length Inputs

**Problem**: Very long inputs may cause buffer overflows or performance issues.

**Handling**:
```rust
const MAX_LENGTH: usize = 10000;
if input.len() > MAX_LENGTH {
    return Err(format!("Input exceeds maximum length of {}", MAX_LENGTH));
}
```

### Special Characters

**Problem**: Special characters may have unintended meaning in different contexts.

**Handling**:
```rust
// Validate that input contains only expected characters
let allowed = Regex::new(r"^[a-zA-Z0-9_-]+$")?;
if !allowed.is_match(input) {
    return Err("Input contains invalid characters");
}
```

### Unicode and Multi-Byte Characters

**Problem**: Unicode characters may be misinterpreted or cause encoding issues.

**Handling**:
```rust
// Validate UTF-8 encoding
let input = std::str::from_utf8(bytes)?;

// Validate character count (not byte count)
if input.chars().count() > MAX_CHARS {
    return Err("Input exceeds maximum character count");
}
```

### Whitespace-Only Strings

**Problem**: Strings containing only whitespace may be treated as valid when they shouldn't be.

**Handling**:
```rust
if input.trim().is_empty() {
    return Err("Input cannot be empty or whitespace-only");
}
```

## Practical Examples

### Example 1: Validating and Displaying User Comments

```rust
use automation::infrastructure::security::InputSanitizer;

fn display_user_comment(comment: &str) -> Result<String> {
    // Layer 1: Validate length
    const MAX_LENGTH: usize = 5000;
    if comment.len() > MAX_LENGTH {
        return Err(format!("Comment exceeds maximum length of {}", MAX_LENGTH));
    }
    
    // Layer 2: Validate not empty
    if comment.trim().is_empty() {
        return Err("Comment cannot be empty".into());
    }
    
    // Layer 3: Sanitize for HTML output
    let safe_comment = InputSanitizer::sanitize_html(comment);
    
    // Layer 4: Return safe HTML
    Ok(format!("<div class='comment'>{}</div>", safe_comment))
}

// Usage
let user_comment = "<script>alert('XSS')</script>";
match display_user_comment(user_comment) {
    Ok(html) => println!("{}", html),
    Err(e) => eprintln!("Error: {}", e),
}
```

### Example 2: Storing User Data in JSON

```rust
use serde_json::json;

fn store_user_data(name: &str, email: &str) -> Result<String> {
    // Layer 1: Validate inputs
    if name.is_empty() || email.is_empty() {
        return Err("Name and email cannot be empty".into());
    }
    
    if name.len() > 255 || email.len() > 255 {
        return Err("Name and email must be less than 255 characters".into());
    }
    
    // Layer 2: Sanitization (handled by JSON serialization)
    // Layer 3: Build JSON (serde_json handles escaping)
    let json = json!({
        "name": name,
        "email": email,
        "timestamp": chrono::Local::now().to_rfc3339()
    });
    
    // Layer 4: Return JSON string
    Ok(json.to_string())
}

// Usage
let json = store_user_data("John \"Doe\"", "john@example.com")?;
println!("{}", json);
// Output: {"name":"John \"Doe\"","email":"john@example.com","timestamp":"2025-01-15T10:30:45+00:00"}
```

### Example 3: Executing Commands with User Arguments

```rust
use automation::infrastructure::security::CliArgumentSecurer;

fn run_grep_command(pattern: &str, file_path: &str) -> Result<String> {
    // Layer 1: Validate inputs
    if pattern.is_empty() || file_path.is_empty() {
        return Err("Pattern and file path cannot be empty".into());
    }
    
    if pattern.len() > 1000 || file_path.len() > 1000 {
        return Err("Pattern and file path must be less than 1000 characters".into());
    }
    
    // Layer 2: Sanitization (not needed for arguments)
    // Layer 3: Path validation (for file_path)
    // Layer 4: Execute command safely (no string concatenation)
    let output = CliArgumentSecurer::execute_command_safe(
        "grep",
        &["-n", pattern, file_path]
    )?;
    
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

// Usage
let result = run_grep_command("error", "/var/log/app.log")?;
println!("{}", result);
```

## Testing Sanitization

### Unit Tests

```rust
#[test]
fn test_html_sanitization() {
    let input = "<script>alert('XSS')</script>";
    let output = InputSanitizer::sanitize_html(input);
    assert!(!output.contains("<script>"));
    assert!(output.contains("&lt;script&gt;"));
}

#[test]
fn test_empty_string_handling() {
    let result = InputSanitizer::validate_string("", &rules);
    assert!(result.is_err());
}

#[test]
fn test_max_length_validation() {
    let long_input = "a".repeat(10001);
    let result = InputSanitizer::validate_string(&long_input, &rules);
    assert!(result.is_err());
}
```

### Property-Based Tests

```rust
#[test]
fn prop_html_sanitization_removes_tags() {
    // Generate random strings with HTML tags
    // Verify no unescaped tags remain
    for _ in 0..1000 {
        let input = generate_random_string_with_html_tags();
        let output = InputSanitizer::sanitize_html(&input);
        assert!(!output.contains("<script>"));
        assert!(!output.contains("</script>"));
    }
}
```

## Common Mistakes to Avoid

| Mistake | Problem | Solution |
|---------|---------|----------|
| **Blocklist-based validation** | Incomplete; misses unknown attacks | Use allowlist-based validation |
| **Manual HTML escaping** | Easy to miss characters | Use HTML escaping libraries |
| **String concatenation for SQL** | Vulnerable to SQL injection | Use parameterized queries |
| **String concatenation for shell** | Vulnerable to command injection | Use argument arrays |
| **Manual JSON construction** | Easy to create invalid JSON | Use JSON serialization libraries |
| **Skipping edge case handling** | Crashes on unexpected input | Handle empty, null, and max-length inputs |
| **Logging sensitive data** | Exposes passwords, tokens, PII | Never log sensitive data |
| **Trusting user input** | Vulnerable to injection attacks | Always validate and sanitize |

## Conclusion

Proper input sanitization is critical for application security. By following the allowlist-based validation approach and applying context-specific sanitization techniques, you can protect your application against injection attacks, XSS, SQL injection, command injection, and other input-based vulnerabilities.

Key takeaways:
1. Use allowlist-based validation, never blocklist-based
2. Apply context-specific sanitization (HTML, SQL, Shell, JSON, Filesystem)
3. Handle edge cases (empty, null, max-length, special characters)
4. Never concatenate user input into commands or SQL queries
5. Always use parameterized queries and argument arrays
6. Test sanitization with unit tests and property-based tests
7. Log security events with full context

For more information, see:
- [Input Validation Architecture Guide](./input-validation-architecture-guide.md)
- [Path Validation Guide](./input-validation-path-validation-guide.md)
- [CLI Security Guide](./input-validation-cli-security-guide.md)
