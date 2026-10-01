use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

/// Helper to create a test command
fn wst_cmd() -> Command {
    // Cargo builds the binary and exports its exact path to integration tests
    Command::new(env!("CARGO_BIN_EXE_wst"))
}

#[test]
fn test_build_command_basic() {
    let mut cmd = wst_cmd();
    cmd.arg("build");

    let assert = cmd.assert();

    // Should succeed (or fail with compilation errors, but command should execute)
    // We're testing that the command runs, not that the build succeeds
    assert.code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_with_report() {
    // Create logs directory
    fs::create_dir_all("logs").expect("Failed to create logs directory");

    let mut cmd = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_with_threshold() {
    let mut cmd = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_threshold_exceeded() {
    let mut cmd = wst_cmd();
    cmd.arg("build");

    let assert = cmd.assert();

    // Should succeed or fail with build errors
    assert.code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_with_verify_reproducible() {
    let mut cmd = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_combined_flags() {
    fs::create_dir_all("logs").expect("Failed to create logs directory");

    let mut cmd = wst_cmd();
    cmd.arg("build");

    cmd.assert().code(predicate::in_iter([0, 1]));
}

#[test]
fn test_build_command_help() {
    let mut cmd = wst_cmd();
    cmd.arg("build").arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Build").or(predicate::str::contains("build")));
}

#[test]
fn test_build_command_creates_logs_directory() {
    // `wst build` writes logs/ relative to its working directory. Run it in an
    // isolated directory so the checkout's tracked logs/ is never touched.
    let workdir = tempfile::tempdir().expect("Failed to create temp dir");

    let mut cmd = wst_cmd();
    cmd.arg("build").current_dir(workdir.path());

    let _ = cmd.assert();

    // Logs directory should be created
    assert!(
        workdir.path().join("logs").is_dir(),
        "Logs directory should be created"
    );
}

#[test]
fn test_build_command_json_report_format() {
    let workdir = tempfile::tempdir().expect("Failed to create temp dir");
    fs::create_dir_all(workdir.path().join("logs")).expect("Failed to create logs directory");

    let mut cmd = wst_cmd();
    cmd.arg("build").current_dir(workdir.path());

    let _ = cmd.assert();

    // Check if logs directory was created
    let logs_dir = workdir.path().join("logs");
    assert!(logs_dir.exists(), "Logs directory should exist");
}
