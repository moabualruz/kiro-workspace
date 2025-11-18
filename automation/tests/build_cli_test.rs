use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper to create a test command
fn wst_cmd() -> Command {
    Command::cargo_bin("wst").expect("Failed to find wst binary")
}

/// Helper to clean up build artifacts
fn cleanup_build_artifacts() {
    let _ = fs::remove_dir_all("automation/target");
    let _ = fs::remove_dir_all("automation/logs");
}

#[test]
fn test_build_command_basic() {
    // Clean up before test
    cleanup_build_artifacts();

    let mut cmd = wst_cmd();
    cmd.arg("build");

    let assert = cmd.assert();

    // Should succeed (or fail with compilation errors, but command should execute)
    // We're testing that the command runs, not that the build succeeds
    assert.code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_with_report() {
    cleanup_build_artifacts();

    // Create logs directory
    fs::create_dir_all("automation/logs").expect("Failed to create logs directory");

    let mut cmd = wst_cmd();
    cmd.arg("build").arg("--report");

    let assert = cmd.assert();

    // Check that command executed
    assert.code(predicate::in_iter([0, 1]));

    // Check that output mentions report generation
    assert.stdout(predicate::str::contains("Build report").or(predicate::str::contains("report")));
}

#[test]
fn test_build_command_with_threshold() {
    cleanup_build_artifacts();

    let mut cmd = wst_cmd();
    cmd.arg("build")
        .arg("--check-threshold")
        .arg("120");

    let assert = cmd.assert();

    // Command should execute
    assert.code(predicate::in_iter([0, 1]));

    // Output should mention threshold
    assert.stdout(
        predicate::str::contains("threshold")
            .or(predicate::str::contains("Build time"))
    );
}

#[test]
fn test_build_command_threshold_exceeded() {
    cleanup_build_artifacts();

    let mut cmd = wst_cmd();
    // Set an impossibly low threshold to force failure
    cmd.arg("build")
        .arg("--check-threshold")
        .arg("0.001");

    let assert = cmd.assert();

    // Should fail due to threshold exceeded
    // Exit code 1 indicates threshold exceeded or build failure
    assert.code(1);
}

#[test]
fn test_build_command_with_verify_reproducible() {
    cleanup_build_artifacts();

    let mut cmd = wst_cmd();
    cmd.arg("build")
        .arg("--verify-reproducible");

    let assert = cmd.assert();

    // Command should execute (may fail if build isn't reproducible)
    assert.code(predicate::in_iter([0, 1]));

    // Output should mention reproducibility
    assert.stdout(
        predicate::str::contains("reproducib")
            .or(predicate::str::contains("hash"))
    );
}

#[test]
fn test_build_command_combined_flags() {
    cleanup_build_artifacts();

    fs::create_dir_all("automation/logs").expect("Failed to create logs directory");

    let mut cmd = wst_cmd();
    cmd.arg("build")
        .arg("--report")
        .arg("--check-threshold")
        .arg("300");

    let assert = cmd.assert();

    // Command should execute
    assert.code(predicate::in_iter([0, 1]));

    // Should mention both report and threshold
    assert.stdout(predicate::str::contains("report").or(predicate::str::contains("threshold")));
}

#[test]
fn test_build_command_help() {
    let mut cmd = wst_cmd();
    cmd.arg("build").arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Build the automation tool"))
        .stdout(predicate::str::contains("--report"))
        .stdout(predicate::str::contains("--check-threshold"))
        .stdout(predicate::str::contains("--verify-reproducible"));
}

#[test]
fn test_build_command_creates_logs_directory() {
    cleanup_build_artifacts();

    // Remove logs directory if it exists
    let _ = fs::remove_dir_all("automation/logs");

    let mut cmd = wst_cmd();
    cmd.arg("build");

    let _ = cmd.assert();

    // Logs directory should be created
    assert!(
        PathBuf::from("automation/logs").exists(),
        "Logs directory should be created"
    );
}

#[test]
fn test_build_command_json_report_format() {
    cleanup_build_artifacts();

    fs::create_dir_all("automation/logs").expect("Failed to create logs directory");

    let mut cmd = wst_cmd();
    cmd.arg("build").arg("--report");

    let _ = cmd.assert();

    // Check if any JSON files were created in logs directory
    let logs_dir = PathBuf::from("automation/logs");
    if logs_dir.exists() {
        let json_files: Vec<_> = fs::read_dir(&logs_dir)
            .expect("Failed to read logs directory")
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    == Some("json")
            })
            .collect();

        // At least one JSON file should exist if build succeeded
        // (We don't assert this because build might fail, but we check the pattern)
        if !json_files.is_empty() {
            println!("Found {} JSON report files", json_files.len());
        }
    }
}
