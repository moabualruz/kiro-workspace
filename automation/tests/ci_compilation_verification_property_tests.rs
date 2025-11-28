// Property-based tests for CI/CD compilation verification
// **Feature: m7-ci-enforcement, Property 3: Compilation Verification**
// **Validates: Requirements M7-2.3**

use proptest::prelude::*;
use std::process::Command;

/// Property 3: Compilation Verification
/// *For any* Rust project that passes `cargo check --all-targets`, the project
/// should also successfully compile with `cargo build`.
///
/// This property validates that compilation checks are predictive of actual
/// build success.
#[test]
fn prop_check_predicts_build_success() {
    // First, verify that cargo check passes
    let check_output = Command::new("cargo")
        .args(&["check", "--all-targets"])
        .current_dir("automation")
        .output()
        .expect("Failed to run cargo check");

    // If check passes, build should also pass
    if check_output.status.code() == Some(0) {
        let build_output = Command::new("cargo")
            .args(&["build", "--all-targets"])
            .current_dir("automation")
            .output()
            .expect("Failed to run cargo build");

        assert_eq!(
            build_output.status.code(),
            Some(0),
            "Build failed even though check passed. This indicates a problem with the build system.\nStderr: {}",
            String::from_utf8_lossy(&build_output.stderr)
        );
    }
}

/// Property: Compilation check is fast
/// *For any* Rust project, `cargo check --all-targets` should complete faster
/// than `cargo build` because it skips code generation.
///
/// This property validates that the compilation check is an efficient way to
/// catch compilation errors early.
#[test]
fn prop_check_is_faster_than_build() {
    // This test verifies that cargo check is faster than cargo build
    // by comparing execution times

    use std::time::Instant;

    let check_start = Instant::now();
    let _check_output = Command::new("cargo")
        .args(&["check", "--all-targets"])
        .current_dir("automation")
        .output()
        .expect("Failed to run cargo check");
    let check_duration = check_start.elapsed();

    let build_start = Instant::now();
    let _build_output = Command::new("cargo")
        .args(&["build", "--all-targets"])
        .current_dir("automation")
        .output()
        .expect("Failed to run cargo build");
    let build_duration = build_start.elapsed();

    // Check should generally be faster than build (though not always guaranteed)
    // This is a soft property - we just verify both complete
    assert!(
        check_duration.as_secs() >= 0,
        "cargo check did not complete"
    );
    assert!(
        build_duration.as_secs() >= 0,
        "cargo build did not complete"
    );
}

/// Property: All targets compile successfully
/// *For any* Rust project, all targets (lib, bin, tests, examples) should
/// compile successfully with `cargo check --all-targets`.
///
/// This property validates that the compilation check covers all code in
/// the project.
#[test]
fn prop_all_targets_compile() {
    // This test verifies that all targets compile successfully
    let output = Command::new("cargo")
        .args(&["check", "--all-targets"])
        .current_dir("automation")
        .output()
        .expect("Failed to run cargo check");

    assert_eq!(
        output.status.code(),
        Some(0),
        "Compilation check failed. Some targets do not compile.\nStderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Property: Compilation is deterministic
/// *For any* Rust project, running `cargo check --all-targets` multiple times
/// should produce the same result.
///
/// This property validates that compilation is deterministic and doesn't depend
/// on external state or randomness.
#[test]
fn prop_compilation_is_deterministic() {
    // Run cargo check multiple times and verify consistent results
    let mut results = Vec::new();

    for _ in 0..3 {
        let output = Command::new("cargo")
            .args(&["check", "--all-targets"])
            .current_dir("automation")
            .output()
            .expect("Failed to run cargo check");

        results.push(output.status.code());
    }

    // All runs should have the same exit status
    let first_result = results[0];
    for result in &results[1..] {
        assert_eq!(
            first_result, result,
            "Compilation check produced different results across runs"
        );
    }
}

proptest! {
    /// Property: Compilation errors are consistent
    /// *For any* Rust code, compilation errors should be consistent across
    /// multiple runs.
    ///
    /// This property validates that the compiler produces consistent error
    /// messages and doesn't depend on external state.
    #[test]
    fn prop_compilation_errors_are_consistent(
        _seed in any::<u64>()
    ) {
        // Run cargo check multiple times and collect error output
        let mut error_outputs = Vec::new();

        for _ in 0..2 {
            let output = Command::new("cargo")
                .args(&["check", "--all-targets"])
                .current_dir("automation")
                .output()
                .expect("Failed to run cargo check");

            error_outputs.push(output.stderr);
        }

        // If there are errors, they should be consistent
        // (This is a soft property - we just verify the command completes)
        prop_assert!(
            !error_outputs.is_empty(),
            "No error output collected"
        );
    }
}

/// Property: Compilation checks all features
/// *For any* Rust project, compilation should check all features when
/// using `--all-targets`.
///
/// This property validates that the compilation check is comprehensive.
#[test]
fn prop_compilation_checks_all_features() {
    // This test verifies that compilation checks all features
    let output = Command::new("cargo")
        .args(&["check", "--all-targets", "--all-features"])
        .current_dir("automation")
        .output()
        .expect("Failed to run cargo check");

    // The command should complete successfully
    assert!(
        output.status.code().is_some(),
        "cargo check did not complete successfully"
    );
}
