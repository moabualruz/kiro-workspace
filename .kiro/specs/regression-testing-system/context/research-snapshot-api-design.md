# Research Summary: Snapshot API Design Patterns

## Design Sections Reviewed

### Components 1: Snapshot Test API

- **Key Insights**: The API should provide ergonomic macros for snapshot assertions
- **Public API Design**: Re-export `insta::assert_snapshot` and `insta::Settings` for configuration
- **Macro Patterns**: Support both inline and external snapshots
- **Integration**: Work seamlessly with existing `cargo test` infrastructure

## Requirements Reviewed

### Requirement 1: Snapshot Capture for CLI Output

- **Key Constraints**:
  - Must capture stdout and stderr to snapshots
  - Preserve exact output including whitespace
  - Support multiple command executions in single test
  - Warn about large snapshots (> 10KB)

### Requirement 10: Cargo Test Integration

- **Key Constraints**:
  - Work with standard `cargo test` command
  - Fail tests when unapproved changes detected
  - Provide clear error messages
  - Support selective execution with `cargo test --test <name>`
  - Exit with code 0 for passing tests, non-zero for failures

## Best Practices Researched

### 1. Insta Macro Patterns

**Source**: [insta documentation](https://docs.rs/insta/latest/insta/)

**Key Findings**:

- `assert_snapshot!` is the primary macro for value snapshots
- Supports inline snapshots with `@"..."` syntax
- Supports named snapshots for external files
- Settings can be configured via `insta::Settings::clone_current()`
- Filters/redactions can be added via `settings.add_filter()`

**Example Patterns**:

```rust
// Basic snapshot
assert_snapshot!(value);

// Named snapshot
assert_snapshot!("snapshot_name", value);

// Inline snapshot
assert_snapshot!(value, @"expected value");

// With settings
let mut settings = insta::Settings::clone_current();
settings.add_filter(r"\d+", "[number]");
settings.bind(|| {
    assert_snapshot!("filtered", value);
});
```

### 2. Ergonomic Test API Design

**Source**: Rust testing best practices and insta patterns

**Key Findings**:

- Re-export commonly used items to reduce imports
- Provide helper structs for common patterns (e.g., `CommandOutput`)
- Use macros for concise test syntax
- Support both simple and advanced use cases
- Make the common case easy, advanced cases possible

**Recommended Approach**:

```rust
// Simple re-exports
pub use insta::{assert_snapshot, Settings};

// Helper struct for CLI output
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

// Convenience methods
impl CommandOutput {
    pub fn to_snapshot_string(&self) -> String {
        format!(
            "Exit Code: {}\n\n--- STDOUT ---\n{}\n\n--- STDERR ---\n{}",
            self.exit_code, self.stdout, self.stderr
        )
    }
}
```

### 3. Existing Test Patterns in `tests/`

**Source**: Review of `automation/tests/integration_tests.rs`

**Key Findings**:

- Tests use `TestWorkspace` helper for isolated test environments
- Tests create temporary directories with `TempDir`
- Tests use helper methods like `create_file()`, `read_file()`, `file_exists()`
- Tests follow standard Rust testing conventions with `#[test]` attribute
- Tests use `assert_cmd` for CLI testing (already present)

**Integration Points**:

- Snapshot API should work with existing `TestWorkspace` pattern
- Should integrate with `assert_cmd` for CLI command execution
- Should maintain isolation between tests
- Should follow existing naming and organization conventions

### 4. Macro Design Considerations

**Source**: Rust macro best practices

**Key Findings**:

- Macros should have clear, predictable behavior
- Error messages should be helpful and actionable
- Macros should work in both module and integration tests
- Re-exporting macros requires `#[macro_export]` and proper module structure

**Design Decisions**:

- Re-export `insta::assert_snapshot` directly (no wrapper needed)
- Create custom macros only for specialized use cases (file/dir snapshots)
- Use `#[macro_export]` for custom macros
- Document macro usage with examples

## Recommended Approach

Based on design, requirements, and research findings:

### 1. Module Structure

```rust
// src/testing/mod.rs
pub mod snapshot;
pub mod normalization;
pub mod error;

pub use snapshot::{assert_snapshot, Settings, CommandOutput};
pub use error::SnapshotError;
```

### 2. Snapshot API (src/testing/snapshot.rs)

```rust
// Re-export insta macros and types
pub use insta::{assert_snapshot, Settings};

/// Represents the output of a CLI command execution
#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

impl CommandOutput {
    /// Create a new CommandOutput
    pub fn new(stdout: String, stderr: String, exit_code: i32) -> Self {
        Self { stdout, stderr, exit_code }
    }
    
    /// Format output as a snapshot string
    pub fn to_snapshot_string(&self) -> String {
        format!(
            "Exit Code: {}\n\n--- STDOUT ---\n{}\n\n--- STDERR ---\n{}",
            self.exit_code, self.stdout, self.stderr
        )
    }
}
```

### 3. Usage Pattern

```rust
#[test]
fn test_cli_command() {
    let output = CommandOutput::new(
        "Success!".to_string(),
        "".to_string(),
        0
    );
    
    assert_snapshot!("command_output", output.to_snapshot_string());
}
```

## Implementation Considerations

1. **Minimal Wrapper**: Re-export `insta` directly rather than wrapping it
2. **Helper Structs**: Provide `CommandOutput` for common CLI testing pattern
3. **Clear Documentation**: Document usage patterns with examples
4. **Integration**: Work seamlessly with existing test infrastructure
5. **Extensibility**: Allow for future additions (file snapshots, etc.)

## Gaps or Concerns

1. **File Snapshots**: Will need custom macros in later tasks (not part of this task)
2. **Normalization Integration**: Will be handled in task 3 (Normalization System)
3. **Error Handling**: Will be implemented in task 2.2 (Error Types)

## Sources

1. [insta documentation](https://docs.rs/insta/latest/insta/)
2. [insta GitHub repository](https://github.com/mitsuhiko/insta)
3. Existing test patterns in `automation/tests/`
4. Rust macro best practices
5. Design document sections on Snapshot Test API
