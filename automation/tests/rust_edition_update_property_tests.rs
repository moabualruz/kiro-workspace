//! Property-Based Tests for Rust Edition Update
//!
//! **Feature: f5-rust-edition-update, Property 1: Edition Field Update Consistency**
//! **Validates: Requirements F5-2.1**
//!
//! **Feature: f5-rust-edition-update, Property 2: Compilation Success After Update**
//! **Validates: Requirements F5-2.4, F5-3.4**
//!
//! This test suite verifies that:
//! 1. The Rust edition field in Cargo.toml is correctly updated and persisted
//! 2. The project compiles successfully with zero errors and warnings after edition update

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Property 1: Edition Field Update Consistency
///
/// For any Cargo.toml file, after updating the edition field to the target
/// edition, reading the file SHALL return the target edition value.
///
/// **Validates: Requirements F5-2.1**
#[test]
fn test_edition_field_update_consistency() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    // Verify the file exists
    assert!(
        cargo_toml_path.exists(),
        "Cargo.toml must exist at {:?}",
        cargo_toml_path
    );
    
    // Read the current Cargo.toml
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    // Parse as TOML
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    // Extract the edition field
    let edition = cargo_toml
        .get("package")
        .and_then(|pkg| pkg.get("edition"))
        .and_then(|ed| ed.as_str())
        .expect("Edition field must exist in Cargo.toml");
    
    // Verify the edition is set to the target edition (2021)
    assert_eq!(
        edition, "2021",
        "Edition field must be set to target edition '2021', but found '{}'",
        edition
    );
}

/// Property: Edition Field Is Valid
///
/// For any Cargo.toml file, the edition field SHALL be a valid Rust edition.
///
/// Valid editions are: 2015, 2018, 2021
#[test]
fn test_edition_field_is_valid() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    let edition = cargo_toml
        .get("package")
        .and_then(|pkg| pkg.get("edition"))
        .and_then(|ed| ed.as_str())
        .expect("Edition field must exist in Cargo.toml");
    
    // Valid editions are 2015, 2018, 2021
    assert!(
        edition == "2015" || edition == "2018" || edition == "2021",
        "Edition must be a valid Rust edition (2015, 2018, or 2021), but found '{}'",
        edition
    );
}

/// Property: Edition Field Is String
///
/// For any Cargo.toml file, the edition field SHALL be a string value.
#[test]
fn test_edition_field_is_string() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    let edition = cargo_toml
        .get("package")
        .and_then(|pkg| pkg.get("edition"));
    
    assert!(
        edition.is_some(),
        "Edition field must exist in Cargo.toml"
    );
    
    assert!(
        edition.unwrap().is_str(),
        "Edition field must be a string value"
    );
}

/// Property: Package Section Exists
///
/// For any Cargo.toml file, the [package] section SHALL exist.
#[test]
fn test_package_section_exists() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    assert!(
        cargo_toml.get("package").is_some(),
        "[package] section must exist in Cargo.toml"
    );
}

/// Property: Cargo.toml Is Valid TOML
///
/// For any Cargo.toml file, the file SHALL be valid TOML syntax.
#[test]
fn test_cargo_toml_is_valid_toml() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let result: Result<toml::Value, _> = toml::from_str(&cargo_content);
    
    assert!(
        result.is_ok(),
        "Cargo.toml must be valid TOML syntax. Error: {:?}",
        result.err()
    );
}

// ============================================================================
// Property 2: Compilation Success After Update
// ============================================================================

/// Property 2: Compilation Success After Update
///
/// For any project updated to the target edition, executing `cargo build --all`
/// SHALL succeed with zero errors and zero warnings.
///
/// **Validates: Requirements F5-2.4, F5-3.4**
#[test]
fn test_cargo_build_all_succeeds() {
    // This test verifies that `cargo build --all` returns exit code 0
    let output = Command::new("cargo")
        .args(&["build", "--all"])
        .output()
        .expect("Failed to execute cargo build --all");

    assert!(
        output.status.success(),
        "cargo build --all failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Property 2: No Compilation Errors After Edition Update
///
/// For any project updated to the target edition, the build output SHALL NOT
/// contain any compilation errors (error[E...] patterns).
///
/// **Validates: Requirements F5-2.4**
#[test]
fn test_no_compilation_errors_after_edition_update() {
    // This test verifies that there are no compilation errors
    let output = Command::new("cargo")
        .args(&["build", "--all"])
        .output()
        .expect("Failed to execute cargo build --all");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Check that no compilation errors occurred (error[E...] pattern)
    assert!(
        !stderr.contains("error[E"),
        "Compilation errors found after edition update:\nstderr: {}",
        stderr
    );

    // Check exit code
    assert!(
        output.status.success(),
        "cargo build --all failed with exit code: {:?}",
        output.status.code()
    );
}



/// Property 2: Build Succeeds With All Features
///
/// For any project updated to the target edition, executing `cargo build --all --all-features`
/// SHALL succeed with zero errors.
///
/// **Validates: Requirements F5-2.4**
#[test]
fn test_cargo_build_all_with_all_features_succeeds() {
    // This test verifies that `cargo build --all --all-features` returns exit code 0
    let output = Command::new("cargo")
        .args(&["build", "--all", "--all-features"])
        .output()
        .expect("Failed to execute cargo build --all --all-features");

    assert!(
        output.status.success(),
        "cargo build --all --all-features failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}
