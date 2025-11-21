# Snapshot Testing in Rust

Comprehensive guide to snapshot testing in Rust using insta and snapbox, covering snapshot creation, approval workflows, and normalization.

## Overview

Snapshot testing compares output against stored reference snapshots. This is useful for testing CLI output, error messages, formatted data, and other complex outputs that are difficult to assert on directly.

## Insta vs Snapbox

### Insta

**Advantages**:
- Inline snapshots (snapshots in test file)
- Excellent review workflow
- Great for CLI output
- Automatic normalization

**When to use**: CLI testing, error messages, formatted output

### Snapbox

**Advantages**:
- File-based snapshots
- Good for large outputs
- Simpler API
- Better for data files

**When to use**: Large outputs, data files, complex structures

## Getting Started with Insta

### Basic Snapshot Test

```rust
use insta::assert_snapshot;

#[test]
fn test_user_display() {
    let user = User::new("John", "john@example.com");
    assert_snapshot!(format!("{}", user));
}
```

### Running Snapshot Tests

```bash
# Run tests and create snapshots
cargo test

# Review and approve snapshots
cargo insta review

# Accept all snapshots
cargo insta accept

# Reject all snapshots
cargo insta reject
```

## Inline Snapshots

### Creating Inline Snapshots

```rust
use insta::assert_snapshot;

#[test]
fn test_user_creation() {
    let user = User::new("John", "john@example.com");
    assert_snapshot!(format!("{}", user), @"John (john@example.com)");
}
```

### Updating Inline Snapshots

When you run `cargo insta review`, you can update inline snapshots:

```rust
// Before
#[test]
fn test_user_creation() {
    let user = User::new("John", "john@example.com");
    assert_snapshot!(format!("{}", user), @"");
}

// After review and approval
#[test]
fn test_user_creation() {
    let user = User::new("John", "john@example.com");
    assert_snapshot!(format!("{}", user), @"John (john@example.com)");
}
```

## File-Based Snapshots

### Creating File Snapshots

```rust
use insta::assert_snapshot;

#[test]
fn test_cli_output() {
    let output = run_cli_command("--help");
    assert_snapshot!(output);
}
```

Snapshots are stored in `snapshots/` directory:

```
tests/
├── integration_test.rs
└── snapshots/
    └── integration_test__test_cli_output.snap
```

### Snapshot File Format

```
---
source: tests/integration_test.rs
expression: output
---
Usage: myapp [OPTIONS] COMMAND

Commands:
  help     Print this message or the command's help information

Options:
  -h, --help    Print help
```

## Snapshot Normalization

### Handling Non-Deterministic Values

```rust
use insta::assert_snapshot;

#[test]
fn test_with_timestamp() {
    let output = format!("Created at: {}", chrono::Local::now());
    
    // Redact timestamp
    let normalized = output.replace(
        &chrono::Local::now().to_string(),
        "[TIMESTAMP]"
    );
    
    assert_snapshot!(normalized);
}
```

### Using Redaction

```rust
use insta::assert_snapshot;

#[test]
fn test_user_with_id() {
    let user = User::new("John", "john@example.com");
    let output = format!("User: {} (ID: {})", user.name, user.id);
    
    // Redact ID
    let normalized = output.replace(&user.id.to_string(), "[ID]");
    
    assert_snapshot!(normalized);
}
```

### Custom Normalization

```rust
use insta::assert_snapshot;

fn normalize_output(output: &str) -> String {
    output
        .lines()
        .map(|line| {
            // Remove timestamps
            if line.contains("at ") {
                line.split("at ").next().unwrap_or(line).to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn test_with_normalization() {
    let output = run_command();
    let normalized = normalize_output(&output);
    assert_snapshot!(normalized);
}
```

## Testing CLI Output

### Testing Help Output

```rust
use insta::assert_snapshot;
use assert_cmd::Command;

#[test]
fn test_help_output() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    let output = cmd.arg("--help").output().unwrap();
    
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_snapshot!(stdout);
}
```

### Testing Error Messages

```rust
use insta::assert_snapshot;
use assert_cmd::Command;

#[test]
fn test_error_message() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    let output = cmd.arg("invalid-command").output().unwrap();
    
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_snapshot!(stderr);
}
```

### Testing Formatted Output

```rust
use insta::assert_snapshot;

#[test]
fn test_json_output() {
    let data = vec![
        User::new("John", "john@example.com"),
        User::new("Jane", "jane@example.com"),
    ];
    
    let json = serde_json::to_string_pretty(&data).unwrap();
    assert_snapshot!(json);
}
```

## Snapbox for Large Outputs

### Basic Snapbox Test

```rust
use snapbox::assert_eq;

#[test]
fn test_large_output() {
    let output = generate_large_output();
    assert_eq!(output, snapbox::file!["tests/snapshots/large_output.txt"]);
}
```

### Snapbox with Normalization

```rust
use snapbox::assert_eq;

#[test]
fn test_with_normalization() {
    let output = generate_output();
    let normalized = normalize_output(&output);
    
    assert_eq!(
        normalized,
        snapbox::file!["tests/snapshots/output.txt"]
    );
}
```

## Best Practices

### 1. Review Snapshots Carefully

```bash
# Always review snapshots before approving
cargo insta review

# Don't blindly accept all changes
cargo insta accept  # Use with caution
```

### 2. Keep Snapshots Readable

```rust
// Good - formatted output
#[test]
fn test_json_output() {
    let data = User::new("John", "john@example.com");
    let json = serde_json::to_string_pretty(&data).unwrap();
    assert_snapshot!(json);
}

// Bad - unformatted output
#[test]
fn test_json_output() {
    let data = User::new("John", "john@example.com");
    let json = serde_json::to_string(&data).unwrap();
    assert_snapshot!(json);
}
```

### 3. Normalize Non-Deterministic Values

```rust
// Good - normalized
#[test]
fn test_with_timestamp() {
    let output = format!("Created: {}", chrono::Local::now());
    let normalized = output.replace(
        &chrono::Local::now().to_string(),
        "[TIMESTAMP]"
    );
    assert_snapshot!(normalized);
}

// Bad - non-deterministic
#[test]
fn test_with_timestamp() {
    let output = format!("Created: {}", chrono::Local::now());
    assert_snapshot!(output);  // Fails on different runs
}
```

### 4. Use Meaningful Test Names

```rust
// Good - clear what's being tested
#[test]
fn test_help_output_shows_all_commands() {
    let output = run_help();
    assert_snapshot!(output);
}

// Bad - unclear
#[test]
fn test_output() {
    let output = run_help();
    assert_snapshot!(output);
}
```

### 5. Commit Snapshots to Version Control

```bash
# Snapshots should be committed
git add snapshots/
git commit -m "Add snapshot tests"
```

## Workflow

### Creating New Snapshots

1. Write test with `assert_snapshot!`
2. Run `cargo test`
3. Snapshots are created in `snapshots/` or inline
4. Run `cargo insta review`
5. Review changes
6. Approve or reject
7. Commit snapshots

### Updating Snapshots

1. Make code changes
2. Run `cargo test`
3. Tests fail with snapshot differences
4. Run `cargo insta review`
5. Review changes
6. Approve or reject
7. Commit updated snapshots

## Real-World Examples

### Testing CLI Help Output

```rust
use insta::assert_snapshot;
use assert_cmd::Command;

#[test]
fn test_help_output() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    let output = cmd.arg("--help").output().unwrap();
    
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_snapshot!(stdout);
}
```

### Testing Error Messages

```rust
use insta::assert_snapshot;

#[test]
fn test_validation_error() {
    let result = validate_email("invalid-email");
    let error_message = result.unwrap_err().to_string();
    assert_snapshot!(error_message);
}
```

### Testing Formatted Data

```rust
use insta::assert_snapshot;

#[test]
fn test_table_formatting() {
    let users = vec![
        User::new("John", "john@example.com"),
        User::new("Jane", "jane@example.com"),
    ];
    
    let table = format_as_table(&users);
    assert_snapshot!(table);
}
```

## Troubleshooting

### Snapshots Not Updating

```bash
# Make sure you're in the right directory
cd /path/to/project

# Run review explicitly
cargo insta review

# Check snapshot files exist
ls snapshots/
```

### Snapshot Differences

```bash
# View differences
cargo insta test --review

# Accept specific snapshot
cargo insta accept --snapshot-name test_name
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [CLI Testing](./cli-testing.md) - Testing command-line applications
- [Test Organization](./test-organization.md) - Project structure for tests

