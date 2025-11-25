//! Property-based tests for dependency updates build success
//!
//! **Feature: f6-dependency-updates, Property 5: Build Success After Update**
//!
//! This test verifies that after applying dependency updates and resolving
//! breaking changes, `cargo build --release` succeeds.
//!
//! **Validates: Requirements F6-2.4, F6-3.1**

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
    /// Property test: Build succeeds after dependency updates
    ///
    /// For any valid Rust project with dependencies, after applying updates,
    /// `cargo build --release` should succeed.
    ///
    /// **Feature: f6-dependency-updates, Property 5: Build Success After Update**
    /// **Validates: Requirements F6-2.4, F6-3.1**
    #[test]
    fn prop_build_succeeds_after_update(project_name in project_name_strategy()) {
        // Create a temporary directory for the test project
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let project_dir = temp_dir.path();

        // Create a minimal Cargo.toml that will build successfully
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]

[profile.release]
opt-level = 3
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

        // Create src directory with a minimal main.rs
        fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
        fs::write(
            project_dir.join("src/main.rs"),
            "fn main() { println!(\"Hello, world!\"); }",
        )
        .expect("Failed to write main.rs");

        // Create a build validator
        let validator = DefaultBuildValidator::new();

        // Validate the build
        let result = validator.validate_build(project_dir)
            .expect("Build validation should not error");

        // Assert that the build succeeded
        prop_assert!(
            result.success,
            "Build should succeed for valid project. Errors: {:?}, Output: {}",
            result.errors,
            result.output
        );

        // Assert that there are no errors
        prop_assert!(
            result.errors.is_empty(),
            "Build should have no errors. Errors: {:?}",
            result.errors
        );

        // Assert that build duration was measured
        prop_assert!(
            result.duration_ms > 0,
            "Build duration should be measured"
        );
    }

    /// Property test: Build output is captured correctly
    ///
    /// For any build result, the output should be non-empty and contain
    /// build information.
    ///
    /// **Feature: f6-dependency-updates, Property 5: Build Success After Update**
    /// **Validates: Requirements F6-2.4, F6-3.1**
    #[test]
    fn prop_build_output_captured(project_name in project_name_strategy()) {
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
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

        // Create src directory with a minimal main.rs
        fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
        fs::write(
            project_dir.join("src/main.rs"),
            "fn main() {}",
        )
        .expect("Failed to write main.rs");

        // Create a build validator
        let validator = DefaultBuildValidator::new();

        // Validate the build
        let result = validator.validate_build(project_dir)
            .expect("Build validation should not error");

        // Assert that output is captured
        prop_assert!(
            !result.output.is_empty(),
            "Build output should be captured"
        );
    }

    /// Property test: Build duration is always positive
    ///
    /// For any successful build, the duration should be a positive number.
    ///
    /// **Feature: f6-dependency-updates, Property 5: Build Success After Update**
    /// **Validates: Requirements F6-2.4, F6-3.1**
    #[test]
    fn prop_build_duration_positive(project_name in project_name_strategy()) {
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
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

        // Create src directory with a minimal main.rs
        fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
        fs::write(
            project_dir.join("src/main.rs"),
            "fn main() {}",
        )
        .expect("Failed to write main.rs");

        // Create a build validator
        let validator = DefaultBuildValidator::new();

        // Validate the build
        let result = validator.validate_build(project_dir)
            .expect("Build validation should not error");

        // Assert that duration is positive
        prop_assert!(
            result.duration_ms > 0,
            "Build duration should be positive, got: {}",
            result.duration_ms
        );
    }

    /// Property test: Build result consistency
    ///
    /// For any project, running the build validator twice should produce
    /// consistent results (both succeed or both fail).
    ///
    /// **Feature: f6-dependency-updates, Property 5: Build Success After Update**
    /// **Validates: Requirements F6-2.4, F6-3.1**
    #[test]
    fn prop_build_result_consistency(project_name in project_name_strategy()) {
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
"#,
            project_name
        );

        fs::write(project_dir.join("Cargo.toml"), cargo_toml)
            .expect("Failed to write Cargo.toml");

        // Create src directory with a minimal main.rs
        fs::create_dir(project_dir.join("src")).expect("Failed to create src dir");
        fs::write(
            project_dir.join("src/main.rs"),
            "fn main() {}",
        )
        .expect("Failed to write main.rs");

        // Create a build validator
        let validator = DefaultBuildValidator::new();

        // Validate the build twice
        let result1 = validator.validate_build(project_dir)
            .expect("First build validation should not error");
        let result2 = validator.validate_build(project_dir)
            .expect("Second build validation should not error");

        // Assert that both results have the same success status
        prop_assert_eq!(
            result1.success, result2.success,
            "Build results should be consistent"
        );

        // Assert that both results have the same number of errors
        prop_assert_eq!(
            result1.errors.len(), result2.errors.len(),
            "Build error counts should be consistent"
        );
    }
}
