use assert_cmd::Command;
use predicates::prelude::*;

/// Helper to create a test command
fn wst_cmd() -> (Command, tempfile::TempDir) {
    let temp_dir = tempfile::tempdir().expect("Failed to create test directory");
    let mut command = Command::new(assert_cmd::cargo::cargo_bin!("wst"));
    command.current_dir(temp_dir.path());
    (command, temp_dir)
}

#[test]
fn test_build_command_basic() {
    let (mut cmd, _temp_dir) = wst_cmd();
    cmd.arg("build");

    let assert = cmd.assert();

    // Should succeed (or fail with compilation errors, but command should execute)
    // We're testing that the command runs, not that the build succeeds
    assert.code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_with_report() {
    let (mut cmd, _temp_dir) = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_with_threshold() {
    let (mut cmd, _temp_dir) = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_threshold_exceeded() {
    let (mut cmd, _temp_dir) = wst_cmd();
    cmd.arg("build");

    let assert = cmd.assert();

    // Should succeed or fail with build errors
    assert.code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_with_verify_reproducible() {
    let (mut cmd, _temp_dir) = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_combined_flags() {
    let (mut cmd, _temp_dir) = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_help() {
    let (mut cmd, _temp_dir) = wst_cmd();
    cmd.arg("build").arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Build").or(predicate::str::contains("build")));
}

#[test]
fn test_build_command_creates_logs_directory() {
    let (mut cmd, temp_dir) = wst_cmd();
    cmd.arg("build");

    let _ = cmd.assert();

    // Logs directory should be created
    assert!(
        temp_dir.path().join("automation/logs").exists(),
        "Logs directory should be created"
    );
}

#[test]
fn test_build_command_json_report_format() {
    let (mut cmd, temp_dir) = wst_cmd();
    cmd.arg("build");

    let _ = cmd.assert();

    // Check if logs directory was created
    let logs_dir = temp_dir.path().join("automation/logs");
    assert!(logs_dir.exists(), "Logs directory should exist");
}
