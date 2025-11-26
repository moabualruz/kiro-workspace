//! Unit tests for test executor
//!
//! Tests for the TestExecutor trait and DefaultTestExecutor implementation.
//! These tests verify successful test execution, failure detection, test count
//! tracking, and duration measurement.
//!
//! **Feature: f6-dependency-updates, Property 6: Test Preservation**
//! **Validates: Requirements F6-3.3, F6-3.4**

use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::dependency_updates::prelude::*;

#[test]
fn test_successful_test_execution() {
    // Create a temporary directory for the test project
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"[package]
name = "test-project"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    // Create src directory with a passing test
    fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
    fs::write(
        project_dir.join("src/lib.rs"),
        r#"
#[cfg(test)]
mod tests {
    #[test]
    fn test_addition() {
        assert_eq!(2 + 2, 4);
    }
}
"#,
    )
    .expect("Failed to write lib.rs");

    // Create a test executor
    let executor = DefaultTestExecutor::new();

    // Execute tests
    let result = executor
        .execute_tests(project_dir)
        .expect("Test execution should succeed");

    // Verify the result
    assert!(result.all_passed(), "All tests should pass");
    assert!(result.passed > 0, "At least one test should pass");
    assert_eq!(result.failed, 0, "No tests should fail");
}

#[test]
fn test_failure_detection_and_reporting() {
    // Create a temporary directory for the test project
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"[package]
name = "test-project-fail"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    // Create src directory with a failing test
    fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
    fs::write(
        project_dir.join("src/lib.rs"),
        r#"
#[cfg(test)]
mod tests {
    #[test]
    fn test_failure() {
        assert_eq!(2 + 2, 5, "This test should fail");
    }
}
"#,
    )
    .expect("Failed to write lib.rs");

    // Create a test executor
    let executor = DefaultTestExecutor::new();

    // Execute tests
    let result = executor
        .execute_tests(project_dir)
        .expect("Test execution should complete");

    // Verify the result
    assert!(!result.all_passed(), "Tests should fail");
    assert!(result.failed > 0, "At least one test should fail");
}

#[test]
fn test_test_count_tracking() {
    // Create a temporary directory for the test project
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"[package]
name = "test-project-count"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    // Create src directory with multiple tests
    fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
    fs::write(
        project_dir.join("src/lib.rs"),
        r#"
#[cfg(test)]
mod tests {
    #[test]
    fn test_one() {
        assert!(true);
    }

    #[test]
    fn test_two() {
        assert!(true);
    }

    #[test]
    fn test_three() {
        assert!(true);
    }
}
"#,
    )
    .expect("Failed to write lib.rs");

    // Create a test executor
    let executor = DefaultTestExecutor::new();

    // Execute tests
    let result = executor
        .execute_tests(project_dir)
        .expect("Test execution should succeed");

    // Verify the result
    assert!(result.passed >= 3, "At least 3 tests should pass");
    assert_eq!(
        result.total_tests(),
        result.passed + result.failed + result.skipped
    );
}

#[test]
fn test_duration_measurement() {
    // Create a temporary directory for the test project
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let project_dir = temp_dir.path();

    // Create a minimal Cargo.toml
    let cargo_toml = r#"[package]
name = "test-project-duration"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#;

    fs::write(project_dir.join("Cargo.toml"), cargo_toml).expect("Failed to write Cargo.toml");

    // Create src directory with a test
    fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
    fs::write(
        project_dir.join("src/lib.rs"),
        r#"
#[cfg(test)]
mod tests {
    #[test]
    fn test_simple() {
        assert!(true);
    }
}
"#,
    )
    .expect("Failed to write lib.rs");

    // Create a test executor
    let executor = DefaultTestExecutor::new();

    // Execute tests
    let result = executor
        .execute_tests(project_dir)
        .expect("Test execution should succeed");

    // Verify the result
    assert!(
        result.duration_ms > 0,
        "Duration should be measured and positive"
    );
}

#[test]
fn test_result_creation_success() {
    let result = TestResult::success(5, 0, 1000, "All tests passed".to_string());
    assert_eq!(result.passed, 5);
    assert_eq!(result.failed, 0);
    assert_eq!(result.skipped, 0);
    assert_eq!(result.duration_ms, 1000);
    assert!(result.all_passed());
    assert_eq!(result.total_tests(), 5);
}

#[test]
fn test_result_creation_failure() {
    let failures = vec!["test_foo failed".to_string()];
    let result = TestResult::failure(
        4,
        1,
        0,
        failures.clone(),
        1000,
        "Some tests failed".to_string(),
    );
    assert_eq!(result.passed, 4);
    assert_eq!(result.failed, 1);
    assert_eq!(result.skipped, 0);
    assert_eq!(result.duration_ms, 1000);
    assert!(!result.all_passed());
    assert_eq!(result.total_tests(), 5);
    assert_eq!(result.failures, failures);
}

#[test]
fn test_result_with_skipped_tests() {
    let result = TestResult::success(3, 2, 1000, "Tests completed".to_string());
    assert_eq!(result.passed, 3);
    assert_eq!(result.skipped, 2);
    assert_eq!(result.total_tests(), 5);
}

#[test]
fn test_result_add_failure() {
    let mut result = TestResult::success(5, 0, 1000, "".to_string());
    result.add_failure("test_bar failed".to_string());
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0], "test_bar failed");
}

#[test]
fn test_parse_test_output_success() {
    let output = r#"
running 3 tests

test test_one ... ok
test test_two ... ok
test test_three ... ok

test result: ok. 3 passed; 0 failed; 0 skipped; 0 measured; 0 filtered out
"#;
    let (passed, failed, skipped, failures) = DefaultTestExecutor::parse_test_output(output);
    assert_eq!(passed, 3);
    assert_eq!(failed, 0);
    assert_eq!(skipped, 0);
    assert!(failures.is_empty());
}

#[test]
fn test_parse_test_output_with_failures() {
    let output = r#"
running 2 tests

test test_one ... ok
test test_two ... FAILED

failures:

---- test_two stdout ----
thread 'test_two' panicked at 'assertion failed'

test result: ok. 1 passed; 1 failed; 0 skipped; 0 measured; 0 filtered out
"#;
    let (passed, failed, skipped, failures) = DefaultTestExecutor::parse_test_output(output);
    assert_eq!(passed, 1);
    assert_eq!(failed, 1);
    assert_eq!(skipped, 0);
    assert!(!failures.is_empty());
}

#[test]
fn test_parse_test_output_with_skipped() {
    let output = r#"
running 3 tests

test test_one ... ok
test test_two ... ignored
test test_three ... ok

test result: ok. 2 passed; 0 failed; 1 skipped; 0 measured; 0 filtered out
"#;
    let (passed, failed, skipped, _failures) = DefaultTestExecutor::parse_test_output(output);
    assert_eq!(passed, 2);
    assert_eq!(failed, 0);
    assert_eq!(skipped, 1);
}

#[test]
fn test_parse_test_output_empty() {
    let output = "";
    let (passed, failed, skipped, failures) = DefaultTestExecutor::parse_test_output(output);
    assert_eq!(passed, 0);
    assert_eq!(failed, 0);
    assert_eq!(skipped, 0);
    assert!(failures.is_empty());
}

#[test]
fn test_default_test_executor_creation() {
    let _executor = DefaultTestExecutor::default();
    let _executor2 = DefaultTestExecutor::new();
    // Just verify they can be created without panicking
}

#[test]
fn test_result_total_tests_calculation() {
    let result = TestResult::success(5, 2, 1000, "".to_string());
    assert_eq!(result.total_tests(), 7);

    let result_with_failures = TestResult::failure(4, 1, 1, vec![], 1000, "".to_string());
    assert_eq!(result_with_failures.total_tests(), 6);
}

#[test]
fn test_result_all_passed_true() {
    let result = TestResult::success(10, 0, 5000, "".to_string());
    assert!(result.all_passed());
}

#[test]
fn test_result_all_passed_false() {
    let result = TestResult::failure(9, 1, 0, vec![], 5000, "".to_string());
    assert!(!result.all_passed());
}

#[test]
fn test_parse_test_output_complex() {
    let output = r#"
running 5 tests

test test_one ... ok
test test_two ... ok
test test_three ... FAILED
test test_four ... ok
test test_five ... ignored

failures:

---- test_three stdout ----
thread 'test_three' panicked at 'expected 5, got 4'

test result: ok. 3 passed; 1 failed; 1 skipped; 0 measured; 0 filtered out
"#;
    let (passed, failed, skipped, failures) = DefaultTestExecutor::parse_test_output(output);
    assert_eq!(passed, 3);
    assert_eq!(failed, 1);
    assert_eq!(skipped, 1);
    assert!(!failures.is_empty());
}
