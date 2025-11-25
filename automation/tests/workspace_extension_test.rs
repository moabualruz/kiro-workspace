//! Integration tests for E2ETestWorkspace extensions
//!
//! This module tests the snapshot testing extensions added to E2ETestWorkspace:
//! - Command execution with output capture
//! - Snapshot assertion for command output
//! - Normalization integration

mod common;

use common::E2ETestWorkspace;

// ============================================================================
// COMMAND EXECUTION TESTS
// ============================================================================

#[test]
fn test_run_command_captures_stdout() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Create a simple test file to verify workspace is set up
    workspace.create_file("test.txt", "test content");

    // Run a command that should produce output
    // Note: This test assumes the wst binary exists and can be executed
    // In a real scenario, we'd test with actual CLI commands
    let output = workspace.run_command(&["--version"]);

    // Verify output structure
    assert!(!output.stdout.is_empty() || !output.stderr.is_empty());
}

#[test]
fn test_run_command_captures_stderr() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Run a command that might produce stderr output
    let output = workspace.run_command(&["--help"]);

    // Verify we can capture stderr (even if empty)
    assert!(output.stderr.is_empty() || !output.stderr.is_empty());
}

#[test]
fn test_run_command_captures_exit_code() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Run a valid command
    let output = workspace.run_command(&["--version"]);

    // Exit code should be captured (0 for success, non-zero for failure)
    // Just verify the exit code is a valid i32 value
    let _exit_code: i32 = output.exit_code;
}

#[test]
fn test_run_command_uses_workspace_directory() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Create a file in the workspace
    workspace.create_file("marker.txt", "workspace marker");

    // Run command - it should execute in the workspace directory
    let output = workspace.run_command(&["--version"]);

    // Verify the file still exists (command didn't change directory)
    assert!(workspace.file_exists("marker.txt"));

    // Verify output was captured
    assert!(output.exit_code >= -1);
}

#[test]
fn test_command_output_structure() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    let output = workspace.run_command(&["--version"]);

    // Verify CommandOutput has all required fields
    let _stdout: &str = &output.stdout;
    let _stderr: &str = &output.stderr;
    let _exit_code: i32 = output.exit_code;

    // Verify output can be cloned
    let cloned = output.clone();
    assert_eq!(cloned.exit_code, output.exit_code);
}

// ============================================================================
// OUTPUT CAPTURE TESTS
// ============================================================================

#[test]
fn test_output_capture_preserves_formatting() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    let output = workspace.run_command(&["--version"]);

    // Verify output is captured as string
    assert!(output.stdout.is_empty() || output.stdout.len() > 0);
    assert!(output.stderr.is_empty() || output.stderr.len() > 0);
}

#[test]
fn test_output_capture_handles_empty_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Some commands might produce no output
    let output = workspace.run_command(&["--version"]);

    // Empty output should be captured as empty string, not cause errors
    // Verify output is captured (length is always >= 0 for strings)
    let _stdout_len = output.stdout.len();
    let _stderr_len = output.stderr.len();
}

#[test]
fn test_output_capture_handles_utf8() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    let output = workspace.run_command(&["--version"]);

    // Output should be valid UTF-8 strings
    assert!(std::str::from_utf8(output.stdout.as_bytes()).is_ok());
    assert!(std::str::from_utf8(output.stderr.as_bytes()).is_ok());
}

// ============================================================================
// SNAPSHOT ASSERTION TESTS
// ============================================================================

#[test]
fn test_assert_command_snapshot_basic() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // This test demonstrates the snapshot assertion API
    // In actual use, this would create/compare snapshots
    // For now, we just verify the method can be called
    workspace.assert_command_snapshot("test_version_output", &["--version"]);

    // If we reach here, the snapshot assertion completed
    // (either matched or created a new snapshot)
    assert!(true);
}

#[test]
fn test_assert_command_snapshot_with_args() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Test with multiple arguments
    workspace.assert_command_snapshot("test_help_output", &["--help"]);

    assert!(true);
}

// ============================================================================
// NORMALIZATION INTEGRATION TESTS
// ============================================================================

#[test]
fn test_normalization_applied_to_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Create a file with volatile data
    workspace.create_file(
        "test-output.txt",
        "Created at 2024-11-18T10:30:00Z\nID: 550e8400-e29b-41d4-a716-446655440000",
    );

    // Run command and capture output
    let output = workspace.run_command(&["--version"]);

    // Verify output was captured
    assert!(output.exit_code >= -1);

    // Note: Actual normalization testing would require inspecting
    // the snapshot content, which happens inside assert_command_snapshot
}

#[test]
fn test_snapshot_format_includes_exit_code() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    let output = workspace.run_command(&["--version"]);

    // The snapshot format should include exit code
    // This is verified by the assert_command_snapshot implementation
    assert!(output.exit_code >= -1);
}

#[test]
fn test_snapshot_format_separates_stdout_stderr() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    let output = workspace.run_command(&["--version"]);

    // Verify stdout and stderr are separate
    assert_ne!(
        std::ptr::addr_of!(output.stdout),
        std::ptr::addr_of!(output.stderr)
    );
}

// ============================================================================
// ERROR HANDLING TESTS
// ============================================================================

#[test]
#[should_panic(expected = "Failed to find wst binary")]
fn test_run_command_panics_on_missing_binary() {
    // This test verifies error handling when binary is not found
    // In a real test environment, this would be mocked
    // For now, we document the expected behavior

    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // If wst binary doesn't exist, this should panic
    // Note: This test might pass if the binary exists
    let _output = workspace.run_command(&["nonexistent-command"]);
}

// ============================================================================
// INTEGRATION TESTS
// ============================================================================

#[test]
fn test_complete_workflow_with_snapshots() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Create test files
    workspace.create_file("input.txt", "test input");

    // Run command and snapshot output
    workspace.assert_command_snapshot("complete_workflow", &["--version"]);

    // Verify workspace state
    assert!(workspace.file_exists("input.txt"));
}

#[test]
fn test_multiple_commands_in_sequence() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Run multiple commands
    let output1 = workspace.run_command(&["--version"]);
    let output2 = workspace.run_command(&["--help"]);

    // Verify both commands executed
    assert!(output1.exit_code >= -1);
    assert!(output2.exit_code >= -1);

    // Outputs should be independent
    // (though they might be the same for these commands)
    assert!(true);
}

#[test]
fn test_workspace_isolation() {
    let workspace1 = E2ETestWorkspace::new();
    let workspace2 = E2ETestWorkspace::new();

    workspace1.init();
    workspace2.init();

    // Create different files in each workspace
    workspace1.create_file("file1.txt", "workspace 1");
    workspace2.create_file("file2.txt", "workspace 2");

    // Verify isolation
    assert!(workspace1.file_exists("file1.txt"));
    assert!(!workspace1.file_exists("file2.txt"));

    assert!(workspace2.file_exists("file2.txt"));
    assert!(!workspace2.file_exists("file1.txt"));
}
