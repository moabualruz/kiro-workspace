//! Property-based tests for test execution success
//!
//! **Feature: automation-refactor, Property 8: Test Execution Success**
//! **Validates: Requirements M1-2.4**
//!
//! This test verifies that after restructuring, all tests pass successfully.
//! For any restructured project, executing `cargo test --all` SHALL return exit code 0 with all tests passing.

use std::process::Command;

#[test]
fn test_cargo_test_all_succeeds() {
    // This test verifies that `cargo test --all` returns exit code 0
    // Currently, this test is blocked by import errors in test files that need to be fixed first
    
    let output = Command::new("cargo")
        .args(&["test", "--all", "--", "--test-threads=1"])
        .output()
        .expect("Failed to execute cargo test");

    // Check exit code
    assert!(
        output.status.success(),
        "cargo test --all failed with exit code: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_no_test_compilation_errors() {
    // This test verifies that all test files compile without errors
    let output = Command::new("cargo")
        .args(&["test", "--all", "--no-run"])
        .output()
        .expect("Failed to execute cargo test --no-run");

    assert!(
        output.status.success(),
        "Test compilation failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_all_tests_pass() {
    // This test verifies that all tests pass (not just compile)
    let output = Command::new("cargo")
        .args(&["test", "--all", "--", "--nocapture"])
        .output()
        .expect("Failed to execute cargo test");

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Check that no tests failed
    assert!(
        !stdout.contains("test result: FAILED") && !stderr.contains("test result: FAILED"),
        "Some tests failed\nstdout: {}\nstderr: {}",
        stdout,
        stderr
    );

    // Check exit code
    assert!(
        output.status.success(),
        "cargo test --all failed with exit code: {:?}",
        output.status.code()
    );
}

