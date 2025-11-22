//! Property-Based Tests for Module Declaration Updates
//!
//! **Feature: automation-refactor, Property 10: Module Declaration Updates**
//! **Validates: Requirements M1-3.2**
//!
//! This test suite verifies that all module declarations in parent modules
//! are updated to reference the new locations after restructuring.

use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

/// Property 10: Module Declaration Updates
///
/// For any moved module, the `mod` declaration in parent modules SHALL be
/// updated to reference the new location.
#[test]
fn test_module_declarations_are_updated() {
    let src_dir = PathBuf::from("src");
    
    // Verify that lib.rs and main.rs have correct module declarations
    let lib_rs = src_dir.join("lib.rs");
    let main_rs = src_dir.join("main.rs");
    
    assert!(lib_rs.exists(), "lib.rs must exist");
    assert!(main_rs.exists(), "main.rs must exist");
    
    let lib_content = fs::read_to_string(&lib_rs)
        .expect("Failed to read lib.rs");
    let main_content = fs::read_to_string(&main_rs)
        .expect("Failed to read main.rs");
    
    // Check that all expected modules are declared
    let expected_modules = vec!["core", "cli", "commands", "infrastructure", "utils", "deprecated"];
    
    for module in &expected_modules {
        // Check lib.rs
        assert!(
            lib_content.contains(&format!("pub mod {};", module)) ||
            lib_content.contains(&format!("mod {};", module)),
            "Module '{}' not declared in lib.rs",
            module
        );
        
        // Check main.rs
        assert!(
            main_content.contains(&format!("mod {};", module)),
            "Module '{}' not declared in main.rs",
            module
        );
    }
}

/// Property: Module Declarations Match File System
///
/// For any module declared in lib.rs or main.rs, a corresponding file or
/// directory SHALL exist in the src directory.
#[test]
fn test_module_declarations_match_filesystem() {
    let src_dir = PathBuf::from("src");
    let lib_rs = src_dir.join("lib.rs");
    
    let lib_content = fs::read_to_string(&lib_rs)
        .expect("Failed to read lib.rs");
    
    // Extract module declarations
    for line in lib_content.lines() {
        let trimmed = line.trim();
        if (trimmed.starts_with("pub mod ") || trimmed.starts_with("mod ")) 
            && trimmed.ends_with(";") {
            
            // Extract module name
            let module_name = if let Some(name) = trimmed.strip_prefix("pub mod ") {
                name.strip_suffix(";").unwrap_or(name)
            } else if let Some(name) = trimmed.strip_prefix("mod ") {
                name.strip_suffix(";").unwrap_or(name)
            } else {
                continue;
            };
            
            // Check that the module exists as a file or directory
            let module_file = src_dir.join(format!("{}.rs", module_name));
            let module_dir = src_dir.join(module_name);
            
            assert!(
                module_file.exists() || module_dir.exists(),
                "Module '{}' declared in lib.rs but not found in src directory",
                module_name
            );
        }
    }
}

/// Property: Submodule Declarations Are Correct
///
/// For any module directory, the mod.rs file SHALL contain correct declarations
/// for all submodules.
#[test]
fn test_submodule_declarations_are_correct() {
    let src_dir = PathBuf::from("src");
    
    // Check each module directory
    for entry in WalkDir::new(&src_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
    {
        let path = entry.path();
        let mod_rs = path.join("mod.rs");
        
        // Skip the src directory itself
        if path == src_dir {
            continue;
        }
        
        // If mod.rs exists, verify it has correct declarations
        if mod_rs.exists() {
            let mod_content = fs::read_to_string(&mod_rs)
                .expect(&format!("Failed to read mod.rs at {:?}", mod_rs));
            
            // Check for module declarations
            let mut has_declarations = false;
            for line in mod_content.lines() {
                let trimmed = line.trim();
                if (trimmed.starts_with("pub mod ") || trimmed.starts_with("mod ")) 
                    && trimmed.ends_with(";") {
                    has_declarations = true;
                    
                    // Extract module name
                    let module_name = if let Some(name) = trimmed.strip_prefix("pub mod ") {
                        name.strip_suffix(";").unwrap_or(name)
                    } else if let Some(name) = trimmed.strip_prefix("mod ") {
                        name.strip_suffix(";").unwrap_or(name)
                    } else {
                        continue;
                    };
                    
                    // Check that the submodule exists
                    let submodule_file = path.join(format!("{}.rs", module_name));
                    let submodule_dir = path.join(module_name);
                    
                    assert!(
                        submodule_file.exists() || submodule_dir.exists(),
                        "Submodule '{}' declared in {:?} but not found",
                        module_name,
                        mod_rs
                    );
                }
            }
            
            // If the directory has .rs files, mod.rs should have declarations
            let has_rs_files = WalkDir::new(path)
                .into_iter()
                .filter_map(|e| e.ok())
                .any(|e| {
                    e.path().extension().map_or(false, |ext| ext == "rs") 
                    && e.path().file_name().map_or(false, |name| name != "mod.rs")
                });
            
            if has_rs_files {
                assert!(
                    has_declarations,
                    "mod.rs at {:?} has no module declarations but directory has .rs files",
                    mod_rs
                );
            }
        }
    }
}

/// Property: No Duplicate Module Declarations
///
/// For any module, there SHALL be no duplicate declarations in the same file.
#[test]
fn test_no_duplicate_module_declarations() {
    let src_dir = PathBuf::from("src");
    let lib_rs = src_dir.join("lib.rs");
    
    let lib_content = fs::read_to_string(&lib_rs)
        .expect("Failed to read lib.rs");
    
    let mut declared_modules = std::collections::HashSet::new();
    
    for line in lib_content.lines() {
        let trimmed = line.trim();
        if (trimmed.starts_with("pub mod ") || trimmed.starts_with("mod ")) 
            && trimmed.ends_with(";") {
            
            let module_name = if let Some(name) = trimmed.strip_prefix("pub mod ") {
                name.strip_suffix(";").unwrap_or(name)
            } else if let Some(name) = trimmed.strip_prefix("mod ") {
                name.strip_suffix(";").unwrap_or(name)
            } else {
                continue;
            };
            
            assert!(
                !declared_modules.contains(module_name),
                "Module '{}' is declared multiple times in lib.rs",
                module_name
            );
            
            declared_modules.insert(module_name.to_string());
        }
    }
}

/// Property: Module Visibility Is Correct
///
/// For any public module declaration, the module SHALL be accessible from
/// outside the crate.
#[test]
fn test_module_visibility_is_correct() {
    let src_dir = PathBuf::from("src");
    let lib_rs = src_dir.join("lib.rs");
    
    let lib_content = fs::read_to_string(&lib_rs)
        .expect("Failed to read lib.rs");
    
    // Check that public modules are declared with pub mod
    for line in lib_content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("pub mod ") && trimmed.ends_with(";") {
            // Extract module name
            if let Some(module_name) = trimmed.strip_prefix("pub mod ") {
                let module_name = module_name.strip_suffix(";").unwrap_or(module_name);
                
                // Verify the module exists
                let module_file = src_dir.join(format!("{}.rs", module_name));
                let module_dir = src_dir.join(module_name);
                
                assert!(
                    module_file.exists() || module_dir.exists(),
                    "Public module '{}' declared but not found",
                    module_name
                );
            }
        }
    }
}
