//! Snapshot Testing Conversion Examples
//!
//! This module demonstrates the conversion of traditional assertion-based tests
//! to snapshot-based tests. These examples serve as a migration guide for
//! converting the existing test suite.

mod common;

use common::E2ETestWorkspace;

/// Install a minimal `rust-lib` boilerplate so `wst scaffold` has real input.
fn install_boilerplate(workspace: &E2ETestWorkspace) {
    workspace.create_file("boilerplates/rust-lib/README.md", "# {{PROJECT_NAME}}\n");
}

/// Scaffold `test-project` through the real `wst scaffold` command.
fn scaffold_test_project(workspace: &E2ETestWorkspace) {
    install_boilerplate(workspace);
    let output = workspace.run_command(&[
        "scaffold",
        "--name",
        "test-project",
        "--technology",
        "rust-lib",
        "--location",
        "projects/test-project",
        "--should-skip-deps",
        "--should-skip-tests",
    ]);
    assert_eq!(output.exit_code, 0, "scaffold failed: {}", output.stderr);
}

// ============================================================================
// EXAMPLE 1: Simple CLI Output Test (Task 5.1)
// ============================================================================

// Example of a simple CLI output test converted to snapshot testing
//
// BEFORE (Traditional Assertions):
// fn test_version_output_old() {
//     let output = run_command(&["--version"]);
//     assert_eq!(output.exit_code, 0);
//     assert!(output.stdout.contains("wst"));
//     // Problem: Only checks specific parts, might miss other changes
// }
//
// AFTER (Snapshot Testing):
#[test]
fn test_version_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Single line replaces multiple assertions
    // Captures complete output: exit code, stdout, stderr
    workspace.assert_command_snapshot("version_output", &["--version"]);

    // Benefits:
    // - Captures complete output automatically
    // - Detects any unexpected changes
    // - Easier to review changes visually
    // - Less code to maintain
}

// Example: Help command output
//
// BEFORE:
// fn test_help_output_old() {
//     let output = run_command(&["--help"]);
//     assert_eq!(output.exit_code, 0);
//     assert!(output.stdout.contains("Usage:"));
//     assert!(output.stdout.contains("Options:"));
// }
//
// AFTER:
#[test]
fn test_help_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    workspace.assert_command_snapshot("help_output", &["--help"]);
}

// Example: Command with arguments
//
// BEFORE:
// fn test_list_command_old() {
//     let output = run_command(&["spec", "status"]);
//     assert_eq!(output.exit_code, 0);
//     assert!(output.stdout.contains("test-project"));
//     assert!(output.stdout.contains("Pending approval"));
// }
///
/// AFTER:
#[test]
fn test_list_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Create real project state for the command to report on
    scaffold_test_project(&workspace);

    workspace.assert_command_snapshot("spec_status_listing", &["spec", "status"]);
}

// ============================================================================
// EXAMPLE 2: Error Output Test
// ============================================================================

// Example: Testing error messages
//
// BEFORE:
// fn test_invalid_command_old() {
//     let output = run_command(&["invalid-command"]);
//     assert_ne!(output.exit_code, 0);
//     assert!(output.stderr.contains("error"));
//     assert!(output.stderr.contains("invalid-command"));
// }
//
// AFTER:
#[test]
fn test_invalid_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Snapshot captures both exit code and error message
    workspace.assert_command_snapshot("invalid_command_error", &["invalid-command"]);
}

// ============================================================================
// EXAMPLE 3: Multiple Assertions Replaced
// ============================================================================

// Example: Test with multiple assertions
//
// BEFORE:
// fn test_init_command_old() {
//     let output = run_command(&["scaffold", "--name", "test-project", ...]);
//     assert_eq!(output.exit_code, 0);
//     assert!(output.stdout.contains("Project scaffolding complete!"));
//     assert!(output.stdout.contains("test-project"));
//     assert!(workspace.file_exists("projects/test-project/README.md"));
// }
//
// AFTER:
#[test]
fn test_init_command() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    install_boilerplate(&workspace);

    // Snapshot captures exit code, stdout, stderr automatically
    workspace.assert_command_snapshot(
        "init_command",
        &[
            "scaffold",
            "--name",
            "test-project",
            "--technology",
            "rust-lib",
            "--location",
            "projects/test-project",
            "--should-skip-deps",
            "--should-skip-tests",
        ],
    );

    // File effects can still be checked separately
    // (or use file snapshots in Phase 2); placeholders must be replaced
    assert_eq!(
        workspace.read_file("projects/test-project/README.md"),
        "# test-project\n"
    );
    assert!(workspace.file_exists(".ai/specs/test-project/requirements.md"));
}

// ============================================================================
// CONVERSION BENEFITS DEMONSTRATED
// ============================================================================

/// Example: Detecting unexpected changes
///
/// Traditional assertions might miss:
/// - Changes in output formatting
/// - Additional warning messages
/// - Changes in error details
/// - Whitespace changes
///
/// Snapshot testing catches all of these automatically.
#[test]
fn test_comprehensive_output_capture() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // This captures EVERYTHING, not just what we explicitly check
    workspace.assert_command_snapshot("comprehensive_capture", &["--version"]);
}

// ============================================================================
// MIGRATION WORKFLOW EXAMPLE
// ============================================================================

/// Step-by-step conversion workflow:
///
/// 1. Identify test to convert (e.g., test_version_output_old)
/// 2. Create new test with snapshot assertion
/// 3. Run test: `cargo test test_version_output`
/// 4. Test fails with "No snapshot found" (expected)
/// 5. Review snapshot: `cargo insta review`
/// 6. Approve snapshot if correct
/// 7. Re-run test: `cargo test test_version_output`
/// 8. Test passes (snapshot matches)
/// 9. Remove old test
/// 10. Commit both test and snapshot files

// ============================================================================
// NOTES FOR DEVELOPERS
// ============================================================================

// When converting tests:
// - Start with simple, isolated tests
// - One test at a time
// - Review snapshots carefully before approving
// - Keep old tests until new ones are verified
// - Document any special considerations

// Common pitfalls:
// - Forgetting to run `cargo insta review`
// - Approving snapshots without reviewing
// - Converting tests with non-deterministic output (use normalization)
// - Not committing snapshot files to git

// ============================================================================
// EXAMPLE 4: Test with Normalization (Task 5.2)
// ============================================================================

// Example of a test that requires normalization for volatile data
//
// BEFORE (Manual Assertions with Hardcoded Values):
// fn test_create_project_old() {
//     let output = run_command(&["spec", "create", "test-project", "--should-force"]);
//     assert_eq!(output.exit_code, 0);
//     // Problem: These assertions will fail if a path, timestamp or ID changes
//     assert!(output.stdout.contains("Location: .ai/specs/test-project"));
// }
//
// AFTER (Snapshot Testing with Normalization):
#[test]
fn test_create_project_with_timestamps() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Normalization is applied automatically by assert_command_snapshot
    // Timestamps like "2024-11-18T10:30:00Z" become "[timestamp]"
    // UUIDs like "550e8400-e29b-41d4-a716-446655440000" become "[uuid]"
    scaffold_test_project(&workspace);

    workspace.assert_command_snapshot(
        "create_project_normalized",
        &["spec", "create", "test-project", "--should-force"],
    );

    // Benefits:
    // - Timestamps don't cause test failures
    // - UUIDs don't cause test failures
    // - Paths are normalized to be platform-independent
    // - Snapshot remains readable and reviewable
}

// Example: Test with multiple volatile data types
//
// BEFORE:
// fn test_status_report_old() {
//     let output = run_command(&["spec", "status", "test-project"]);
//     // Can't assert on exact output due to timestamps, paths, IDs
//     assert!(output.stdout.contains("Status:"));
// }
//
// AFTER:
#[test]
fn test_status_report_with_normalization() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // Create some test state
    scaffold_test_project(&workspace);

    // All volatile data is normalized automatically:
    // - Timestamps: 2024-11-18T10:30:00Z → [timestamp]
    // - UUIDs: 550e8400-... → [uuid]
    // - Paths: /home/user/... → [home]/...
    // - Temp dirs: /tmp/abc123 → [temp]
    workspace.assert_command_snapshot(
        "status_report_normalized",
        &["spec", "status", "test-project"],
    );
}

/// Example: Custom normalization for test-specific data
///
/// Sometimes you need to normalize data that isn't covered by default rules.
/// This example shows how to handle that (implementation in Phase 2).
#[test]
fn test_with_custom_normalization() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();

    // For now, default normalization is applied
    // In Phase 2, we can add custom normalization rules per test
    scaffold_test_project(&workspace);
    workspace.assert_command_snapshot(
        "spec_status_detailed",
        &["spec", "status", "test-project", "--is-detailed"],
    );

    // Future enhancement: Custom normalization
    // let mut normalizer = Normalizer::new();
    // normalizer.add_rule(r"port: \d+", "port: [PORT]", "Port numbers");
    // workspace.assert_command_snapshot_with_normalizer(
    //     "spec_status_detailed",
    //     &["spec", "status", "test-project", "--is-detailed"],
    //     &normalizer
    // );
}

// ============================================================================
// NORMALIZATION PATTERNS DEMONSTRATED
// ============================================================================

/// Common normalization patterns:
///
/// 1. ISO 8601 Timestamps:
///    - Input: "2024-11-18T10:30:00Z"
///    - Output: "[timestamp]"
///
/// 2. UUIDs:
///    - Input: "550e8400-e29b-41d4-a716-446655440000"
///    - Output: "[uuid]"
///
/// 3. Unix Home Paths:
///    - Input: "/home/username/project"
///    - Output: "[home]/project"
///
/// 4. Windows Home Paths:
///    - Input: "C:\\Users\\username\\project"
///    - Output: "[home]\\project"
///
/// 5. Temp Directories:
///    - Input: "/tmp/rust_temp_abc123"
///    - Output: "[temp]"
///
/// These normalizations ensure tests are:
/// - Deterministic (same output every run)
/// - Platform-independent (work on Windows, Linux, macOS)
/// - Time-independent (don't fail due to timestamps)
/// - User-independent (don't fail due to usernames in paths)
///
/// Workflow for tests with normalization:
///
/// 1. Write test with assert_command_snapshot
/// 2. Run test: `cargo test test_name`
/// 3. Test fails with "No snapshot found"
/// 4. Review snapshot: `cargo insta review`
/// 5. Verify normalization was applied correctly:
///    - Check that timestamps show as "[timestamp]"
///    - Check that UUIDs show as "[uuid]"
///    - Check that paths are normalized
/// 6. Approve snapshot if correct
/// 7. Re-run test to verify it passes
/// 8. Make a change to the code
/// 9. Run test again - it should fail showing the diff
/// 10. Review and approve if change is intentional
///
///    Common issues and solutions:
///
///    Issue: Timestamp not normalized
///    - Check format matches ISO 8601: YYYY-MM-DDTHH:MM:SSZ
///    - Verify regex pattern in Normalizer
///
///    Issue: UUID not normalized
///    - Check format: 8-4-4-4-12 hex digits with hyphens
///    - Verify lowercase (uppercase UUIDs need separate rule)
///
///    Issue: Path not normalized
///    - Check if path starts with /home/ or C:\\Users\\
///    - Verify path separator (/ vs \\)
///
///    Issue: Custom data not normalized
/// - Add custom normalization rule (Phase 2 feature)
/// - Document the pattern in test comments
#[allow(dead_code)]
fn normalization_patterns_documented() {}
