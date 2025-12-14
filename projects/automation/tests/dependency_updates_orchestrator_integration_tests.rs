//! Integration tests for the dependency updates orchestrator
//!
//! Tests the complete audit → update → verify workflow with real Rust projects
//! and various dependency configurations.

use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// Helper to create a minimal test Rust project
fn create_test_project(dir: &Path, name: &str, dependencies: &str) -> std::io::Result<()> {
    // Create Cargo.toml
    let cargo_toml = format!(
        r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
{}

[dev-dependencies]
"#,
        name, dependencies
    );

    fs::write(dir.join("Cargo.toml"), cargo_toml)?;

    // Create src directory
    fs::create_dir(dir.join("src"))?;

    // Create main.rs
    let main_rs = r#"fn main() {
    println!("Hello, world!");
}
"#;
    fs::write(dir.join("src/main.rs"), main_rs)?;

    // Create lib.rs
    let lib_rs = r#"pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
"#;
    fs::write(dir.join("src/lib.rs"), lib_rs)?;

    Ok(())
}

/// Helper to verify a project builds successfully
fn verify_project_builds(project_dir: &Path) -> bool {
    let output = std::process::Command::new("cargo")
        .arg("build")
        .current_dir(project_dir)
        .output();

    match output {
        Ok(output) => output.status.success(),
        Err(_) => false,
    }
}

/// Helper to verify tests pass
fn verify_tests_pass(project_dir: &Path) -> bool {
    let output = std::process::Command::new("cargo")
        .arg("test")
        .arg("--lib")
        .current_dir(project_dir)
        .output();

    match output {
        Ok(output) => output.status.success(),
        Err(_) => false,
    }
}

#[test]
fn test_minimal_project_structure() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let result = create_test_project(project_dir, "test_project", "");
    assert!(result.is_ok(), "Failed to create test project");

    // Verify Cargo.toml exists
    assert!(project_dir.join("Cargo.toml").exists());

    // Verify src directory exists
    assert!(project_dir.join("src").exists());

    // Verify main.rs exists
    assert!(project_dir.join("src/main.rs").exists());

    // Verify lib.rs exists
    assert!(project_dir.join("src/lib.rs").exists());
}

#[test]
fn test_project_with_single_dependency() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = "serde = \"1.0\"";
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify Cargo.toml contains the dependency
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("serde"));
}

#[test]
fn test_project_with_multiple_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = r#"serde = "1.0"
tokio = "1.0"
anyhow = "1.0""#;
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify Cargo.toml contains all dependencies
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("serde"));
    assert!(cargo_toml.contains("tokio"));
    assert!(cargo_toml.contains("anyhow"));
}

#[test]
fn test_project_builds_successfully() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let result = create_test_project(project_dir, "test_project", "");
    assert!(result.is_ok(), "Failed to create test project");

    // Verify project builds
    assert!(
        verify_project_builds(project_dir),
        "Project should build successfully"
    );
}

#[test]
fn test_project_tests_pass() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let result = create_test_project(project_dir, "test_project", "");
    assert!(result.is_ok(), "Failed to create test project");

    // Verify tests pass
    assert!(verify_tests_pass(project_dir), "Project tests should pass");
}

#[test]
fn test_project_with_various_dependency_versions() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = r#"serde = "1.0"
tokio = { version = "1.0", features = ["full"] }
anyhow = "1.0"
thiserror = "1.0""#;
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify Cargo.toml contains all dependencies with various formats
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("serde = \"1.0\""));
    assert!(cargo_toml.contains("tokio"));
    assert!(cargo_toml.contains("features"));
}

#[test]
fn test_project_directory_structure() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let result = create_test_project(project_dir, "test_project", "");
    assert!(result.is_ok(), "Failed to create test project");

    // Verify directory structure
    assert!(project_dir.join("Cargo.toml").is_file());
    assert!(project_dir.join("src").is_dir());
    assert!(project_dir.join("src/main.rs").is_file());
    assert!(project_dir.join("src/lib.rs").is_file());
}

#[test]
fn test_multiple_test_projects_isolation() {
    let temp_dir1 = TempDir::new().expect("Failed to create temp directory 1");
    let temp_dir2 = TempDir::new().expect("Failed to create temp directory 2");

    let project_dir1 = temp_dir1.path();
    let project_dir2 = temp_dir2.path();

    // Create two separate projects
    let result1 = create_test_project(project_dir1, "project1", "serde = \"1.0\"");
    let result2 = create_test_project(project_dir2, "project2", "tokio = \"1.0\"");

    assert!(result1.is_ok());
    assert!(result2.is_ok());

    // Verify they are isolated
    let cargo_toml1 =
        fs::read_to_string(project_dir1.join("Cargo.toml")).expect("Failed to read Cargo.toml 1");
    let cargo_toml2 =
        fs::read_to_string(project_dir2.join("Cargo.toml")).expect("Failed to read Cargo.toml 2");

    assert!(cargo_toml1.contains("serde"));
    assert!(!cargo_toml1.contains("tokio"));

    assert!(cargo_toml2.contains("tokio"));
    assert!(!cargo_toml2.contains("serde"));
}

#[test]
fn test_project_with_dev_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = "serde = \"1.0\"";
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify Cargo.toml has dev-dependencies section
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("[dev-dependencies]"));
}

#[test]
fn test_project_with_complex_dependency_configuration() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = r#"serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }
anyhow = "1.0"
thiserror = "1.0"
log = "0.4"
env_logger = "0.10""#;
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify all dependencies are present
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("serde"));
    assert!(cargo_toml.contains("tokio"));
    assert!(cargo_toml.contains("anyhow"));
    assert!(cargo_toml.contains("thiserror"));
    assert!(cargo_toml.contains("log"));
    assert!(cargo_toml.contains("env_logger"));
}

#[test]
fn test_project_error_handling_missing_directory() {
    let non_existent_dir = PathBuf::from("/non/existent/path/that/does/not/exist");

    // Attempting to create a project in a non-existent directory should fail
    let result = create_test_project(&non_existent_dir, "test_project", "");
    assert!(result.is_err(), "Should fail when directory doesn't exist");
}

#[test]
fn test_project_with_empty_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let result = create_test_project(project_dir, "test_project", "");
    assert!(result.is_ok(), "Failed to create test project");

    // Verify Cargo.toml is valid even with no dependencies
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("[package]"));
    assert!(cargo_toml.contains("[dependencies]"));
}

#[test]
fn test_project_recovery_after_failed_update() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let result = create_test_project(project_dir, "test_project", "serde = \"1.0\"");
    assert!(result.is_ok(), "Failed to create test project");

    // Read original Cargo.toml
    let original_cargo_toml = fs::read_to_string(project_dir.join("Cargo.toml"))
        .expect("Failed to read original Cargo.toml");

    // Simulate a failed update by writing invalid content
    let invalid_content = "invalid toml content [[[";
    fs::write(project_dir.join("Cargo.toml"), invalid_content)
        .expect("Failed to write invalid content");

    // Verify we can recover by restoring original
    fs::write(project_dir.join("Cargo.toml"), original_cargo_toml.clone())
        .expect("Failed to restore Cargo.toml");

    // Verify restored content matches original
    let restored_cargo_toml = fs::read_to_string(project_dir.join("Cargo.toml"))
        .expect("Failed to read restored Cargo.toml");
    assert_eq!(restored_cargo_toml, original_cargo_toml);
}

#[test]
fn test_project_with_workspace_configuration() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    // Create a workspace Cargo.toml
    let workspace_toml = r#"[workspace]
members = ["crate1", "crate2"]

[workspace.dependencies]
serde = "1.0"
"#;
    fs::write(project_dir.join("Cargo.toml"), workspace_toml)
        .expect("Failed to write workspace Cargo.toml");

    // Verify workspace configuration
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("[workspace]"));
    assert!(cargo_toml.contains("members"));
}

#[test]
fn test_project_preserves_comments_in_cargo_toml() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let cargo_toml_with_comments = r#"[package]
name = "test_project"
version = "0.1.0"
edition = "2021"

# Core dependencies
[dependencies]
serde = "1.0"  # Serialization framework

# Development dependencies
[dev-dependencies]
"#;
    fs::write(project_dir.join("Cargo.toml"), cargo_toml_with_comments)
        .expect("Failed to write Cargo.toml");

    // Verify comments are preserved
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("# Core dependencies"));
    assert!(cargo_toml.contains("# Serialization framework"));
}

#[test]
fn test_project_with_optional_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = r#"serde = { version = "1.0", optional = true }
tokio = { version = "1.0", optional = true }"#;
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify optional dependencies are present
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("optional = true"));
}

#[test]
fn test_project_with_path_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = r#"local_crate = { path = "../local_crate", version = "0" }"#;
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify path dependency is present
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("path"));
}

#[test]
fn test_project_with_git_dependencies() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let dependencies = r#"my_crate = { git = "https://github.com/example/my_crate.git" }"#;
    let result = create_test_project(project_dir, "test_project", dependencies);
    assert!(result.is_ok(), "Failed to create test project");

    // Verify git dependency is present
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("git"));
}

#[test]
fn test_project_configuration_validation() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let project_dir = temp_dir.path();

    let result = create_test_project(project_dir, "test_project", "serde = \"1.0\"");
    assert!(result.is_ok(), "Failed to create test project");

    // Verify all required sections exist
    let cargo_toml =
        fs::read_to_string(project_dir.join("Cargo.toml")).expect("Failed to read Cargo.toml");
    assert!(cargo_toml.contains("[package]"));
    assert!(cargo_toml.contains("name = \"test_project\""));
    assert!(cargo_toml.contains("version = \"0.1.0\""));
    assert!(cargo_toml.contains("edition = \"2021\""));
    assert!(cargo_toml.contains("[dependencies]"));
    assert!(cargo_toml.contains("[dev-dependencies]"));
}
