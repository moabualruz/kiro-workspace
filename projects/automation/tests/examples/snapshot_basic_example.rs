//! Basic snapshot testing examples
//!
//! This module demonstrates simple snapshot testing patterns for CLI output.

#[cfg(test)]
mod basic_snapshot_examples {
    use workspace_tools::testing::CommandOutput;

    /// Example 1: Simple CLI output snapshot
    ///
    /// This is the most basic snapshot test. It captures the complete output
    /// of a command and compares it against an approved snapshot.
    #[test]
    #[ignore] // Ignored because we don't have a real CLI to test
    fn example_simple_cli_output() {
        // In a real test, you would run a command
        let output = CommandOutput::new(
            "wst 1.0.0\n".to_string(),
            "".to_string(),
            0,
        );

        // Format for snapshot comparison
        let snapshot = output.to_snapshot_string();

        // In a real test, you would use:
        // insta::assert_snapshot!("version_output", snapshot);

        // For this example, we just verify the format
        assert!(snapshot.contains("Exit Code: 0"));
        assert!(snapshot.contains("--- STDOUT ---"));
        assert!(snapshot.contains("wst 1.0.0"));
    }

    /// Example 2: CLI output with error
    ///
    /// This example shows how to snapshot error output. The snapshot captures
    /// the exit code, stdout, and stderr, making it easy to verify error messages.
    #[test]
    #[ignore]
    fn example_error_output() {
        let output = CommandOutput::new(
            "".to_string(),
            "error: Unknown command 'invalid'\n".to_string(),
            1,
        );

        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 1"));
        assert!(snapshot.contains("--- STDERR ---"));
        assert!(snapshot.contains("error: Unknown command"));
    }

    /// Example 3: CLI output with warnings
    ///
    /// This example shows how to snapshot output with both stdout and stderr.
    /// This is useful for commands that produce both output and warnings.
    #[test]
    #[ignore]
    fn example_output_with_warnings() {
        let output = CommandOutput::new(
            "✓ Project created successfully\n".to_string(),
            "warning: Using default configuration\n".to_string(),
            0,
        );

        let snapshot = output.to_snapshot_string();

        // Verify both stdout and stderr are captured
        assert!(snapshot.contains("✓ Project created successfully"));
        assert!(snapshot.contains("warning: Using default configuration"));
    }

    /// Example 4: Checking command success
    ///
    /// This example shows how to use the helper methods on CommandOutput
    /// to check if a command succeeded or failed.
    #[test]
    fn example_check_command_success() {
        let success = CommandOutput::new("output".to_string(), "".to_string(), 0);
        assert!(success.is_success());
        assert!(!success.is_failure());

        let failure = CommandOutput::new("".to_string(), "error".to_string(), 1);
        assert!(!failure.is_success());
        assert!(failure.is_failure());
    }

    /// Example 5: Multi-line output
    ///
    /// This example shows how snapshots handle multi-line output.
    /// The snapshot preserves all formatting and whitespace.
    #[test]
    #[ignore]
    fn example_multiline_output() {
        let output = CommandOutput::new(
            "Available commands:\n  init    Initialize a new project\n  build   Build the project\n  test    Run tests\n".to_string(),
            "".to_string(),
            0,
        );

        let snapshot = output.to_snapshot_string();

        // Verify all lines are preserved
        assert!(snapshot.contains("Available commands:"));
        assert!(snapshot.contains("init    Initialize a new project"));
        assert!(snapshot.contains("build   Build the project"));
        assert!(snapshot.contains("test    Run tests"));
    }

    /// Example 6: JSON output
    ///
    /// This example shows how to snapshot JSON output. The snapshot preserves
    /// the exact formatting, making it easy to detect changes.
    #[test]
    #[ignore]
    fn example_json_output() {
        let json_output = r#"{"status":"ok","data":{"id":"550e8400-e29b-41d4-a716-446655440000","name":"test"}}"#;
        let output = CommandOutput::new(json_output.to_string(), "".to_string(), 0);

        let snapshot = output.to_snapshot_string();

        // Verify JSON is preserved
        assert!(snapshot.contains("\"status\":\"ok\""));
        assert!(snapshot.contains("\"name\":\"test\""));
    }

    /// Example 7: Empty output
    ///
    /// This example shows how to snapshot commands with no output.
    /// This is useful for commands that only perform actions without output.
    #[test]
    #[ignore]
    fn example_empty_output() {
        let output = CommandOutput::new("".to_string(), "".to_string(), 0);

        let snapshot = output.to_snapshot_string();

        // Verify the format even with empty output
        assert!(snapshot.contains("Exit Code: 0"));
        assert!(snapshot.contains("--- STDOUT ---"));
        assert!(snapshot.contains("--- STDERR ---"));
    }

    /// Example 8: Large output
    ///
    /// This example shows how snapshots handle large output.
    /// Snapshots can handle any size output, though very large snapshots
    /// may be harder to review.
    #[test]
    #[ignore]
    fn example_large_output() {
        let mut large_output = String::new();
        for i in 0..100 {
            large_output.push_str(&format!("Line {}: This is a test line\n", i));
        }

        let output = CommandOutput::new(large_output, "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot contains all lines
        assert!(snapshot.contains("Line 0:"));
        assert!(snapshot.contains("Line 99:"));
    }

    /// Example 9: Special characters
    ///
    /// This example shows how snapshots handle special characters.
    /// All characters are preserved exactly as they appear.
    #[test]
    #[ignore]
    fn example_special_characters() {
        let output = CommandOutput::new(
            "Special chars: !@#$%^&*()_+-=[]{}|;:',.<>?/\n".to_string(),
            "".to_string(),
            0,
        );

        let snapshot = output.to_snapshot_string();

        // Verify special characters are preserved
        assert!(snapshot.contains("!@#$%^&*()_+-=[]{}|;:',.<>?/"));
    }

    /// Example 10: Unicode output
    ///
    /// This example shows how snapshots handle Unicode characters.
    /// All Unicode is preserved correctly.
    #[test]
    #[ignore]
    fn example_unicode_output() {
        let output = CommandOutput::new(
            "Unicode: ✓ ✗ ✔ ✘ → ← ↑ ↓ 你好 مرحبا\n".to_string(),
            "".to_string(),
            0,
        );

        let snapshot = output.to_snapshot_string();

        // Verify Unicode is preserved
        assert!(snapshot.contains("✓"));
        assert!(snapshot.contains("你好"));
        assert!(snapshot.contains("مرحبا"));
    }
}
