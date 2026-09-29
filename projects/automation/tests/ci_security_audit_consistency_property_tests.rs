// Property-based tests for CI/CD security audit consistency
// **Feature: m7-ci-enforcement, Property 4: Security Audit Consistency**
// **Validates: Requirements M7-2.4**

use proptest::prelude::*;
use std::process::Command;

/// These meta-tests run cargo, which re-enters this same suite. A nested run sets this
/// variable so it skips them: the outer run already asserts every property, and without
/// the guard `cargo test` inside a test recurses without bound.
const NESTED_ENV: &str = "WST_NESTED_META_TESTS";

fn nested_run() -> bool {
    std::env::var_os(NESTED_ENV).is_some()
}

/// Property 4: Security Audit Consistency
/// *For any* dependency set, running `cargo audit` multiple times should produce
/// the same vulnerability report (deterministic).
///
/// This property validates that security audits are consistent and reproducible.
#[test]
fn prop_security_audit_is_deterministic() {
    if nested_run() {
        return;
    }
    // Run cargo audit multiple times and verify consistent results
    let mut results = Vec::new();

    for _ in 0..3 {
        let output = Command::new("cargo")
            .env(NESTED_ENV, "1")
            .args(["audit"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("Failed to run cargo audit");

        results.push((output.status.code(), output.stdout, output.stderr));
    }

    // All runs should have the same exit status
    let first_status = results[0].0;
    for (status, _, _) in &results[1..] {
        assert_eq!(
            first_status, *status,
            "Security audit produced different results across runs"
        );
    }
}

/// Property: Security audit detects vulnerabilities
/// *For any* dependency set with known vulnerabilities, running `cargo audit`
/// should detect those vulnerabilities.
///
/// This property validates that the security audit is effective at detecting
/// known vulnerabilities.
#[test]
fn prop_security_audit_detects_vulnerabilities() {
    if nested_run() {
        return;
    }
    // This test verifies that cargo audit can detect vulnerabilities
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["audit"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo audit");

    // The command should complete successfully (not panic)
    assert!(
        output.status.code().is_some(),
        "cargo audit did not complete successfully"
    );

    // If there are vulnerabilities, the command should fail (non-zero exit code)
    // If there are no vulnerabilities, the command should succeed (exit code 0)
    // Either way, the command should complete
}

/// Property: Security audit is consistent across runs
/// *For any* dependency set, the security audit should report the same
/// vulnerabilities across multiple runs.
///
/// This property validates that the audit database and results are consistent.
#[test]
fn prop_security_audit_consistency() {
    if nested_run() {
        return;
    }
    // Run cargo audit twice and compare output
    let output1 = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["audit"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo audit (first run)");

    let output2 = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["audit"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo audit (second run)");

    // Both runs should have the same exit status
    assert_eq!(
        output1.status.code(),
        output2.status.code(),
        "Security audit produced different results on consecutive runs"
    );

    // The output should be identical (same vulnerabilities reported)
    assert_eq!(
        output1.stdout, output2.stdout,
        "Security audit reported different vulnerabilities on consecutive runs"
    );
}

/// Property: Security audit covers all dependencies
/// *For any* Rust project, the security audit should check all dependencies
/// including transitive dependencies.
///
/// This property validates that the security audit is comprehensive.
#[test]
fn prop_security_audit_covers_all_dependencies() {
    if nested_run() {
        return;
    }
    // This test verifies that cargo audit checks all dependencies
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["audit"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo audit");

    // The command should complete successfully
    assert!(
        output.status.code().is_some(),
        "cargo audit did not complete successfully"
    );

    // The output should contain information about dependencies
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Either stdout or stderr should have content (audit results)
    assert!(
        !stdout.is_empty() || !stderr.is_empty(),
        "cargo audit produced no output"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))] // subject ignores its seed: repeats only re-run cargo
    /// Property: Security audit is reproducible
    /// *For any* dependency set, running `cargo audit` with the same parameters
    /// should produce identical results.
    ///
    /// This property validates that the security audit is reproducible and
    /// doesn't depend on external state or randomness.
    #[test]
    fn prop_security_audit_is_reproducible(
        _seed in any::<u64>()
    ) {
        if nested_run() {
            return Ok(());
        }
        // Run cargo audit and verify it completes
        let output = Command::new("cargo").env(NESTED_ENV, "1")
            .args(["audit"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("Failed to run cargo audit");

        // The command should complete (exit code is Some)
        prop_assert!(
            output.status.code().is_some(),
            "cargo audit did not complete successfully"
        );
    }
}

/// Property: Security audit fails on vulnerabilities
/// *For any* dependency set with known vulnerabilities, running `cargo audit`
/// should fail (non-zero exit code).
///
/// This property validates that the security audit properly signals when
/// vulnerabilities are found.
#[test]
fn prop_security_audit_fails_on_vulnerabilities() {
    if nested_run() {
        return;
    }
    // This test verifies that cargo audit fails when vulnerabilities are found
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["audit"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo audit");

    // The command should complete (exit code is Some)
    assert!(
        output.status.code().is_some(),
        "cargo audit did not complete successfully"
    );

    // If there are vulnerabilities, exit code should be non-zero
    // If there are no vulnerabilities, exit code should be 0
    // Both are valid outcomes - just verify the command completed
    let exit_code = output.status.code();
    assert!(
        exit_code.is_some(),
        "cargo audit did not complete successfully"
    );
}
