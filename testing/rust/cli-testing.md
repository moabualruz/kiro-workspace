# CLI Testing in Rust

Comprehensive guide to testing command-line applications in Rust, covering argument parsing, output verification, and interactive testing.

## Overview

Testing CLI applications requires verifying command-line argument parsing, output formatting, exit codes, and error handling. Rust provides excellent tools for CLI testing.

## Testing with assert_cmd

### Basic CLI Test

```rust
use assert_cmd::Command;

#[test]
fn test_help_output() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help")
        .assert()
        .success();
}
```

### Testing Exit Codes

```rust
use assert_cmd::Command;

#[test]
fn test_success_exit_code() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("valid-command")
        .assert()
        .success();
}

#[test]
fn test_failure_exit_code() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("invalid-command")
        .assert()
        .failure();
}
```

### Testing Output

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_help_contains_usage() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help")
        .assert()
        .stdout(predicate::str::contains("Usage:"));
}

#[test]
fn test_error_message() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("invalid-command")
        .assert()
        .stderr(predicate::str::contains("error"));
}
```

## Testing Argument Parsing

### Testing Flags

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_verbose_flag() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--verbose")
        .arg("process")
        .assert()
        .success()
        .stdout(predicate::str::contains("verbose"));
}

#[test]
fn test_short_flag() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("-v")
        .arg("process")
        .assert()
        .success();
}
```

### Testing Options

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_output_option() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("process")
        .arg("--output")
        .arg("result.txt")
        .assert()
        .success();
}

#[test]
fn test_config_option() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--config")
        .arg("config.toml")
        .arg("run")
        .assert()
        .success();
}
```

### Testing Subcommands

```rust
use assert_cmd::Command;

#[test]
fn test_subcommand() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("server")
        .arg("start")
        .assert()
        .success();
}

#[test]
fn test_subcommand_help() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("server")
        .arg("--help")
        .assert()
        .success();
}
```

## Testing Output Formatting

### Testing Stdout

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_json_output() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--format")
        .arg("json")
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("{"));
}

#[test]
fn test_table_output() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--format")
        .arg("table")
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("|"));
}
```

### Testing Stderr

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_warning_message() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("process")
        .arg("--deprecated-option")
        .assert()
        .stderr(predicate::str::contains("warning"));
}

#[test]
fn test_error_message() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("invalid-command")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}
```

## Testing with Predicates

### String Predicates

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_output_contains() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help")
        .assert()
        .stdout(predicate::str::contains("Usage:"));
}

#[test]
fn test_output_starts_with() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--version")
        .assert()
        .stdout(predicate::str::contains("myapp").and(predicate::str::contains("1.0")));
}

#[test]
fn test_output_matches_regex() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--version")
        .assert()
        .stdout(predicate::str::contains(regex::Regex::new(r"v\d+\.\d+\.\d+").unwrap()));
}
```

### Combining Predicates

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_combined_predicates() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Usage:")
                .and(predicate::str::contains("Options:"))
                .and(predicate::str::contains("Commands:"))
        );
}
```

## Testing File Operations

### Testing File Creation

```rust
use assert_cmd::Command;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_creates_output_file() {
    let temp_dir = TempDir::new().unwrap();
    let output_file = temp_dir.path().join("output.txt");
    
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("process")
        .arg("--output")
        .arg(&output_file)
        .assert()
        .success();
    
    assert!(output_file.exists());
    let content = fs::read_to_string(&output_file).unwrap();
    assert!(!content.is_empty());
}
```

### Testing File Reading

```rust
use assert_cmd::Command;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_reads_input_file() {
    let temp_dir = TempDir::new().unwrap();
    let input_file = temp_dir.path().join("input.txt");
    fs::write(&input_file, "test data").unwrap();
    
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("process")
        .arg(&input_file)
        .assert()
        .success()
        .stdout(predicate::str::contains("test data"));
}
```

## Testing Interactive CLIs

### Testing with Input

```rust
use assert_cmd::Command;
use std::io::Write;

#[test]
fn test_interactive_input() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    
    let mut child = cmd
        .arg("interactive")
        .spawn()
        .unwrap();
    
    // Send input
    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "yes").unwrap();
    }
    
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
}
```

### Testing Prompts

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_prompts_for_confirmation() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("delete")
        .arg("--force")
        .assert()
        .success();
}
```

## Testing Environment Variables

### Testing with Environment Variables

```rust
use assert_cmd::Command;

#[test]
fn test_with_env_var() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.env("DEBUG", "1")
        .arg("process")
        .assert()
        .success()
        .stdout(predicate::str::contains("debug"));
}

#[test]
fn test_config_from_env() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.env("CONFIG_PATH", "/etc/myapp.conf")
        .arg("run")
        .assert()
        .success();
}
```

## Testing Error Handling

### Testing Invalid Arguments

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_missing_required_argument() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("process")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_invalid_option_value() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--timeout")
        .arg("invalid")
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid"));
}
```

### Testing Error Messages

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_file_not_found_error() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("process")
        .arg("nonexistent.txt")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

#[test]
fn test_permission_denied_error() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("process")
        .arg("/root/protected.txt")
        .assert()
        .failure()
        .stderr(predicate::str::contains("permission"));
}
```

## Best Practices

### 1. Test Real Binary

```rust
// Good - tests actual binary
#[test]
fn test_cli() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help").assert().success();
}

// Bad - tests library function
#[test]
fn test_cli() {
    let result = my_app::run_cli(&["--help"]);
    assert!(result.is_ok());
}
```

### 2. Use Temporary Directories

```rust
// Good - isolated test
#[test]
fn test_creates_file() {
    let temp_dir = TempDir::new().unwrap();
    let output = temp_dir.path().join("output.txt");
    
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--output").arg(&output).assert().success();
    
    assert!(output.exists());
}

// Bad - pollutes filesystem
#[test]
fn test_creates_file() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--output").arg("/tmp/output.txt").assert().success();
}
```

### 3. Test Both Success and Failure

```rust
// Good - tests both cases
#[test]
fn test_valid_input() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("valid").assert().success();
}

#[test]
fn test_invalid_input() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("invalid").assert().failure();
}

// Bad - only tests success
#[test]
fn test_cli() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("valid").assert().success();
}
```

### 4. Use Meaningful Assertions

```rust
// Good - clear what's being tested
#[test]
fn test_help_shows_usage() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help")
        .assert()
        .stdout(predicate::str::contains("Usage:"));
}

// Bad - unclear
#[test]
fn test_help() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help").assert().success();
}
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [Integration Testing](./integration-testing.md) - Integration test patterns
- [Snapshot Testing](./snapshot-testing.md) - Snapshot testing for CLI output
- [Test Organization](./test-organization.md) - Project structure for tests

