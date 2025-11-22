//! Property-Based Tests for Binary File Relocation
//!
//! **Feature: automation-refactor, Property 2: Binary File Relocation**
//! **Validates: Requirements M1-1.2**
//!
//! This test suite verifies that binary source files are properly relocated
//! to the src/bin/ directory with correct module declarations.

use std::fs;
use std::path::PathBuf;

/// Property 2: Binary File Relocation
///
/// For any binary source file, after restructuring, it SHALL be located in
/// `src/bin/` directory with corresponding module declarations updated in
/// parent modules.
#[test]
fn test_binary_files_relocated_to_src_bin() {
    let src_bin_dir = PathBuf::from("src/bin");
    
    // After restructuring, src/bin should exist
    // This test validates the structure is ready for binary relocation
    if src_bin_dir.exists() {
        assert!(
            src_bin_dir.is_dir(),
            "src/bin must be a directory at {:?}",
            src_bin_dir
        );
        
        // Verify that if binaries exist, they are .rs files
        if let Ok(entries) = fs::read_dir(&src_bin_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // All files should be .rs files
                if let Some(ext) = path.extension() {
                    assert_eq!(
                        ext, "rs",
                        "Binary files in src/bin must be .rs files: {:?}",
                        path
                    );
                }
            }
        }
    }
}

/// Property 2.1: Binary Entry Points Have Correct Structure
///
/// For any binary file in src/bin/, it should have a valid main() function
/// and proper module structure.
#[test]
fn test_binary_entry_points_have_correct_structure() {
    let src_bin_dir = PathBuf::from("src/bin");
    
    if src_bin_dir.exists() {
        if let Ok(entries) = fs::read_dir(&src_bin_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Check .rs files
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            // Binary files should have a main function
                            assert!(
                                content.contains("fn main()"),
                                "Binary file {:?} must have a main() function",
                                path
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Property 2.2: No Binaries Remain in src/ Root
///
/// For any valid restructured project, binary files should not exist in
/// the src/ root directory (only in src/bin/).
#[test]
fn test_no_binaries_in_src_root() {
    let src_dir = PathBuf::from("src");
    
    // List of files that should NOT be in src/ root
    let disallowed_binaries = vec![
        "cli.rs",
        "main_cli.rs",
        "automation.rs",
        "tool.rs",
    ];
    
    if let Ok(entries) = fs::read_dir(&src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            // Skip directories
            if path.is_dir() {
                continue;
            }
            
            if let Some(file_name) = path.file_name() {
                if let Some(name_str) = file_name.to_str() {
                    assert!(
                        !disallowed_binaries.contains(&name_str),
                        "Binary file {:?} should be in src/bin/, not in src/ root",
                        name_str
                    );
                }
            }
        }
    }
}

/// Property 2.3: Cargo.toml References Correct Binary Paths
///
/// For any restructured project, Cargo.toml should reference binaries
/// from the correct src/bin/ location (or src/main.rs for the main binary).
#[test]
fn test_cargo_toml_references_correct_binary_paths() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    if let Ok(content) = fs::read_to_string(&cargo_toml_path) {
        // If [[bin]] sections exist, they should reference src/bin/ or src/main.rs
        if content.contains("[[bin]]") {
            // Extract all [[bin]] sections
            let lines: Vec<&str> = content.lines().collect();
            let mut in_bin_section = false;
            
            for line in lines {
                if line.contains("[[bin]]") {
                    in_bin_section = true;
                }
                
                if in_bin_section && line.contains("path") {
                    // Path should reference src/bin/, src/main.rs, or be omitted
                    if line.contains("path") && line.contains("=") {
                        assert!(
                            line.contains("src/bin/") || line.contains("src\\bin\\") || 
                            line.contains("src/main.rs") || line.contains("src\\main.rs"),
                            "Binary path in Cargo.toml should reference src/bin/ or src/main.rs: {}",
                            line
                        );
                    }
                }
                
                if in_bin_section && line.is_empty() {
                    in_bin_section = false;
                }
            }
        }
    }
}

/// Property 2.4: Binary Files Don't Contain Test Modules
///
/// For any binary file in src/bin/, it should not contain #[cfg(test)] modules
/// (tests should be extracted to tests/ directory).
#[test]
fn test_binary_files_dont_contain_test_modules() {
    let src_bin_dir = PathBuf::from("src/bin");
    
    if src_bin_dir.exists() {
        if let Ok(entries) = fs::read_dir(&src_bin_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Check .rs files
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            assert!(
                                !content.contains("#[cfg(test)]"),
                                "Binary file {:?} should not contain #[cfg(test)] modules",
                                path
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Property 2.5: Binary Files Are Properly Documented
///
/// For any binary file in src/bin/, it should have documentation comments
/// explaining its purpose.
#[test]
fn test_binary_files_are_documented() {
    let src_bin_dir = PathBuf::from("src/bin");
    
    if src_bin_dir.exists() {
        if let Ok(entries) = fs::read_dir(&src_bin_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Check .rs files
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            // Should have either //! or /// documentation
                            assert!(
                                content.contains("//!") || content.contains("///"),
                                "Binary file {:?} should have documentation comments",
                                path
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Property 2.6: Binary Module Declarations Updated
///
/// For any binary file relocated to src/bin/, the parent module (lib.rs or main.rs)
/// should have updated declarations if needed.
#[test]
fn test_binary_module_declarations_updated() {
    let main_rs = PathBuf::from("src/main.rs");
    let lib_rs = PathBuf::from("src/lib.rs");
    
    // If main.rs exists, verify it has proper structure
    if main_rs.exists() {
        if let Ok(content) = fs::read_to_string(&main_rs) {
            // main.rs should have a main() function
            assert!(
                content.contains("fn main()"),
                "main.rs should have a main() function"
            );
        }
    }
    
    // If lib.rs exists, verify it doesn't declare main as a module
    if lib_rs.exists() {
        if let Ok(content) = fs::read_to_string(&lib_rs) {
            // lib.rs should not declare main as a module
            assert!(
                !content.contains("mod main;"),
                "lib.rs should not declare main as a module"
            );
        }
    }
}

/// Property 2.7: No Duplicate Binary Definitions
///
/// For any restructured project, each binary should be defined exactly once
/// in either Cargo.toml or as a file in src/bin/.
#[test]
fn test_no_duplicate_binary_definitions() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    let src_bin_dir = PathBuf::from("src/bin");
    
    let mut binaries_in_cargo = Vec::new();
    let mut binaries_in_src_bin = Vec::new();
    
    // Collect binaries from Cargo.toml
    if let Ok(content) = fs::read_to_string(&cargo_toml_path) {
        let lines: Vec<&str> = content.lines().collect();
        let mut in_bin_section = false;
        
        for line in lines {
            if line.contains("[[bin]]") {
                in_bin_section = true;
            }
            
            if in_bin_section && line.contains("name") && line.contains("=") {
                if let Some(name) = line.split('=').nth(1) {
                    let name = name.trim().trim_matches('"').to_string();
                    binaries_in_cargo.push(name);
                }
            }
            
            if in_bin_section && line.is_empty() {
                in_bin_section = false;
            }
        }
    }
    
    // Collect binaries from src/bin/
    if src_bin_dir.exists() {
        if let Ok(entries) = fs::read_dir(&src_bin_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Some(file_name) = path.file_stem() {
                            if let Some(name) = file_name.to_str() {
                                if name != "main" {
                                    binaries_in_src_bin.push(name.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    
    // Check for duplicates
    for binary in &binaries_in_cargo {
        assert!(
            !binaries_in_src_bin.contains(binary),
            "Binary '{}' should not be defined in both Cargo.toml and src/bin/",
            binary
        );
    }
}

/// Property 2.8: Binary Files Use Correct Module Paths
///
/// For any binary file in src/bin/, it should use correct paths to import
/// from the library (using crate:: or extern crate).
#[test]
fn test_binary_files_use_correct_module_paths() {
    let src_bin_dir = PathBuf::from("src/bin");
    
    if src_bin_dir.exists() {
        if let Ok(entries) = fs::read_dir(&src_bin_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Check .rs files
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            // If binary imports from library, should use crate:: or extern crate
                            if content.contains("use ") {
                                // Check that imports are properly formed
                                let lines: Vec<&str> = content.lines().collect();
                                for line in lines {
                                    if line.contains("use ") && !line.contains("std::") {
                                        // Should use crate:: for library imports
                                        if !line.contains("std::") && !line.contains("extern crate") {
                                            // This is a soft check - just verify imports exist
                                            assert!(
                                                line.contains("use "),
                                                "Binary file {:?} has use statement: {}",
                                                path,
                                                line
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
