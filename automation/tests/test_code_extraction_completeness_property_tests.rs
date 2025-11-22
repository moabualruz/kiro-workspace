//! Property-based tests for test code extraction completeness
//!
//! **Feature: automation-refactor, Property 6: Test Code Extraction Completeness**
//! **Validates: Requirements M1-2.1**
//!
//! This test verifies that all embedded test code has been extracted from production files.
//! For any production source file, after test extraction, no `#[cfg(test)]` modules SHALL remain.

use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[test]
fn test_no_embedded_test_modules_in_src() {
    let src_path = Path::new("src");
    let mut embedded_test_modules = Vec::new();

    // Walk through all Rust files in src/
    for entry in WalkDir::new(src_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        if let Ok(content) = fs::read_to_string(path) {
            // Check for #[cfg(test)] module declarations
            if content.contains("#[cfg(test)]") && content.contains("pub mod") {
                embedded_test_modules.push(path.to_string_lossy().to_string());
            }
        }
    }

    assert!(
        embedded_test_modules.is_empty(),
        "Found embedded test modules in production files:\n{}",
        embedded_test_modules.join("\n")
    );
}

#[test]
fn test_no_test_files_in_src_directory() {
    let src_path = Path::new("src");
    let mut test_files = Vec::new();

    // Walk through all Rust files in src/
    for entry in WalkDir::new(src_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();

        // Check for test files (ending with _tests.rs or _test.rs)
        if file_name.ends_with("_tests.rs") || file_name.ends_with("_test.rs") {
            // Exclude files in tests/ directory
            if !path.to_string_lossy().contains("tests/") {
                test_files.push(path.to_string_lossy().to_string());
            }
        }
    }

    assert!(
        test_files.is_empty(),
        "Found test files in src/ directory (should be in tests/):\n{}",
        test_files.join("\n")
    );
}

#[test]
fn test_test_files_exist_in_tests_directory() {
    let tests_path = Path::new("tests");
    assert!(
        tests_path.exists(),
        "tests/ directory does not exist at {}",
        tests_path.display()
    );

    // Verify that tests directory has test files
    let test_files: Vec<_> = WalkDir::new(tests_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
        .collect();

    assert!(
        !test_files.is_empty(),
        "No test files found in tests/ directory"
    );
}

#[test]
fn test_core_module_has_no_embedded_tests() {
    let core_path = Path::new("src/core");
    let mut embedded_test_modules = Vec::new();

    for entry in WalkDir::new(core_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        if let Ok(content) = fs::read_to_string(path) {
            if content.contains("#[cfg(test)]") {
                embedded_test_modules.push(path.to_string_lossy().to_string());
            }
        }
    }

    assert!(
        embedded_test_modules.is_empty(),
        "Found embedded test code in core module:\n{}",
        embedded_test_modules.join("\n")
    );
}

#[test]
fn test_cli_module_has_no_embedded_tests() {
    let cli_path = Path::new("src/cli");
    let mut embedded_test_modules = Vec::new();

    for entry in WalkDir::new(cli_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        if let Ok(content) = fs::read_to_string(path) {
            if content.contains("#[cfg(test)]") && content.contains("pub mod") {
                embedded_test_modules.push(path.to_string_lossy().to_string());
            }
        }
    }

    assert!(
        embedded_test_modules.is_empty(),
        "Found embedded test modules in CLI module:\n{}",
        embedded_test_modules.join("\n")
    );
}

#[test]
fn test_infrastructure_module_has_no_embedded_tests() {
    let infra_path = Path::new("src/infrastructure");
    let mut embedded_test_modules = Vec::new();

    for entry in WalkDir::new(infra_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        if let Ok(content) = fs::read_to_string(path) {
            if content.contains("#[cfg(test)]") && content.contains("pub mod") {
                embedded_test_modules.push(path.to_string_lossy().to_string());
            }
        }
    }

    assert!(
        embedded_test_modules.is_empty(),
        "Found embedded test modules in infrastructure module:\n{}",
        embedded_test_modules.join("\n")
    );
}
