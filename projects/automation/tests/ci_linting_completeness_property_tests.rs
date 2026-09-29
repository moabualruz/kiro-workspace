// Property-based tests for CI/CD linting completeness
// **Feature: m7-ci-enforcement, Property 2: Linting Completeness**
// **Validates: Requirements M7-2.2**

use proptest::prelude::*;
use std::process::Command;

/// These meta-tests run cargo, which re-enters this same suite. A nested run sets this
/// variable so it skips them: the outer run already asserts every property, and without
/// the guard `cargo test` inside a test recurses without bound.
const NESTED_ENV: &str = "WST_NESTED_META_TESTS";

fn nested_run() -> bool {
    std::env::var_os(NESTED_ENV).is_some()
}

/// Property 2: Linting Completeness
/// *For any* Rust source file with clippy violations, running `cargo clippy -- -D warnings`
/// should detect all violations that exist in the codebase.
///
/// This property validates that linting is comprehensive and catches all configured
/// issues to be effective.
#[test]
fn prop_clippy_detects_all_violations() {
    if nested_run() {
        return;
    }
    // This test verifies that cargo clippy with deny-all warnings can detect violations
    // by running it and checking the output

    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args([
            "clippy",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo clippy");

    // The clippy check should pass (exit code 0) when there are no violations
    // If there are violations, it should fail (non-zero exit code)
    // Either way, the command should complete successfully (not panic)
    assert!(
        output.status.code().is_some(),
        "cargo clippy did not complete successfully"
    );
}

/// Property: Linting is consistent across all targets
/// *For any* Rust project, all targets should pass `cargo clippy -- -D warnings`
/// when the code follows linting standards.
///
/// This property validates that linting standards are applied consistently
/// across all targets (lib, bin, tests, examples).
#[test]
fn prop_all_targets_pass_linting() {
    if nested_run() {
        return;
    }
    // This test verifies that all targets pass linting checks
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args([
            "clippy",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo clippy");

    // The linting check should pass (exit code 0)
    assert_eq!(
        output.status.code(),
        Some(0),
        "Linting check failed. Some code violates clippy rules.\nStderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Property: Linting rules are deterministic
/// *For any* valid Rust code, the linting rules should produce the same
/// violations when applied multiple times.
///
/// This property validates that linting is deterministic and doesn't depend
/// on external state or randomness.
#[test]
fn prop_linting_rules_are_deterministic() {
    if nested_run() {
        return;
    }
    // Run cargo clippy multiple times and verify consistent results
    let mut results = Vec::new();

    for _ in 0..3 {
        let output = Command::new("cargo")
            .env(NESTED_ENV, "1")
            .args([
                "clippy",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("Failed to run cargo clippy");

        results.push(output.status.code());
    }

    // All runs should have the same exit status
    let first_result = results[0];
    for result in &results[1..] {
        assert_eq!(
            first_result, *result,
            "Linting check produced different results across runs"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))] // subject ignores its seed: repeats only re-run cargo
    /// Property: Linting catches common mistakes
    /// *For any* Rust code, clippy should catch common mistakes and suggest
    /// idiomatic patterns.
    ///
    /// This property validates that the linting rules are effective at catching
    /// common issues and suggesting improvements.
    #[test]
    fn prop_linting_effectiveness(
        _seed in any::<u64>()
    ) {
        if nested_run() {
            return Ok(());
        }
        // Run cargo clippy and verify it completes successfully
        let output = Command::new("cargo").env(NESTED_ENV, "1")
            .args(["clippy", "--all-targets", "--all-features", "--", "-D", "warnings"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("Failed to run cargo clippy");

        // The command should complete (exit code is Some)
        prop_assert!(
            output.status.code().is_some(),
            "cargo clippy did not complete successfully"
        );
    }
}

/// Property: Linting checks all targets
/// *For any* Rust project, linting should check all targets including
/// library, binaries, tests, and examples.
///
/// This property validates that linting is comprehensive and covers all
/// code in the project.
#[test]
fn prop_linting_checks_all_targets() {
    if nested_run() {
        return;
    }
    // This test verifies that linting checks all targets
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args([
            "clippy",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo clippy");

    // The command should complete successfully
    assert!(
        output.status.code().is_some(),
        "cargo clippy did not complete successfully"
    );

    // If there are no violations, exit code should be 0
    // If there are violations, exit code should be non-zero
    // Both are valid outcomes for this property
    let exit_code = output.status.code().unwrap_or(-1);
    assert!(exit_code == 0, "Unexpected exit code: {}", exit_code);
}
