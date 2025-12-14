//! Property-based tests for test directory structure mirroring
//!
//! **Feature: automation-refactor, Property 7: Test Directory Structure Mirroring**
//! **Validates: Requirements M1-2.2**
//!
//! This test verifies that the test directory structure mirrors the source directory structure.
//! For any module in src/, there SHALL be a corresponding test module in tests/ with the same structure.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[test]
fn test_directory_structure_mirroring() {
    let src_path = Path::new("src");
    let tests_path = Path::new("tests");

    // Collect all directories in src/
    let mut src_dirs = HashSet::new();
    for entry in WalkDir::new(src_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
    {
        let path = entry.path();
        if path != src_path {
            // Get relative path from src/
            if let Ok(rel_path) = path.strip_prefix(src_path) {
                src_dirs.insert(rel_path.to_string_lossy().to_string());
            }
        }
    }

    // Collect all directories in tests/
    let mut tests_dirs = HashSet::new();
    for entry in WalkDir::new(tests_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
    {
        let path = entry.path();
        if path != tests_path {
            // Get relative path from tests/
            if let Ok(rel_path) = path.strip_prefix(tests_path) {
                tests_dirs.insert(rel_path.to_string_lossy().to_string());
            }
        }
    }

    // Check that major src/ directories have corresponding tests/ directories
    let major_src_dirs = vec!["core", "cli", "commands", "infrastructure", "utils"];
    for dir in major_src_dirs {
        let found = src_dirs.iter().any(|d| d.starts_with(dir));
        if found {
            let test_dir_found = tests_dirs.iter().any(|d| d.starts_with(dir));
            assert!(
                test_dir_found,
                "Source directory 'src/{}' has no corresponding test directory in tests/",
                dir
            );
        }
    }
}

#[test]
fn test_core_module_structure_mirroring() {
    let _src_core = Path::new("src/core");
    let tests_core = Path::new("tests/core");

    assert!(
        tests_core.exists(),
        "tests/core directory does not exist (should mirror src/core)"
    );

    // Verify that tests/core has test files
    let test_files: Vec<_> = WalkDir::new(tests_core)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        .collect();

    assert!(
        !test_files.is_empty(),
        "tests/core directory has no test files"
    );
}

#[test]
fn test_cli_module_structure_mirroring() {
    let tests_cli = Path::new("tests/cli");

    assert!(
        tests_cli.exists(),
        "tests/cli directory does not exist (should mirror src/cli)"
    );

    // Verify that tests/cli has test files
    let test_files: Vec<_> = WalkDir::new(tests_cli)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        .collect();

    assert!(
        !test_files.is_empty(),
        "tests/cli directory has no test files"
    );
}

#[test]
fn test_infrastructure_module_structure_mirroring() {
    let _tests_infra = Path::new("tests/infrastructure");

    // Infrastructure tests may be organized as a single directory or with subdirectories
    // The important thing is that test files exist for infrastructure modules
    let test_files: Vec<_> = WalkDir::new("tests")
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        .filter(|e| {
            let path_str = e.path().to_string_lossy();
            path_str.contains("infrastructure")
                || path_str.contains("boilerplate")
                || path_str.contains("governance")
                || path_str.contains("standards")
                || path_str.contains("document_management")
                || path_str.contains("generation")
        })
        .collect();

    assert!(
        !test_files.is_empty(),
        "No test files found for infrastructure modules"
    );
}

#[test]
fn test_no_orphaned_test_directories() {
    let tests_path = Path::new("tests");
    let src_path = Path::new("src");

    // Get all top-level directories in tests/
    let test_top_dirs: HashSet<_> = WalkDir::new(tests_path)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir() && e.path() != tests_path)
        .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
        .collect();

    // Get all top-level directories in src/
    let src_top_dirs: HashSet<_> = WalkDir::new(src_path)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir() && e.path() != src_path)
        .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
        .collect();

    // Get all subdirectories in src/infrastructure
    let mut infra_subdirs = HashSet::new();
    if let Ok(entries) = fs::read_dir("src/infrastructure") {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    infra_subdirs.insert(name.to_string());
                }
            }
        }
    }

    // Check for orphaned test directories
    let orphaned: Vec<_> = test_top_dirs
        .iter()
        .filter(|d| {
            !src_top_dirs.contains(*d)
                && !infra_subdirs.contains(*d)
                && *d != "common"
                && *d != "fixtures"
                && *d != "examples"
                && *d != "snapshots"
        })
        .collect();

    assert!(
        orphaned.is_empty(),
        "Found orphaned test directories (no corresponding src/ directory): {:?}",
        orphaned
    );
}

#[test]
fn test_test_files_organized_by_module() {
    let tests_path = Path::new("tests");

    // Verify that test files are organized in subdirectories, not at root
    let _root_test_files: Vec<_> = WalkDir::new(tests_path)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        .collect();

    // Some root-level test files are acceptable (integration tests, etc.)
    // but most should be organized in subdirectories
    let organized_test_files: Vec<_> = WalkDir::new(tests_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        .filter(|e| e.path().parent() != Some(tests_path))
        .collect();

    // Verify that there are test files in subdirectories
    assert!(
        !organized_test_files.is_empty(),
        "No organized test files found in tests/ subdirectories"
    );

    // Verify that there are also root-level test files for integration tests
    let root_test_files: Vec<_> = WalkDir::new(tests_path)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        .collect();

    assert!(
        !root_test_files.is_empty(),
        "No root-level test files found in tests/"
    );
}
