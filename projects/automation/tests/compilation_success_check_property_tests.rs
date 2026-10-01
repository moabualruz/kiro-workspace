//! Property-based tests for compilation success (cargo check)
//!
//! **Feature: automation-refactor, Property 12: Compilation Success (Check)**
//! **Validates: Requirements M1-3.4**
//!
//! This test verifies that after restructuring, the project compiles without errors.
//! For any restructured project, executing `cargo check --all-targets` SHALL return exit code 0.

use std::process::Command;

/// These meta-tests run cargo, which re-enters this same suite. A nested run sets this
/// variable so it skips them: the outer run already asserts every property, and without
/// the guard `cargo test` inside a test recurses without bound.
const NESTED_ENV: &str = "WST_NESTED_META_TESTS";

fn nested_run() -> bool {
    std::env::var_os(NESTED_ENV).is_some()
}

#[test]
fn test_cargo_check_all_targets_succeeds() {
    if nested_run() {
        return;
    }
    // This test verifies that `cargo check --all-targets` returns exit code 0
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["check", "--all-targets"])
        .output()
        .expect("Failed to execute cargo check");

    assert!(
        output.status.success(),
        "cargo check --all-targets failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_cargo_check_lib_succeeds() {
    if nested_run() {
        return;
    }
    // This test verifies that the library compiles without errors
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["check", "--lib"])
        .output()
        .expect("Failed to execute cargo check --lib");

    assert!(
        output.status.success(),
        "cargo check --lib failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_cargo_check_bins_succeeds() {
    if nested_run() {
        return;
    }
    // This test verifies that all binaries compile without errors
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["check", "--bins"])
        .output()
        .expect("Failed to execute cargo check --bins");

    assert!(
        output.status.success(),
        "cargo check --bins failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_no_compilation_errors() {
    if nested_run() {
        return;
    }
    // This test verifies that there are no compilation errors
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["check", "--all-targets"])
        .output()
        .expect("Failed to execute cargo check");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Check that no compilation errors occurred
    assert!(
        !stderr.contains("error:") || stderr.contains("warning:"),
        "Compilation errors found:\nstderr: {}",
        stderr
    );

    // Check exit code
    assert!(
        output.status.success(),
        "cargo check failed with exit code: {:?}",
        output.status.code()
    );
}

#[test]
fn test_all_modules_compile() {
    if nested_run() {
        return;
    }
    // This test verifies that all modules in the project compile
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["check", "--all-targets", "--all-features"])
        .output()
        .expect("Failed to execute cargo check");

    assert!(
        output.status.success(),
        "cargo check with all features failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}
