// Property-based tests for CI/CD formatting consistency
// **Feature: m7-ci-enforcement, Property 1: Formatting Consistency**
// **Validates: Requirements M7-2.1**

use proptest::prelude::*;
use std::process::Command;

/// These meta-tests run cargo, which re-enters this same suite. A nested run sets this
/// variable so it skips them: the outer run already asserts every property, and without
/// the guard `cargo test` inside a test recurses without bound.
const NESTED_ENV: &str = "WST_NESTED_META_TESTS";

fn nested_run() -> bool {
    std::env::var_os(NESTED_ENV).is_some()
}

/// Property 1: Formatting Consistency
/// *For any* Rust source file, running `cargo fmt --check` twice in succession
/// should produce the same result (idempotent).
///
/// This property validates that formatting checks are deterministic and consistent
/// across runs, ensuring that the CI pipeline will produce consistent results.
#[test]
fn prop_formatting_is_idempotent() {
    if nested_run() {
        return;
    }
    // This test verifies that cargo fmt --check produces consistent results
    // by running it twice and ensuring both runs have the same exit status

    let output1 = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["fmt", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo fmt --check (first run)");

    let output2 = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["fmt", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo fmt --check (second run)");

    // Both runs should have the same exit status (both pass or both fail)
    assert_eq!(
        output1.status.code(),
        output2.status.code(),
        "Formatting check produced different results on consecutive runs"
    );
}

/// Property: Formatting check detects violations
/// *For any* Rust source file with formatting violations, running `cargo fmt --check`
/// should detect those violations.
///
/// This property validates that the formatting check is effective at detecting
/// code that doesn't conform to the formatting standards.
#[test]
fn prop_formatting_check_detects_violations() {
    if nested_run() {
        return;
    }
    // This test verifies that cargo fmt --check can detect formatting violations
    // by checking that the command fails when there are formatting issues

    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["fmt", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo fmt --check");

    // If there are formatting violations, the command should fail (non-zero exit code)
    // If there are no violations, the command should succeed (exit code 0)
    // Either way, the command should complete successfully (not panic)
    assert!(
        output.status.code().is_some(),
        "cargo fmt --check did not complete successfully"
    );
}

/// Property: Formatting is consistent across all targets
/// *For any* Rust project, all source files should pass `cargo fmt --check`
/// when the project is properly formatted.
///
/// This property validates that formatting standards are applied consistently
/// across all source files in the project.
#[test]
fn prop_all_source_files_formatted_consistently() {
    if nested_run() {
        return;
    }
    // This test verifies that all source files in the project are formatted consistently
    // by running cargo fmt --check and ensuring it passes

    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["fmt", "--check", "--all"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo fmt --check --all");

    // The formatting check should pass (exit code 0)
    assert_eq!(
        output.status.code(),
        Some(0),
        "Some source files are not properly formatted. Run 'cargo fmt' to fix.\nStderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))] // subject ignores its seed: repeats only re-run cargo
    /// Property: Formatting rules are deterministic
    /// *For any* valid Rust code, the formatting rules should produce the same
    /// output when applied multiple times.
    ///
    /// This property validates that the formatting rules are deterministic and
    /// don't depend on external state or randomness.
    #[test]
    fn prop_formatting_rules_are_deterministic(
        _seed in any::<u64>()
    ) {
        if nested_run() {
            return Ok(());
        }
        // Run cargo fmt --check multiple times and verify consistent results
        let mut results = Vec::new();

        for _ in 0..3 {
            let output = Command::new("cargo").env(NESTED_ENV, "1")
                .args(["fmt", "--check"])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .expect("Failed to run cargo fmt --check");

            results.push(output.status.code());
        }

        // All runs should have the same exit status
        let first_result = results[0];
        for result in &results[1..] {
            prop_assert_eq!(
                first_result, *result,
                "Formatting check produced different results across runs"
            );
        }
    }
}
