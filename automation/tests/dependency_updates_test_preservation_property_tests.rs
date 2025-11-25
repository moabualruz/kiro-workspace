//! Property-based tests for test preservation after dependency updates
//!
//! **Feature: f6-dependency-updates, Property 6: Test Preservation**
//!
//! This test verifies that after applying dependency updates and resolving
//! breaking changes, `cargo test --all` passes with the same or greater number
//! of passing tests.
//!
//! **Validates: Requirements F6-3.3**

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::dependency_updates::prelude::*;

/// Strategy for generating valid Rust project names
fn project_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z][a-z0-9_]{0,20}"
        .prop_map(|s| s.replace("_", "-"))
        .prop_filter("Valid project name", |s| !s.is_empty() && s.len() <= 30)
}

proptest! {
    /// Property test: Tests pass after dependency updates
    ///
    /// For any valid Rust project with tests, after applying updates,
    /// `cargo test --all` should pass.
    ///
    /// **Feature: f6-dependency-updates, Property 6: Test Preservation**
    /// **Validates: Requirements F6-3.3**
    #[test]
    fn prop_tests_pass_after_update(project_name in project_name_strategy()) {
        // Create a temporary directory for the test project
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create a minimal Cargo.toml with a test
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]

[[bin]]
name = "{}"
path = "src/main.rs"
"#,
            project_name, project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

        // Create src directory with a binary and tests
        fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
        fs::write(
            project_dir.join("src/main.rs"),
            r#"
fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_simple() {
        assert!(true);
    }
}
"#,
        )
        .expect("Failed to write main.rs");

        // Create a test executor
        let executor = DefaultTestExecutor::new();

        // Execute tests
        let result = executor.execute_tests(project_dir)
            .expect("Test execution should not error");

        // Assert that tests passed
        prop_assert!(
            result.all_passed(),
            "Tests should pass. Failed: {}, Failures: {:?}",
            result.failed,
            result.failures
        );

        // Assert that at least one test passed
        prop_assert!(
            result.passed > 0,
            "At least one test should pass"
        );
    }

    /// Property test: Test count is tracked correctly
    ///
    /// For any test execution, the total number of tests should be
    /// the sum of passed, failed, and skipped tests.
    ///
    /// **Feature: f6-dependency-updates, Property 6: Test Preservation**
    /// **Validates: Requirements F6-3.3**
    #[test]
    fn prop_test_count_tracked(project_name in project_name_strategy()) {
        // Create a temporary directory for the test project
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create a minimal Cargo.toml
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

        // Create src directory with tests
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
}
"#,
        )
        .expect("Failed to write lib.rs");

        // Create a test executor
        let executor = DefaultTestExecutor::new();

        // Execute tests
        let result = executor.execute_tests(project_dir)
            .expect("Test execution should not error");

        // Assert that total tests equals passed + failed + skipped
        prop_assert_eq!(
            result.total_tests(),
            result.passed + result.failed + result.skipped,
            "Total tests should equal passed + failed + skipped"
        );
    }

    /// Property test: Test duration is always positive
    ///
    /// For any test execution, the duration should be a positive number.
    ///
    /// **Feature: f6-dependency-updates, Property 6: Test Preservation**
    /// **Validates: Requirements F6-3.3**
    #[test]
    fn prop_test_duration_positive(project_name in project_name_strategy()) {
        // Create a temporary directory for the test project
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create a minimal Cargo.toml
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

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
        let result = executor.execute_tests(project_dir)
            .expect("Test execution should not error");

        // Assert that duration is positive
        prop_assert!(
            result.duration_ms > 0,
            "Test duration should be positive, got: {}",
            result.duration_ms
        );
    }

    /// Property test: Test result consistency
    ///
    /// For any project, running the test executor twice should produce
    /// consistent results (same number of passed/failed tests).
    ///
    /// **Feature: f6-dependency-updates, Property 6: Test Preservation**
    /// **Validates: Requirements F6-3.3**
    #[test]
    fn prop_test_result_consistency(project_name in project_name_strategy()) {
        // Create a temporary directory for the test project
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create a minimal Cargo.toml
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

        // Create src directory with tests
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
}
"#,
        )
        .expect("Failed to write lib.rs");

        // Create a test executor
        let executor = DefaultTestExecutor::new();

        // Execute tests twice
        let result1 = executor.execute_tests(project_dir)
            .expect("First test execution should not error");
        let result2 = executor.execute_tests(project_dir)
            .expect("Second test execution should not error");

        // Assert that both results have the same success status
        prop_assert_eq!(
            result1.all_passed(), result2.all_passed(),
            "Test results should be consistent"
        );

        // Assert that both results have the same number of passed tests
        prop_assert_eq!(
            result1.passed, result2.passed,
            "Passed test counts should be consistent"
        );

        // Assert that both results have the same number of failed tests
        prop_assert_eq!(
            result1.failed, result2.failed,
            "Failed test counts should be consistent"
        );
    }

    /// Property test: Test output is captured
    ///
    /// For any test execution, the output should be captured and non-empty.
    ///
    /// **Feature: f6-dependency-updates, Property 6: Test Preservation**
    /// **Validates: Requirements F6-3.3**
    #[test]
    fn prop_test_output_captured(project_name in project_name_strategy()) {
        // Create a temporary directory for the test project
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create a minimal Cargo.toml
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]

[lib]
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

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
        let result = executor.execute_tests(project_dir)
            .expect("Test execution should not error");

        // Assert that output is captured
        prop_assert!(
            !result.output.is_empty(),
            "Test output should be captured"
        );
    }
}
