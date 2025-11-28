# Input Validation Architecture Guide

## Overview

The input validation system provides comprehensive protection against injection attacks, path traversal vulnerabilities, and command injection through a multi-layered validation architecture. This guide explains the four-layer validation architecture, each component's responsibilities, and how to integrate validation into new code.

## Four-Layer Validation Architecture

The input validation system is organized into four sequential layers, each with specific responsibilities:

```
┌─────────────────────────────────────────────────────────────┐
│                    Input Entry Points                        │
│  (CLI args, file paths, API inputs, configuration values)   │
└────────────────────┬────────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────────┐
│              Layer 1: Input Validation                       │
│  (Type checking, format validation, allowlist verification) │
└────────────────────┬────────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────────┐
│             Layer 2: Input Sanitization                      │
│  (Context-appropriate escaping, normalization)              │
└────────────────────┬────────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────────┐
│             Layer 3: Path Validation (if applicable)         │
│  (Canonicalization, boundary checking, traversal detection) │
└────────────────────┬────────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────────┐
│              Layer 4: Secure Processing                      │
│  (Parameterized queries, safe command execution)            │
└─────────────────────────────────────────────────────────────┘
```

### Layer 1: Input Validation

**Purpose**: Verify that input conforms to expected type, format, and constraints.

**Responsibilities**:
- Type checking (string, integer, path, enum, custom)
- Format validation (regex patterns, allowed values)
- Length validation (minimum and maximum)
- Allowlist verification (only accept known-good values)

**Key Principle**: Use allowlist-based validation, never blocklist-based. Allowlists explicitly define what is acceptable; blocklists try to exclude known-bad patterns and are inherently incomplete.

**Example**:
```rust
// Allowlist-based validation (CORRECT)
let allowed_pattern = Regex::new(r"^[a-zA-Z0-9_-]+$")?;
if !allowed_pattern.is_match(input) {
    return Err("Project name must contain only alphanumeric characters, hyphens, and underscores");
}

// Blocklist-based validation (INCORRECT - don't do this)
if input.contains("../") || input.contains("..\\") {
    return Err("Path traversal not allowed");
}
// But what about other traversal techniques? This is incomplete.
```

### Layer 2: Input Sanitization

**Purpose**: Remove or neutralize potentially dangerous characters or sequences.

**Responsibilities**:
- Context-appropriate escaping (HTML, SQL, Shell, JSON, Filesystem)
- Character normalization
- Dangerous character removal or escaping
- Edge case handling (empty strings, null values, maximum length)

**Key Principle**: Sanitization is context-dependent. The same input may need different sanitization depending on where it's used.

**Contexts**:

1. **HTML Context**: Escape HTML special characters to prevent XSS
   - Escape: `<`, `>`, `&`, `"`, `'`
   - Example: `<script>` becomes `&lt;script&gt;`

2. **SQL Context**: Use parameterized queries (not escaping)
   - Never concatenate user input into SQL strings
   - Always use prepared statements with placeholders
   - Example: `SELECT * FROM users WHERE id = ?` with parameter binding

3. **Shell Context**: Use argument arrays (not concatenation)
   - Never concatenate user input into shell commands
   - Always pass arguments as separate parameters
   - Example: `Command::new("program").arg(user_input)`

4. **JSON Context**: Escape JSON special characters
   - Escape: `"`, `\`, control characters
   - Use JSON serialization libraries, not manual escaping

5. **Filesystem Context**: Validate and canonicalize paths
   - Ensure paths don't escape allowed directories
   - Resolve symlinks safely
   - Example: Use `std::fs::canonicalize()` and boundary checking

### Layer 3: Path Validation (if applicable)

**Purpose**: Prevent directory traversal attacks by validating file paths.

**Responsibilities**:
- Path canonicalization (convert to absolute form)
- Boundary checking (verify path is within allowed directory)
- Traversal detection (identify `../`, `..\\`, symlink escapes)
- Symlink resolution (safely resolve symbolic links)

**Key Principle**: Always canonicalize paths to their absolute form before checking boundaries. This prevents bypassing boundary checks with relative paths or symlinks.

**Example**:
```rust
// Correct: Canonicalize first, then check boundaries
let canonical_path = std::fs::canonicalize(user_path)?;
let base_dir = std::fs::canonicalize(base_directory)?;

if !canonical_path.starts_with(&base_dir) {
    return Err("Path is outside allowed directory");
}

// Incorrect: Checking boundaries without canonicalization
if !user_path.starts_with(&base_directory) {
    return Err("Path is outside allowed directory");
}
// But what about "../" sequences? This doesn't work.
```

### Layer 4: Secure Processing

**Purpose**: Use the validated and sanitized input safely in the application.

**Responsibilities**:
- Parameterized database queries (never string concatenation)
- Safe command execution (argument arrays, not shell interpretation)
- Proper error handling (don't expose internal details)
- Security logging (log all security-relevant events)

**Key Principle**: Never trust that previous layers caught everything. Apply defense-in-depth by using secure APIs at the processing layer.

**Example**:
```rust
// Correct: Use parameterized query
let user = sqlx::query_as::<_, User>(
    "SELECT * FROM users WHERE id = ?"
)
.bind(user_id)
.fetch_one(&pool)
.await?;

// Incorrect: String concatenation
let query = format!("SELECT * FROM users WHERE id = {}", user_id);
let user = sqlx::query_as::<_, User>(&query)
    .fetch_one(&pool)
    .await?;
// This is vulnerable to SQL injection if user_id is not properly validated.
```

## Component Responsibilities

### InputAuditor

**Purpose**: Identifies and catalogs all user input entry points in the codebase.

**Responsibilities**:
- Scan codebase for input sources (CLI arguments, file paths, API parameters, configuration)
- Document each entry point with location, data type, and current validation approach
- Identify validation gaps and classify by vulnerability type
- Generate audit report with remediation recommendations

**When to Use**: During security audits to identify where validation needs to be added or improved.

**Example**:
```rust
use automation::infrastructure::security::InputAuditor;

let auditor = InputAuditor::new();
let entry_points = auditor.scan_entry_points()?;
let gaps = auditor.identify_gaps(&entry_points)?;
let report = auditor.generate_report(&gaps)?;

println!("Found {} validation gaps", report.identified_gaps);
for gap in &report.recommendations {
    println!("Priority: {:?}, {}", gap.priority, gap.description);
}
```

### InputSanitizer

**Purpose**: Applies context-appropriate sanitization to user inputs.

**Responsibilities**:
- Implement allowlist-based validation (not blocklist)
- Apply context-specific sanitization (HTML escaping, SQL parameterization, shell escaping)
- Handle edge cases (empty strings, null values, maximum length, special characters)
- Provide clear error messages for validation failures

**When to Use**: When processing user input before using it in the application.

**Example**:
```rust
use automation::infrastructure::security::{InputSanitizer, ValidationRules, SanitizationContext};

// Validate project name
let rules = ValidationRules {
    allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$")?),
    min_length: Some(1),
    max_length: Some(255),
    allowed_characters: None,
    context: SanitizationContext::Filesystem,
};

let project_name = InputSanitizer::validate_string(user_input, &rules)?;

// Sanitize for HTML output
let html_safe = InputSanitizer::sanitize_html(user_input);

// Sanitize for shell command (use argument arrays instead)
let shell_safe = InputSanitizer::sanitize_shell(user_input);
```

### PathValidator

**Purpose**: Validates file paths and prevents directory traversal attacks.

**Responsibilities**:
- Canonicalize paths to absolute form
- Verify paths remain within allowed base directory
- Detect and reject traversal sequences (`../`, `..\\`, symlinks)
- Log security events with full context

**When to Use**: When accepting file paths as input (CLI arguments, API parameters, configuration).

**Example**:
```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

let validator = PathValidator::new(PathBuf::from("/allowed/directory"))?;

// Validate a user-provided path
let safe_path = validator.validate_path(user_path)?;

// Use the validated path
let contents = std::fs::read_to_string(&safe_path)?;
```

### CliArgumentSecurer

**Purpose**: Secures CLI argument parsing and prevents command injection.

**Responsibilities**:
- Use `clap` crate with value validators for all arguments
- Enforce type and format constraints
- Never construct commands through string concatenation
- Pass arguments as separate parameters to prevent shell interpretation
- Detect and handle shell metacharacters

**When to Use**: When parsing CLI arguments or executing system commands.

**Example**:
```rust
use automation::infrastructure::security::CliArgumentSecurer;
use std::process::Command;

// Build secure CLI parser
let app = CliArgumentSecurer::build_parser();
let matches = app.get_matches();

// Execute command safely (no string concatenation)
let output = CliArgumentSecurer::execute_command_safe(
    "program",
    &["arg1", "arg2", user_input]
)?;

// Check for shell metacharacters
if CliArgumentSecurer::has_shell_metacharacters(user_input) {
    eprintln!("Warning: Input contains shell metacharacters");
}
```

## Integration Examples

### Example 1: Validating a Project Name from CLI

```rust
use automation::infrastructure::security::{InputSanitizer, ValidationRules, SanitizationContext};
use regex::Regex;

fn validate_project_name(name: &str) -> Result<String> {
    // Layer 1: Input Validation
    let rules = ValidationRules {
        allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$")?),
        min_length: Some(1),
        max_length: Some(255),
        allowed_characters: None,
        context: SanitizationContext::Filesystem,
    };
    
    let validated_name = InputSanitizer::validate_string(name, &rules)?;
    
    // Layer 2: Sanitization (already done by validation)
    // Layer 3: Path Validation (not applicable for project names)
    // Layer 4: Secure Processing
    // Use the validated name in file operations
    std::fs::create_dir(&validated_name)?;
    
    Ok(validated_name)
}
```

### Example 2: Reading a File from User-Provided Path

```rust
use automation::infrastructure::security::PathValidator;
use std::path::PathBuf;

fn read_user_file(user_path: &str, base_dir: &str) -> Result<String> {
    // Layer 1: Input Validation (path format)
    if user_path.is_empty() {
        return Err("Path cannot be empty".into());
    }
    
    // Layer 2: Sanitization (not needed for paths)
    // Layer 3: Path Validation
    let validator = PathValidator::new(PathBuf::from(base_dir))?;
    let safe_path = validator.validate_path(user_path)?;
    
    // Layer 4: Secure Processing
    let contents = std::fs::read_to_string(&safe_path)?;
    
    Ok(contents)
}
```

### Example 3: Executing a System Command with User Arguments

```rust
use automation::infrastructure::security::CliArgumentSecurer;

fn run_command_with_user_args(program: &str, user_args: &[&str]) -> Result<()> {
    // Layer 1: Input Validation (argument format)
    for arg in user_args {
        if arg.is_empty() {
            return Err("Arguments cannot be empty".into());
        }
    }
    
    // Layer 2: Sanitization (not needed for arguments)
    // Layer 3: Path Validation (not applicable)
    // Layer 4: Secure Processing
    let output = CliArgumentSecurer::execute_command_safe(program, user_args)?;
    
    println!("Command output: {}", String::from_utf8_lossy(&output.stdout));
    
    Ok(())
}
```

### Example 4: Displaying User Input in HTML

```rust
use automation::infrastructure::security::InputSanitizer;

fn display_user_comment_in_html(comment: &str) -> String {
    // Layer 1: Input Validation (length check)
    if comment.len() > 10000 {
        return "Comment too long".to_string();
    }
    
    // Layer 2: Sanitization (HTML escaping)
    let safe_comment = InputSanitizer::sanitize_html(comment);
    
    // Layer 3: Path Validation (not applicable)
    // Layer 4: Secure Processing
    format!("<div class='comment'>{}</div>", safe_comment)
}
```

## Best Practices

### 1. Always Use Allowlist-Based Validation

```rust
// GOOD: Allowlist - explicitly define what's allowed
let allowed = Regex::new(r"^[a-zA-Z0-9_-]+$")?;
if !allowed.is_match(input) {
    return Err("Invalid format");
}

// BAD: Blocklist - try to exclude known-bad patterns
if input.contains("../") || input.contains("..\\") || input.contains("~") {
    return Err("Invalid format");
}
// This is incomplete and will miss other traversal techniques.
```

### 2. Never Concatenate User Input into Commands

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
// This is vulnerable to command injection.
```

### 3. Always Canonicalize Paths Before Checking Boundaries

```rust
// GOOD: Canonicalize first
let canonical_path = std::fs::canonicalize(user_path)?;
let base_dir = std::fs::canonicalize(base_directory)?;
if !canonical_path.starts_with(&base_dir) {
    return Err("Path outside allowed directory");
}

// BAD: Check boundaries without canonicalization
if !user_path.starts_with(&base_directory) {
    return Err("Path outside allowed directory");
}
// This doesn't handle relative paths or symlinks correctly.
```

### 4. Use Parameterized Queries for Database Access

```rust
// GOOD: Parameterized query
let user = sqlx::query_as::<_, User>(
    "SELECT * FROM users WHERE id = ?"
)
.bind(user_id)
.fetch_one(&pool)
.await?;

// BAD: String concatenation
let query = format!("SELECT * FROM users WHERE id = {}", user_id);
let user = sqlx::query_as::<_, User>(&query)
    .fetch_one(&pool)
    .await?;
// This is vulnerable to SQL injection.
```

### 5. Log Security Events with Full Context

```rust
// GOOD: Log with context
eprintln!(
    "Validation failed: input='{}', rule='{}', location='{}:{}', timestamp='{}'",
    input, rule, file!(), line!(), chrono::Local::now()
);

// BAD: Log without context
eprintln!("Validation failed");
// This makes debugging and security analysis difficult.
```

### 6. Never Log Sensitive Data

```rust
// GOOD: Log only non-sensitive context
eprintln!(
    "Authentication failed: user_id='{}', ip='{}', timestamp='{}'",
    user_id, ip_address, chrono::Local::now()
);

// BAD: Log sensitive data
eprintln!(
    "Authentication failed: username='{}', password='{}', ip='{}'",
    username, password, ip_address
);
// This exposes sensitive data in logs.
```

## Common Pitfalls to Avoid

| Pitfall | Problem | Solution |
|---------|---------|----------|
| **Blocklist-based validation** | Incomplete; misses unknown attack vectors | Use allowlist-based validation instead |
| **String concatenation for commands** | Vulnerable to command injection | Use argument arrays with `Command::new()` |
| **Checking boundaries without canonicalization** | Doesn't handle relative paths or symlinks | Always canonicalize paths first |
| **Logging sensitive data** | Exposes passwords, tokens, PII in logs | Never log passwords, tokens, or PII |
| **Trusting user input without validation** | Vulnerable to injection attacks | Always validate and sanitize user input |
| **Skipping error handling** | Unhandled exceptions crash the application | Always handle errors explicitly |
| **Using `unwrap()` in production code** | Panics on error instead of graceful handling | Use `?` operator or explicit error handling |
| **Mixing validation layers** | Unclear responsibility and incomplete protection | Keep layers separate and apply all four |

## Security Logging

All security events should be logged with full context for audit trails and debugging:

### Validation Failure
```
timestamp: 2025-01-15T10:30:45Z
event: validation_failure
input_type: project_name
rule: alphanumeric_hyphens_underscores
attempted_value: "project@name"
location: src/cli/parser.rs:42
```

### Path Traversal Attempt
```
timestamp: 2025-01-15T10:30:46Z
event: path_traversal_attempt
attempted_path: "../../etc/passwd"
base_directory: "/allowed/directory"
location: src/infrastructure/storage.rs:128
```

### Command Injection Attempt
```
timestamp: 2025-01-15T10:30:47Z
event: command_injection_attempt
attempted_command: "program; rm -rf /"
location: src/cli/executor.rs:256
```

## Testing the Validation Architecture

### Unit Tests

Test individual validation functions:

```rust
#[test]
fn test_project_name_validation() {
    // Valid names should pass
    assert!(validate_project_name("my-project").is_ok());
    assert!(validate_project_name("my_project").is_ok());
    
    // Invalid names should fail
    assert!(validate_project_name("my@project").is_err());
    assert!(validate_project_name("").is_err());
}
```

### Property-Based Tests

Test security properties across many inputs:

```rust
#[test]
fn prop_path_traversal_prevented() {
    // Generate random paths with traversal sequences
    // Verify none escape the base directory
    for _ in 0..1000 {
        let path = generate_random_path_with_traversal();
        let result = validator.validate_path(&path);
        assert!(result.is_err() || is_within_boundaries(&result.unwrap()));
    }
}
```

### Integration Tests

Test the complete validation pipeline:

```rust
#[test]
fn test_end_to_end_validation() {
    // Input flows through all validation layers
    let input = "user@input";
    let result = validate_and_process(input);
    assert!(result.is_err());
}
```

## Conclusion

The four-layer validation architecture provides comprehensive protection against injection attacks, path traversal vulnerabilities, and command injection. By understanding each layer's responsibilities and following the best practices outlined in this guide, you can build secure applications that properly validate and sanitize all user input.

For more information, see:
- [Sanitization Guide](./input-validation-sanitization-guide.md)
- [Path Validation Guide](./input-validation-path-validation-guide.md)
- [CLI Security Guide](./input-validation-cli-security-guide.md)
