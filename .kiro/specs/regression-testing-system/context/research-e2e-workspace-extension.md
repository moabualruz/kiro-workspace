# Research Summary: E2ETestWorkspace Extension Patterns

## Design Sections Reviewed

### Components 4: Test Workspace Integration

**Key Insights**:

- The design specifies extending the existing `E2ETestWorkspace` struct with snapshot capabilities
- Integration should be done by adding new methods to the existing implementation
- The extension should provide three main capabilities:
  1. Command execution with output capture (`run_command`)
  2. Snapshot assertion for command output (`assert_command_snapshot`)
  3. Workspace state snapshot (`capture_snapshot`, `assert_workspace_snapshot`)
- The design emphasizes seamless integration with existing test patterns

## Requirements Reviewed

### Requirement 8: Isolated Test Execution

**Key Constraints**:

- Each test must run in a unique temporary workspace
- CLI binary must execute with test workspace as working directory
- Test workspaces must be cleaned up after completion
- Tests must be able to copy input files to workspace
- Tests must be prevented from accessing files outside workspace

**Current Implementation**: The existing `E2ETestWorkspace` already provides:

- Temporary directory creation via `TempDir`
- Workspace initialization with standard structure
- File creation and reading utilities
- Path management

### Requirement 9: Real CLI Execution

**Key Constraints**:

- Must execute the compiled `wst` binary (not mocks)
- Must use real input files and datasets
- Must capture actual exit codes
- Must execute against release build

**Integration Point**: Need to use `assert_cmd::Command::cargo_bin()` to execute the real binary

## Best Practices Researched

### 1. Rust Test Helper Extension Patterns

**Pattern: Trait-based Extension**

- Rust commonly uses traits to extend existing types
- However, for test helpers, direct `impl` blocks are more ergonomic
- No need for trait abstraction since this is test-only code

**Pattern: Builder Pattern for Configuration**

- Could use builder pattern for complex command configurations
- For this use case, simple method parameters are sufficient

**Pattern: Result vs Panic in Tests**

- Test helpers typically use `.expect()` for clearer error messages
- Panicking in tests is acceptable and expected behavior
- Provides immediate feedback on what went wrong

### 2. Command Execution in Tests

**Best Practice: Use assert_cmd**

- `assert_cmd` provides `Command::cargo_bin()` to find the compiled binary
- Automatically handles debug vs release builds
- Provides ergonomic assertions on command output

**Best Practice: Capture All Output**

- Always capture stdout, stderr, and exit code
- Use `output()` method instead of `status()` to get all data
- Convert bytes to UTF-8 strings with `String::from_utf8_lossy()`

**Best Practice: Working Directory**

- Set working directory with `.current_dir()` before execution
- Ensures CLI operates in the test workspace context
- Prevents tests from affecting the actual workspace

### 3. Snapshot Integration Patterns

**Pattern: Normalize Before Snapshot**

- Apply normalization to output before creating snapshot
- Ensures volatile data doesn't cause false failures
- Use the `Normalizer` struct created in Task 3

**Pattern: Combined Output Format**

- Format exit code, stdout, and stderr into single snapshot
- Use clear delimiters (e.g., "--- STDOUT ---")
- Makes it easy to see all command results in one place

**Pattern: Descriptive Snapshot Names**

- Use test-specific names that describe what's being tested
- Include command or feature name in snapshot identifier
- Helps with debugging when snapshots fail

### 4. Error Handling in Test Helpers

**Best Practice: Fail Fast with Expect**

- Use `.expect()` with descriptive messages
- Don't try to recover from errors in test helpers
- Clear error messages help developers understand failures

**Best Practice: Provide Context**

- Include relevant information in error messages
- Show what command was being executed
- Display the working directory if relevant

## Recommended Approach

Based on the design, requirements, and research findings:

### 1. Create Common Module Structure

Since the existing `E2ETestWorkspace` is defined in `end_to_end_workflows_test.rs`, we should:

- Create a `tests/common/mod.rs` file for shared test utilities
- Move `E2ETestWorkspace` to the common module
- Make it public so all test files can use it
- Add the new snapshot-related methods

### 2. Implement CommandOutput Struct

```rust
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
```

This struct encapsulates all command execution results.

### 3. Implement run_command Method

```rust
pub fn run_command(&self, args: &[&str]) -> CommandOutput {
    let mut cmd = Command::cargo_bin("wst").unwrap();
    cmd.args(args)
        .current_dir(&self.root);
    
    let output = cmd.output().expect("Failed to execute command");
    
    CommandOutput {
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        exit_code: output.status.code().unwrap_or(-1),
    }
}
```

Key decisions:

- Use `cargo_bin("wst")` to find the compiled binary
- Set working directory to test workspace root
- Capture all output streams
- Handle missing exit code with default -1

### 4. Implement assert_command_snapshot Method

```rust
pub fn assert_command_snapshot(&self, name: &str, args: &[&str]) {
    let output = self.run_command(args);
    
    // Normalize output
    let normalizer = Normalizer::new();
    let normalized_stdout = normalizer.normalize(&output.stdout);
    let normalized_stderr = normalizer.normalize(&output.stderr);
    
    // Create combined snapshot
    let snapshot = format!(
        "Exit Code: {}\n\n--- STDOUT ---\n{}\n\n--- STDERR ---\n{}",
        output.exit_code,
        normalized_stdout,
        normalized_stderr
    );
    
    assert_snapshot!(name, snapshot);
}
```

Key decisions:

- Apply normalization automatically to all output
- Format as single combined snapshot
- Use clear section delimiters
- Delegate to `insta::assert_snapshot!` for actual comparison

### 5. Module Organization

```
automation/tests/
├── common/
│   └── mod.rs              # E2ETestWorkspace with extensions
├── integration_tests.rs
├── end_to_end_workflows_test.rs
└── ...
```

## Implementation Considerations

### Dependencies

The implementation will need:

- `assert_cmd` - Already in Cargo.toml
- `insta` - Added in Task 1
- Access to `Normalizer` from `workspace_tools::testing::normalization`

### Imports Required

```rust
use assert_cmd::Command;
use workspace_tools::testing::normalization::Normalizer;
use insta::assert_snapshot;
```

### Backward Compatibility

- Existing tests using `E2ETestWorkspace` will continue to work
- New methods are additive, not breaking changes
- Tests can gradually adopt snapshot testing

### Testing the Extension

The integration tests (subtask 4.3) will verify:

- Command execution works correctly
- Output is captured properly
- Snapshots are created and compared
- Normalization is applied correctly

## Gaps or Concerns

### 1. Binary Name Assumption

The design assumes the binary is named "wst". We should verify this matches the actual binary name in Cargo.toml.

**Resolution**: Check `Cargo.toml` `[[bin]]` section to confirm binary name.

### 2. Normalization Import Path

The design shows `Normalizer::new()` but we need to ensure the import path is correct.

**Resolution**: The normalizer is in `src/testing/normalization.rs`, so the import will be `workspace_tools::testing::normalization::Normalizer`.

### 3. Common Module Setup

Rust requires specific setup for common test modules.

**Resolution**: Create `tests/common/mod.rs` and ensure it's not treated as a test file (no `#[test]` functions in the module itself).

## Sources

- Design Document: `.kiro/specs/regression-testing-system/design.md` (Components 4)
- Requirements Document: `.kiro/specs/regression-testing-system/requirements.md` (Req 8, 9)
- Existing Implementation: `automation/tests/end_to_end_workflows_test.rs`
- assert_cmd documentation: <https://docs.rs/assert_cmd/>
- Rust test organization: <https://doc.rust-lang.org/book/ch11-03-test-organization.html>
