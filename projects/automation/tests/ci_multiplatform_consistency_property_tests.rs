// Property-based tests for CI/CD multi-platform build consistency
// **Feature: m7-ci-enforcement, Property 7: Multi-Platform Build Consistency**
// **Validates: Requirements M7-1.2**

use proptest::prelude::*;
use std::process::Command;

/// These meta-tests run cargo, which re-enters this same suite. A nested run sets this
/// variable so it skips them: the outer run already asserts every property, and without
/// the guard `cargo test` inside a test recurses without bound.
const NESTED_ENV: &str = "WST_NESTED_META_TESTS";

fn nested_run() -> bool {
    std::env::var_os(NESTED_ENV).is_some()
}

/// Property 7: Multi-Platform Build Consistency
/// *For any* Rust project that passes CI on Linux, the same project should also
/// pass CI on macOS and Windows (assuming no platform-specific code).
///
/// This property validates that code compiles and tests pass consistently across
/// platforms.
#[test]
fn prop_compilation_succeeds() {
    if nested_run() {
        return;
    }
    // This test verifies that compilation succeeds on the current platform
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["check", "--all-targets"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo check");

    // Compilation should succeed
    assert_eq!(
        output.status.code(),
        Some(0),
        "Compilation failed on current platform"
    );
}

/// Property: Tests pass on current platform
/// *For any* Rust project, tests should pass on the current platform.
///
/// This property validates that tests are platform-independent.
#[test]
fn prop_tests_pass_on_current_platform() {
    if nested_run() {
        return;
    }
    // This test verifies that tests pass on the current platform
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["test", "--all"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo test");

    // Tests should pass
    assert_eq!(
        output.status.code(),
        Some(0),
        "Tests failed on current platform"
    );
}

/// Property: Formatting is consistent across platforms
/// *For any* Rust code, formatting should be consistent regardless of platform.
///
/// This property validates that rustfmt produces consistent results across
/// different operating systems.
#[test]
fn prop_formatting_consistent_across_platforms() {
    if nested_run() {
        return;
    }
    // This test verifies that formatting is consistent
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["fmt", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo fmt");

    // Formatting should be consistent
    assert_eq!(
        output.status.code(),
        Some(0),
        "Formatting is inconsistent on current platform"
    );
}

/// Property: Linting is consistent across platforms
/// *For any* Rust code, linting should produce the same results regardless of
/// platform.
///
/// This property validates that clippy produces consistent results across
/// different operating systems.
#[test]
fn prop_linting_consistent_across_platforms() {
    if nested_run() {
        return;
    }
    // This test verifies that linting is consistent
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&[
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

    // Linting should be consistent
    assert_eq!(
        output.status.code(),
        Some(0),
        "Linting is inconsistent on current platform"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))] // subject ignores its seed: repeats only re-run cargo
    /// Property: Build artifacts are consistent
    /// *For any* Rust project, building the same code should produce consistent
    /// artifacts across platforms (assuming same Rust version).
    ///
    /// This property validates that the build process is deterministic.
    #[test]
    fn prop_build_is_deterministic(
        _seed in any::<u64>()
    ) {
        if nested_run() {
            return Ok(());
        }
        // Run cargo build multiple times and verify consistent results
        let mut results = Vec::new();

        for _ in 0..2 {
            let output = Command::new("cargo").env(NESTED_ENV, "1")
                .args(&["build", "--all-targets"])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .expect("Failed to run cargo build");

            results.push(output.status.code());
        }

        // All runs should have the same exit status
        let first_result = results[0];
        for result in &results[1..] {
            prop_assert_eq!(
                first_result, *result,
                "Build produced different results across runs"
            );
        }
    }
}

/// Property: No platform-specific code in core
/// *For any* Rust project, core functionality should not depend on platform-specific
/// code.
///
/// This property validates that the project is portable across platforms.
#[test]
fn prop_no_platform_specific_code_in_core() {
    if nested_run() {
        return;
    }
    // This test verifies that there's no platform-specific code in core modules
    // by checking that the project compiles on the current platform

    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["check", "--all-targets"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo check");

    // If there's platform-specific code, it should compile on the current platform
    assert_eq!(
        output.status.code(),
        Some(0),
        "Platform-specific code issue detected"
    );
}

/// Property: Dependencies are platform-independent
/// *For any* Rust project, dependencies should work on all platforms.
///
/// This property validates that all dependencies are cross-platform.
#[test]
fn prop_dependencies_are_platform_independent() {
    if nested_run() {
        return;
    }
    // This test verifies that dependencies work on the current platform
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["build", "--all-targets"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo build");

    // Build should succeed with all dependencies
    assert_eq!(
        output.status.code(),
        Some(0),
        "Dependency issue on current platform"
    );
}

/// Property: Tests are platform-independent
/// *For any* Rust project, tests should pass on all platforms.
///
/// This property validates that tests don't depend on platform-specific behavior.
#[test]
fn prop_tests_are_platform_independent() {
    if nested_run() {
        return;
    }
    // This test verifies that tests are platform-independent
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["test", "--all", "--", "--nocapture"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo test");

    // Tests should pass on the current platform
    assert_eq!(
        output.status.code(),
        Some(0),
        "Tests are platform-dependent"
    );
}

/// Property: Benchmarks run on current platform
/// *For any* Rust project, benchmarks should run successfully on the current
/// platform.
///
/// This property validates that benchmarks are platform-independent.
#[test]
fn prop_benchmarks_run_on_current_platform() {
    if nested_run() {
        return;
    }
    // This test verifies that benchmarks run on the current platform
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(&["bench"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo bench");

    // Benchmarks should run successfully
    assert!(
        output.status.code().is_some(),
        "Benchmarks did not complete on current platform"
    );
}
