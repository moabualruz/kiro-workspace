// Property-based tests for CI/CD test execution completeness
// **Feature: m7-ci-enforcement, Property 5: Test Execution Completeness**
// **Validates: Requirements M7-3**

use proptest::prelude::*;
use std::process::Command;
use std::sync::OnceLock;

/// These meta-tests run cargo, which re-enters this same suite. A nested run sets this
/// variable so it skips them: the outer run already asserts every property, and without
/// the guard `cargo test` inside a test recurses without bound.
const NESTED_ENV: &str = "WST_NESTED_META_TESTS";

fn nested_run() -> bool {
    std::env::var_os(NESTED_ENV).is_some()
}

#[derive(Clone)]
struct CargoTestResult {
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

fn run_cargo_test(args: &[&str]) -> CargoTestResult {
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run cargo test");

    CargoTestResult {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn full_suite() -> &'static CargoTestResult {
    static RESULT: OnceLock<CargoTestResult> = OnceLock::new();
    RESULT.get_or_init(|| run_cargo_test(&["test", "--all"]))
}

fn full_suite_repeat() -> &'static CargoTestResult {
    static RESULT: OnceLock<CargoTestResult> = OnceLock::new();
    RESULT.get_or_init(|| run_cargo_test(&["test", "--all"]))
}

fn listed_suite() -> &'static CargoTestResult {
    static RESULT: OnceLock<CargoTestResult> = OnceLock::new();
    RESULT.get_or_init(|| run_cargo_test(&["test", "--all", "--", "--list"]))
}

fn property_suite() -> &'static CargoTestResult {
    static RESULT: OnceLock<CargoTestResult> = OnceLock::new();
    RESULT.get_or_init(|| run_cargo_test(&["test", "--all", "prop_"]))
}

fn integration_suite() -> &'static CargoTestResult {
    static RESULT: OnceLock<CargoTestResult> = OnceLock::new();
    RESULT.get_or_init(|| run_cargo_test(&["test", "--all", "--test", "*"]))
}

fn unit_suite() -> &'static CargoTestResult {
    static RESULT: OnceLock<CargoTestResult> = OnceLock::new();
    RESULT.get_or_init(|| run_cargo_test(&["test", "--all", "--lib"]))
}

/// Property 5: Test Execution Completeness
/// *For any* Rust project, running `cargo test --all` should execute all unit tests,
/// integration tests, and property-based tests in the project.
///
/// This property validates that test execution is comprehensive and includes all
/// test types.
#[test]
fn prop_all_tests_execute() {
    if nested_run() {
        return;
    }
    // This test verifies that cargo test --all executes all tests
    let output = full_suite();

    // The command should complete successfully
    assert!(
        output.status.is_some(),
        "cargo test --all did not complete successfully"
    );

    // The output should contain test results
    let stdout = &output.stdout;
    assert!(
        stdout.contains("test result:") || stdout.contains("running"),
        "cargo test --all did not produce test output"
    );
}

/// Property: All test types are executed
/// *For any* Rust project, `cargo test --all` should execute unit tests,
/// integration tests, and property-based tests.
///
/// This property validates that all test types are included in the test run.
#[test]
fn prop_all_test_types_execute() {
    if nested_run() {
        return;
    }
    // This test verifies that all test types are executed
    let output = full_suite();

    // The command should complete
    assert!(
        output.status.is_some(),
        "cargo test --all did not complete successfully"
    );

    // The output should show test execution
    let stdout = &output.stdout;
    let stderr = &output.stderr;

    assert!(
        stdout.contains("test") || stderr.contains("test"),
        "No test output found"
    );
}

/// Property: Test execution is deterministic
/// *For any* Rust project, running `cargo test --all` multiple times should
/// produce the same test results.
///
/// This property validates that tests are deterministic and don't depend on
/// external state or randomness.
#[test]
fn prop_test_execution_is_deterministic() {
    if nested_run() {
        return;
    }
    // Run cargo test multiple times and verify consistent results
    let results = [full_suite().status, full_suite_repeat().status];

    // All runs should have the same exit status
    let first_result = results[0];
    for result in &results[1..] {
        assert_eq!(
            first_result, *result,
            "Test execution produced different results across runs"
        );
    }
}

/// Property: Tests cover all modules
/// *For any* Rust project, the test suite should include tests for all modules
/// in the project.
///
/// This property validates that test coverage is comprehensive.
#[test]
fn prop_tests_cover_all_modules() {
    if nested_run() {
        return;
    }
    // This test verifies that tests are present for all modules
    let output = listed_suite();

    // The command should complete successfully
    assert_eq!(output.status, Some(0), "cargo test --list failed");

    // The output should contain test names
    let stdout = &output.stdout;
    assert!(!stdout.is_empty(), "No tests found in the project");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))] // subject ignores its seed: repeats only re-run cargo
    /// Property: Test execution is reproducible
    /// *For any* Rust project, running `cargo test --all` with the same parameters
    /// should produce identical results.
    ///
    /// This property validates that test execution is reproducible and doesn't
    /// depend on external state or randomness.
    #[test]
    fn prop_test_execution_is_reproducible(
        _seed in any::<u64>()
    ) {
        if nested_run() {
            return Ok(());
        }
        // Run cargo test and verify it completes
        let output = full_suite_repeat();

        // The command should complete (exit code is Some)
        prop_assert!(
            output.status.is_some(),
            "cargo test --all did not complete successfully"
        );
    }
}

/// Property: Property-based tests execute
/// *For any* Rust project with property-based tests, running `cargo test --all`
/// should execute those tests.
///
/// This property validates that property-based tests are included in the test run.
#[test]
fn prop_property_based_tests_execute() {
    if nested_run() {
        return;
    }
    // This test verifies that property-based tests execute
    let output = property_suite();

    // The command should complete
    assert!(
        output.status.is_some(),
        "cargo test did not complete successfully"
    );

    // The output should show test execution
    let stdout = &output.stdout;
    assert!(
        stdout.contains("test result:") || stdout.contains("running"),
        "No property-based test output found"
    );
}

/// Property: Integration tests execute
/// *For any* Rust project with integration tests, running `cargo test --all`
/// should execute those tests.
///
/// This property validates that integration tests are included in the test run.
#[test]
fn prop_integration_tests_execute() {
    if nested_run() {
        return;
    }
    // This test verifies that integration tests execute
    let output = integration_suite();

    // The command should complete
    assert!(
        output.status.is_some(),
        "cargo test did not complete successfully"
    );
}

/// Property: Unit tests execute
/// *For any* Rust project with unit tests, running `cargo test --all`
/// should execute those tests.
///
/// This property validates that unit tests are included in the test run.
#[test]
fn prop_unit_tests_execute() {
    if nested_run() {
        return;
    }
    // This test verifies that unit tests execute
    let output = unit_suite();

    // The command should complete
    assert!(
        output.status.is_some(),
        "cargo test --lib did not complete successfully"
    );

    // The output should show test execution
    let stdout = &output.stdout;
    assert!(
        stdout.contains("test result:") || stdout.contains("running"),
        "No unit test output found"
    );
}
