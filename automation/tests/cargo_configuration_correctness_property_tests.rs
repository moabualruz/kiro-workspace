//! Property-Based Tests for Cargo Configuration Correctness
//!
//! **Feature: automation-refactor, Property 11: Cargo Configuration Correctness**
//! **Validates: Requirements M1-3.3**
//!
//! This test suite verifies that all workspace and binary configurations in
//! Cargo.toml reference correct paths after restructuring.

use std::fs;
use std::path::PathBuf;

/// Property 11: Cargo Configuration Correctness
///
/// For any restructured project, all workspace and binary configurations in
/// Cargo.toml SHALL reference correct paths.
#[test]
fn test_cargo_configuration_correctness() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    assert!(
        cargo_toml_path.exists(),
        "Cargo.toml must exist at {:?}",
        cargo_toml_path
    );
    
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    // Parse Cargo.toml as TOML
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    // Check lib configuration
    if let Some(lib) = cargo_toml.get("lib") {
        if let Some(path) = lib.get("path") {
            let path_str = path.as_str().expect("lib.path must be a string");
            let path = PathBuf::from(path_str);
            assert!(
                path.exists(),
                "Library path specified in Cargo.toml does not exist: {}",
                path_str
            );
        }
    }
    
    // Check binary configurations
    if let Some(bins) = cargo_toml.get("bin") {
        if let Some(bins_array) = bins.as_array() {
            for bin in bins_array {
                if let Some(path) = bin.get("path") {
                    let path_str = path.as_str().expect("bin.path must be a string");
                    let path = PathBuf::from(path_str);
                    assert!(
                        path.exists(),
                        "Binary path specified in Cargo.toml does not exist: {}",
                        path_str
                    );
                }
            }
        }
    }
}

/// Property: Library Path Is Correct
///
/// For any library configuration in Cargo.toml, the path SHALL point to
/// a valid Rust library file.
#[test]
fn test_library_path_is_correct() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    if let Some(lib) = cargo_toml.get("lib") {
        if let Some(path) = lib.get("path") {
            let path_str = path.as_str().expect("lib.path must be a string");
            let path = PathBuf::from(path_str);
            
            assert!(
                path.exists(),
                "Library path does not exist: {}",
                path_str
            );
            
            assert!(
                path.is_file(),
                "Library path must be a file: {}",
                path_str
            );
            
            assert!(
                path_str.ends_with(".rs"),
                "Library path must be a Rust file: {}",
                path_str
            );
        }
    }
}

/// Property: Binary Paths Are Correct
///
/// For any binary configuration in Cargo.toml, the path SHALL point to
/// a valid Rust source file.
#[test]
fn test_binary_paths_are_correct() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    if let Some(bins) = cargo_toml.get("bin") {
        if let Some(bins_array) = bins.as_array() {
            for bin in bins_array {
                if let Some(path) = bin.get("path") {
                    let path_str = path.as_str().expect("bin.path must be a string");
                    let path = PathBuf::from(path_str);
                    
                    assert!(
                        path.exists(),
                        "Binary path does not exist: {}",
                        path_str
                    );
                    
                    assert!(
                        path.is_file(),
                        "Binary path must be a file: {}",
                        path_str
                    );
                    
                    assert!(
                        path_str.ends_with(".rs"),
                        "Binary path must be a Rust file: {}",
                        path_str
                    );
                }
            }
        }
    }
}

/// Property: Package Name Is Valid
///
/// For any package configuration in Cargo.toml, the name SHALL be a valid
/// Rust package name.
#[test]
fn test_package_name_is_valid() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    if let Some(package) = cargo_toml.get("package") {
        if let Some(name) = package.get("name") {
            let name_str = name.as_str().expect("package.name must be a string");
            
            // Package names must be non-empty
            assert!(
                !name_str.is_empty(),
                "Package name must not be empty"
            );
            
            // Package names should only contain alphanumeric characters, hyphens, and underscores
            assert!(
                name_str.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'),
                "Package name contains invalid characters: {}",
                name_str
            );
        }
    }
}

/// Property: Edition Is Valid
///
/// For any edition configuration in Cargo.toml, the edition SHALL be a
/// valid Rust edition.
#[test]
fn test_edition_is_valid() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    if let Some(package) = cargo_toml.get("package") {
        if let Some(edition) = package.get("edition") {
            let edition_str = edition.as_str().expect("package.edition must be a string");
            
            // Valid editions are 2015, 2018, 2021
            assert!(
                edition_str == "2015" || edition_str == "2018" || edition_str == "2021",
                "Invalid edition: {}",
                edition_str
            );
        }
    }
}

/// Property: Dependencies Are Valid
///
/// For any dependency configuration in Cargo.toml, the dependency SHALL
/// have a valid version specification.
#[test]
fn test_dependencies_are_valid() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    if let Some(deps) = cargo_toml.get("dependencies") {
        if let Some(deps_table) = deps.as_table() {
            for (name, dep) in deps_table {
                // Dependency name must be non-empty
                assert!(
                    !name.is_empty(),
                    "Dependency name must not be empty"
                );
                
                // Dependency must have a version or path
                if let Some(dep_table) = dep.as_table() {
                    let has_version = dep_table.contains_key("version");
                    let has_path = dep_table.contains_key("path");
                    
                    assert!(
                        has_version || has_path,
                        "Dependency '{}' must have either 'version' or 'path'",
                        name
                    );
                }
            }
        }
    }
}

/// Property: Build Profile Is Valid
///
/// For any build profile configuration in Cargo.toml, the profile SHALL
/// have valid settings.
#[test]
fn test_build_profile_is_valid() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    let cargo_content = fs::read_to_string(&cargo_toml_path)
        .expect("Failed to read Cargo.toml");
    
    let cargo_toml: toml::Value = toml::from_str(&cargo_content)
        .expect("Failed to parse Cargo.toml");
    
    if let Some(profile) = cargo_toml.get("profile") {
        if let Some(profile_table) = profile.as_table() {
            for (profile_name, profile_config) in profile_table {
                // Profile name must be non-empty
                assert!(
                    !profile_name.is_empty(),
                    "Profile name must not be empty"
                );
                
                // Profile must be a table
                assert!(
                    profile_config.is_table(),
                    "Profile '{}' must be a table",
                    profile_name
                );
            }
        }
    }
}
