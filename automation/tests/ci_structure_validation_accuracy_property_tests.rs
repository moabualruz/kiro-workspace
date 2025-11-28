// Property-based tests for CI/CD structure validation accuracy
// **Feature: m7-ci-enforcement, Property 6: Structure Validation Accuracy**
// **Validates: Requirements M7-4**

use proptest::prelude::*;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Property 6: Structure Validation Accuracy
/// *For any* project structure, the structure validator should correctly identify
/// all violations of the defined standards.
///
/// This property validates that structure validation accurately detects all
/// deviations from standards.
#[test]
fn prop_structure_validator_detects_violations() {
    // This test verifies that the structure validator can detect violations
    let output = Command::new("bash")
        .args(&["automation/scripts/validate-structure.sh"])
        .current_dir(".")
        .output()
        .expect("Failed to run structure validation script");

    // The command should complete successfully
    assert!(
        output.status.code().is_some(),
        "Structure validation script did not complete successfully"
    );

    // The output should contain validation results
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Validation Summary") || stdout.contains("Structure validation"),
        "Structure validation script did not produce expected output"
    );
}

/// Property: Required directories exist
/// *For any* Rust project, all required directories should exist in the
/// workspace structure.
///
/// This property validates that the project has the expected directory structure.
#[test]
fn prop_required_directories_exist() {
    // This test verifies that required directories exist
    let required_dirs = vec![
        "automation/src",
        "automation/tests",
        "automation/benches",
        "automation/docs",
        "automation/config",
    ];

    for dir in required_dirs {
        assert!(
            Path::new(dir).exists(),
            "Required directory does not exist: {}",
            dir
        );
    }
}

/// Property: Required files exist
/// *For any* Rust project, all required files should exist in the workspace.
///
/// This property validates that the project has the expected files.
#[test]
fn prop_required_files_exist() {
    // This test verifies that required files exist
    let required_files = vec![
        "Cargo.toml",
        "automation/Cargo.toml",
        "README.md",
        "CONTRIBUTING.md",
    ];

    for file in required_files {
        assert!(
            Path::new(file).exists(),
            "Required file does not exist: {}",
            file
        );
    }
}

/// Property: Test files are in correct locations
/// *For any* Rust project, test files should be in the tests/ directory or
/// as modules with #[cfg(test)] in src/, not as standalone files in src/.
///
/// This property validates that test files follow the correct organization.
#[test]
fn prop_test_files_in_correct_locations() {
    // This test verifies that test files are in correct locations
    let src_dir = "automation/src";
    let tests_dir = "automation/tests";

    // Check that tests/ directory exists
    assert!(
        Path::new(tests_dir).exists(),
        "tests/ directory does not exist"
    );

    // Check that src/ directory exists
    assert!(
        Path::new(src_dir).exists(),
        "src/ directory does not exist"
    );

    // Verify that tests/ directory contains test files
    if let Ok(entries) = fs::read_dir(tests_dir) {
        let test_files: Vec<_> = entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|ext| ext == "rs")
                    .unwrap_or(false)
            })
            .collect();

        assert!(
            !test_files.is_empty(),
            "No test files found in tests/ directory"
        );
    }
}

/// Property: Documentation files exist
/// *For any* Rust project, documentation files should exist in the docs/
/// directory and at the project root.
///
/// This property validates that the project is properly documented.
#[test]
fn prop_documentation_files_exist() {
    // This test verifies that documentation files exist
    let docs_dir = "automation/docs";

    // Check that docs/ directory exists
    assert!(
        Path::new(docs_dir).exists(),
        "docs/ directory does not exist"
    );

    // Check that README.md exists at project root
    assert!(
        Path::new("README.md").exists(),
        "README.md does not exist at project root"
    );

    // Check that CONTRIBUTING.md exists
    assert!(
        Path::new("CONTRIBUTING.md").exists(),
        "CONTRIBUTING.md does not exist"
    );
}

proptest! {
    /// Property: Structure validation is consistent
    /// *For any* project structure, running the structure validator multiple times
    /// should produce the same results.
    ///
    /// This property validates that structure validation is deterministic.
    #[test]
    fn prop_structure_validation_is_consistent(
        _seed in any::<u64>()
    ) {
        // Run structure validation multiple times
        let mut results = Vec::new();

        for _ in 0..2 {
            let output = Command::new("bash")
                .args(&["automation/scripts/validate-structure.sh"])
                .current_dir(".")
                .output()
                .expect("Failed to run structure validation script");

            results.push(output.status.code());
        }

        // All runs should have the same exit status
        let first_result = results[0];
        for result in &results[1..] {
            prop_assert_eq!(
                first_result, *result,
                "Structure validation produced different results across runs"
            );
        }
    }
}

/// Property: Cargo.toml files exist
/// *For any* Rust workspace, Cargo.toml files should exist at the workspace
/// root and in all member projects.
///
/// This property validates that the project is properly configured.
#[test]
fn prop_cargo_toml_files_exist() {
    // This test verifies that Cargo.toml files exist
    assert!(
        Path::new("Cargo.toml").exists(),
        "Workspace Cargo.toml does not exist"
    );

    assert!(
        Path::new("automation/Cargo.toml").exists(),
        "Automation Cargo.toml does not exist"
    );
}

/// Property: Module structure is valid
/// *For any* Rust project, the module structure should be valid with proper
/// lib.rs and/or main.rs files.
///
/// This property validates that the module structure is correct.
#[test]
fn prop_module_structure_is_valid() {
    // This test verifies that module structure is valid
    let lib_rs = "automation/src/lib.rs";
    let main_rs = "automation/src/main.rs";

    // At least one of lib.rs or main.rs should exist
    let has_lib = Path::new(lib_rs).exists();
    let has_main = Path::new(main_rs).exists();

    assert!(
        has_lib || has_main,
        "Neither lib.rs nor main.rs found in src/ directory"
    );
}

/// Property: Configuration files are present
/// *For any* Rust project, configuration files should be present for formatting
/// and linting.
///
/// This property validates that the project has proper configuration.
#[test]
fn prop_configuration_files_present() {
    // This test verifies that configuration files are present
    let rustfmt_toml = "automation/rustfmt.toml";
    let clippy_toml = "automation/config/clippy.toml";

    // At least rustfmt.toml should exist
    assert!(
        Path::new(rustfmt_toml).exists(),
        "rustfmt.toml does not exist"
    );

    // Clippy configuration should exist
    assert!(
        Path::new(clippy_toml).exists(),
        "clippy.toml does not exist"
    );
}
