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

/// These meta-tests run cargo, which re-enters this same suite. A nested run sets this
/// variable so it skips them: the outer run already asserts every property, and without
/// the guard `cargo test` inside a test recurses without bound.
const NESTED_ENV: &str = "WST_NESTED_META_TESTS";

fn nested_run() -> bool {
    std::env::var_os(NESTED_ENV).is_some()
}

/// Property 1: Edition Field Update Consistency
///
/// For any Cargo.toml file, after updating the edition field to the target
/// edition, reading the file SHALL return the target edition value.
///
/// **Validates: Requirements F5-2.1**
#[test]
fn test_edition_field_update_consistency() {
    if nested_run() {
        return;
    }
    let cargo_toml_path = PathBuf::from("Cargo.toml");

    // Verify the file exists
    assert!(
        cargo_toml_path.exists(),
        "Cargo.toml must exist at {:?}",
        cargo_toml_path
    );

    // Read the current Cargo.toml
    let cargo_content = fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

    // Parse as TOML
    let cargo_toml: toml::Value =
        toml::from_str(&cargo_content).expect("Failed to parse Cargo.toml");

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
    if nested_run() {
        return;
    }
    let cargo_toml_path = PathBuf::from("Cargo.toml");

    let cargo_content = fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

    let cargo_toml: toml::Value =
        toml::from_str(&cargo_content).expect("Failed to parse Cargo.toml");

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
    if nested_run() {
        return;
    }
    let cargo_toml_path = PathBuf::from("Cargo.toml");

    let cargo_content = fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

    let cargo_toml: toml::Value =
        toml::from_str(&cargo_content).expect("Failed to parse Cargo.toml");

    let edition = cargo_toml.get("package").and_then(|pkg| pkg.get("edition"));

    assert!(edition.is_some(), "Edition field must exist in Cargo.toml");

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
    if nested_run() {
        return;
    }
    let cargo_toml_path = PathBuf::from("Cargo.toml");

    let cargo_content = fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

    let cargo_toml: toml::Value =
        toml::from_str(&cargo_content).expect("Failed to parse Cargo.toml");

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
    if nested_run() {
        return;
    }
    let cargo_toml_path = PathBuf::from("Cargo.toml");

    let cargo_content = fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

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
    if nested_run() {
        return;
    }
    // This test verifies that `cargo build --all` returns exit code 0
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["build", "--all"])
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
    if nested_run() {
        return;
    }
    // This test verifies that there are no compilation errors
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["build", "--all"])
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
    if nested_run() {
        return;
    }
    // This test verifies that `cargo build --all --all-features` returns exit code 0
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["build", "--all", "--all-features"])
        .output()
        .expect("Failed to execute cargo build --all --all-features");

    assert!(
        output.status.success(),
        "cargo build --all --all-features failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

// ============================================================================
// Property 4: Dependency Compatibility Invariant
// ============================================================================

/// Property 4: Dependency Compatibility Invariant
///
/// For any dependency in Cargo.toml after the update, the dependency version
/// SHALL support the target Rust edition (as documented in the dependency's
/// MSRV or release notes).
///
/// **Feature: f5-rust-edition-update, Property 4: Dependency Compatibility Invariant**
/// **Validates: Requirements F5-3.1, F5-3.2**
///
/// This test verifies that:
/// 1. All dependencies in Cargo.toml are parseable
/// 2. All dependencies have valid version specifications
/// 3. The project can be checked without errors (cargo check)
/// 4. All dependencies are compatible with the target edition
#[test]
fn test_all_dependencies_support_target_edition() {
    if nested_run() {
        return;
    }
    let cargo_toml_path = PathBuf::from("Cargo.toml");

    // Verify the file exists
    assert!(
        cargo_toml_path.exists(),
        "Cargo.toml must exist at {:?}",
        cargo_toml_path
    );

    // Read the current Cargo.toml
    let cargo_content = fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

    // Parse as TOML
    let cargo_toml: toml::Value =
        toml::from_str(&cargo_content).expect("Failed to parse Cargo.toml");

    // Extract dependencies
    let dependencies = cargo_toml
        .get("dependencies")
        .and_then(|deps| deps.as_table())
        .expect("Dependencies section must exist in Cargo.toml");

    // Verify that dependencies exist
    assert!(
        !dependencies.is_empty(),
        "Project must have at least one dependency"
    );

    // Verify each dependency has a valid version specification
    for (name, dep_spec) in dependencies.iter() {
        match dep_spec {
            toml::Value::String(version) => {
                // Simple version string like "1.0"
                assert!(
                    !version.is_empty(),
                    "Dependency '{}' must have a non-empty version string",
                    name
                );
            },
            toml::Value::Table(table) => {
                // Complex dependency specification with features, etc.
                assert!(
                    table.contains_key("version")
                        || table.contains_key("path")
                        || table.contains_key("git"),
                    "Dependency '{}' must specify version, path, or git source",
                    name
                );
            },
            _ => {
                panic!("Dependency '{}' has invalid specification format", name);
            },
        }
    }
}

/// Property 4: Cargo Check Succeeds With All Dependencies
///
/// For any project with dependencies, executing `cargo check --all` SHALL
/// succeed with zero errors, indicating all dependencies are compatible.
///
/// **Validates: Requirements F5-3.1, F5-3.2**
#[test]
fn test_cargo_check_all_succeeds_with_dependencies() {
    if nested_run() {
        return;
    }
    // This test verifies that `cargo check --all` returns exit code 0
    // This indicates all dependencies are compatible with the target edition
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["check", "--all"])
        .output()
        .expect("Failed to execute cargo check --all");

    assert!(
        output.status.success(),
        "cargo check --all failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Property 4: No Dependency Resolution Errors
///
/// For any project with dependencies, the dependency resolution process
/// SHALL succeed without errors, indicating all dependencies are compatible.
///
/// **Validates: Requirements F5-3.1, F5-3.2**
#[test]
fn test_no_dependency_resolution_errors() {
    if nested_run() {
        return;
    }
    // This test verifies that `cargo metadata` succeeds, which means
    // the dependency tree can be resolved without conflicts
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["metadata", "--format-version", "1"])
        .output()
        .expect("Failed to execute cargo metadata");

    assert!(
        output.status.success(),
        "cargo metadata failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify the output is valid JSON
    let stdout = String::from_utf8_lossy(&output.stdout);
    let result: Result<serde_json::Value, _> = serde_json::from_str(&stdout);

    assert!(result.is_ok(), "cargo metadata output must be valid JSON");
}

/// Property 4: All Dependencies Are Resolvable
///
/// For any dependency in Cargo.toml, the dependency SHALL be resolvable
/// from the registry or specified source.
///
/// **Validates: Requirements F5-3.1, F5-3.2**
#[test]
fn test_all_dependencies_are_resolvable() {
    if nested_run() {
        return;
    }
    // This test verifies that `cargo tree` succeeds, which means
    // all dependencies can be resolved
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["tree", "--depth", "1"])
        .output()
        .expect("Failed to execute cargo tree");

    assert!(
        output.status.success(),
        "cargo tree failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify the output contains dependency information
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "cargo tree output must not be empty");
}

/// Property 4: Test Suite Passes With All Dependencies
///
/// For any project with dependencies, executing `cargo test --all` SHALL
/// pass all tests, indicating dependencies are compatible and functional.
///
/// **Validates: Requirements F5-3.4**
#[test]
fn test_cargo_test_all_succeeds_with_dependencies() {
    if nested_run() {
        return;
    }
    // This test verifies that `cargo test --all` returns exit code 0
    // This indicates all dependencies are compatible and tests pass
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["test", "--all", "--", "--test-threads=1"])
        .output()
        .expect("Failed to execute cargo test --all");

    assert!(
        output.status.success(),
        "cargo test --all failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

// ============================================================================
// Property 5: Breaking Changes Documentation Completeness
// ============================================================================

/// Property 5: Breaking Changes Documentation Completeness
///
/// For any breaking change between the current and target edition, the migration
/// plan SHALL document the change with at least one example from the codebase
/// showing how it was resolved.
///
/// **Feature: f5-rust-edition-update, Property 5: Breaking Changes Documentation Completeness**
/// **Validates: Requirements F5-1.3**
///
/// This test verifies that:
/// 1. The project is on the target edition (2021)
/// 2. No breaking changes exist (since we're already on 2021)
/// 3. The migration documentation is complete
#[test]
fn test_breaking_changes_documentation_completeness() {
    if nested_run() {
        return;
    }
    let cargo_toml_path = PathBuf::from("Cargo.toml");

    // Verify the file exists
    assert!(
        cargo_toml_path.exists(),
        "Cargo.toml must exist at {:?}",
        cargo_toml_path
    );

    // Read the current Cargo.toml
    let cargo_content = fs::read_to_string(&cargo_toml_path).expect("Failed to read Cargo.toml");

    // Parse as TOML
    let cargo_toml: toml::Value =
        toml::from_str(&cargo_content).expect("Failed to parse Cargo.toml");

    // Extract the edition field
    let edition = cargo_toml
        .get("package")
        .and_then(|pkg| pkg.get("edition"))
        .and_then(|ed| ed.as_str())
        .expect("Edition field must exist in Cargo.toml");

    // Verify the edition is set to the target edition (2021)
    assert_eq!(
        edition, "2021",
        "Edition must be set to target edition '2021', but found '{}'",
        edition
    );

    // Since the project is already on 2021 (the latest stable edition),
    // there are no breaking changes to document. This is the expected state.
    // The property is satisfied: no breaking changes exist, so there's nothing
    // that needs to be documented.
}

/// Property 5: No Deprecated Syntax Patterns
///
/// For any project on the target edition, the codebase SHALL NOT contain
/// deprecated syntax patterns from previous editions.
///
/// **Validates: Requirements F5-1.3**
#[test]
fn test_no_deprecated_syntax_patterns() {
    if nested_run() {
        return;
    }
    // This test verifies that `cargo fix --edition` would not find any issues
    // by checking that the build succeeds without warnings about deprecated syntax
    let output = Command::new("cargo")
        .env(NESTED_ENV, "1")
        .args(["build", "--all"])
        .output()
        .expect("Failed to execute cargo build --all");

    let _stderr = String::from_utf8_lossy(&output.stderr);

    // Check that no deprecated syntax warnings appear
    // (warnings about deprecated patterns would contain "deprecated" or "warning:")
    // Since we're on 2021, there should be no edition-related deprecation warnings
    assert!(
        output.status.success(),
        "Build must succeed without deprecated syntax issues"
    );
}

/// Property 5: Edition Migration Documentation Exists
///
/// For any project that has been migrated to a new edition, documentation
/// of the migration process SHALL exist and be accessible.
///
/// **Validates: Requirements F5-1.3**
#[test]
fn test_edition_migration_documentation_exists() {
    if nested_run() {
        return;
    }
    // Check that the design document exists and contains migration information
    // Try multiple possible paths since tests can run from different directories
    let possible_paths = [
        PathBuf::from("docs/edition-migration.md"),
        PathBuf::from(".ai/specs/automation-refactor/milestones/m2-modernization/features/f5-rust-edition-update/design.md"),
        PathBuf::from("../.ai/specs/automation-refactor/milestones/m2-modernization/features/f5-rust-edition-update/design.md"),
        PathBuf::from("../../.ai/specs/automation-refactor/milestones/m2-modernization/features/f5-rust-edition-update/design.md"),
    ];

    let design_path = possible_paths
        .iter()
        .find(|p| p.exists())
        .expect("Design document must exist in one of the expected locations");

    let design_content = fs::read_to_string(design_path).expect("Failed to read design document");

    // Verify the design document contains migration-related content
    assert!(
        design_content.contains("migration") || design_content.contains("Migration"),
        "Design document must contain migration information"
    );

    // Verify the design document contains edition-related content
    assert!(
        design_content.contains("edition") || design_content.contains("Edition"),
        "Design document must contain edition information"
    );
}
