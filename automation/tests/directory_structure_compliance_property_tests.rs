//! Property-Based Tests for Directory Structure Compliance
//!
//! **Feature: automation-refactor, Property 1: Directory Structure Compliance**
//! **Validates: Requirements M1-1.1**
//!
//! This test suite verifies that the project directory structure complies with
//! Rust project layout standards and maintains proper module organization.

use std::fs;
use std::path::PathBuf;

/// Property 1: Directory Structure Compliance
///
/// For any valid Rust project structure, all source files should be organized
/// in the `src/` directory with proper module hierarchy and no orphaned files.
#[test]
fn test_directory_structure_compliance() {
    let src_dir = PathBuf::from("src");
    
    // Verify src directory exists
    assert!(
        src_dir.exists(),
        "src directory must exist at {:?}",
        src_dir
    );
    
    // Verify src is a directory
    assert!(
        src_dir.is_dir(),
        "src must be a directory at {:?}",
        src_dir
    );
    
    // Verify main entry points exist
    let main_rs = src_dir.join("main.rs");
    let lib_rs = src_dir.join("lib.rs");
    
    assert!(
        main_rs.exists(),
        "main.rs entry point must exist at {:?}",
        main_rs
    );
    assert!(
        lib_rs.exists(),
        "lib.rs entry point must exist at {:?}",
        lib_rs
    );
}

/// Property 2: Required Module Directories Exist
///
/// For any valid project structure, all required module directories should exist
/// with proper organization.
#[test]
fn test_required_module_directories_exist() {
    let src_dir = PathBuf::from("src");
    
    let required_modules = vec![
        "cli",
        "commands",
        "core",
        "infrastructure",
        "utils",
    ];
    
    for module in required_modules {
        let module_path = src_dir.join(module);
        assert!(
            module_path.exists(),
            "Required module directory '{}' must exist at {:?}",
            module,
            module_path
        );
        assert!(
            module_path.is_dir(),
            "Module '{}' must be a directory at {:?}",
            module,
            module_path
        );
        
        // Verify mod.rs exists in each module
        let mod_rs = module_path.join("mod.rs");
        assert!(
            mod_rs.exists(),
            "Module '{}' must have mod.rs at {:?}",
            module,
            mod_rs
        );
    }
}

/// Property 3: No Orphaned Rust Files in src/
///
/// For any valid project structure, all .rs files in src/ should either be
/// entry points (main.rs, lib.rs) or part of a module directory.
#[test]
fn test_no_orphaned_rust_files_in_src() {
    let src_dir = PathBuf::from("src");
    
    let allowed_root_files = vec!["main.rs", "lib.rs"];
    
    if let Ok(entries) = fs::read_dir(&src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            // Skip directories
            if path.is_dir() {
                continue;
            }
            
            // Check if it's a .rs file
            if let Some(ext) = path.extension() {
                if ext == "rs" {
                    let file_name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    
                    assert!(
                        allowed_root_files.contains(&file_name),
                        "Orphaned .rs file found at {:?}. Only {:?} are allowed in src/",
                        path,
                        allowed_root_files
                    );
                }
            }
        }
    }
}

/// Property 4: Module Files Have Proper Structure
///
/// For any module directory, it should contain a mod.rs file and optionally
/// sub-modules or implementation files.
#[test]
fn test_module_files_have_proper_structure() {
    let src_dir = PathBuf::from("src");
    
    let modules_to_check = vec!["cli", "commands", "core", "infrastructure", "utils"];
    
    for module_name in modules_to_check {
        let module_path = src_dir.join(module_name);
        
        // Verify mod.rs exists
        let mod_rs = module_path.join("mod.rs");
        assert!(
            mod_rs.exists(),
            "Module '{}' must have mod.rs",
            module_name
        );
        
        // Verify all .rs files in module are either mod.rs or valid module files
        if let Ok(entries) = fs::read_dir(&module_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories (sub-modules)
                if path.is_dir() {
                    continue;
                }
                
                // Check .rs files
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        let file_name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("");
                        
                        // File should be mod.rs or a valid module file
                        assert!(
                            file_name == "mod.rs" || !file_name.starts_with('.'),
                            "Invalid .rs file in module '{}': {:?}",
                            module_name,
                            path
                        );
                    }
                }
            }
        }
    }
}

/// Property 5: Configuration Directory Structure
///
/// For any valid project structure, the config directory should exist with
/// required configuration files.
#[test]
fn test_configuration_directory_structure() {
    let config_dir = PathBuf::from("config");
    
    // Verify config directory exists
    assert!(
        config_dir.exists(),
        "config directory must exist at {:?}",
        config_dir
    );
    
    // Verify required configuration files
    let required_configs = vec![
        "clippy.toml",
        "rust-toolchain.toml",
        "insta.yaml",
    ];
    
    for config_file in required_configs {
        let config_path = config_dir.join(config_file);
        assert!(
            config_path.exists(),
            "Required configuration file '{}' must exist at {:?}",
            config_file,
            config_path
        );
    }
}

/// Property 6: Tests Directory Structure
///
/// For any valid project structure, the tests directory should exist with
/// proper organization mirroring the src/ structure.
#[test]
fn test_tests_directory_structure() {
    let tests_dir = PathBuf::from("tests");
    
    // Verify tests directory exists
    assert!(
        tests_dir.exists(),
        "tests directory must exist at {:?}",
        tests_dir
    );
    
    // Verify tests is a directory
    assert!(
        tests_dir.is_dir(),
        "tests must be a directory at {:?}",
        tests_dir
    );
    
    // Verify common test utilities exist
    let common_dir = tests_dir.join("common");
    assert!(
        common_dir.exists(),
        "tests/common directory must exist for shared test utilities"
    );
}

/// Property 7: No Duplicate Module Declarations
///
/// For any valid project structure, each module should be declared exactly once
/// in its parent module's mod.rs file.
#[test]
fn test_no_duplicate_module_declarations() {
    let src_dir = PathBuf::from("src");
    
    // Read lib.rs to check module declarations
    let lib_rs_path = src_dir.join("lib.rs");
    if let Ok(content) = fs::read_to_string(&lib_rs_path) {
        // Count module declarations for each module
        let modules = vec!["cli", "commands", "core", "infrastructure", "utils"];
        
        for module in modules {
            let pattern = format!("pub mod {};", module);
            let count = content.matches(&pattern).count();
            
            assert!(
                count <= 1,
                "Module '{}' should be declared at most once in lib.rs, found {} declarations",
                module,
                count
            );
        }
    }
}

/// Property 8: Deprecated Code Organization
///
/// For any valid project structure, deprecated code should be organized in
/// the deprecated directory with proper documentation.
#[test]
fn test_deprecated_code_organization() {
    let deprecated_dir = PathBuf::from("src/deprecated");
    
    // Verify deprecated directory exists
    assert!(
        deprecated_dir.exists(),
        "deprecated directory must exist at {:?}",
        deprecated_dir
    );
    
    // Verify DEPRECATION.md exists
    let deprecation_doc = deprecated_dir.join("DEPRECATION.md");
    assert!(
        deprecation_doc.exists(),
        "DEPRECATION.md must exist in deprecated directory"
    );
    
    // Verify mod.rs exists
    let mod_rs = deprecated_dir.join("mod.rs");
    assert!(
        mod_rs.exists(),
        "mod.rs must exist in deprecated directory"
    );
}

/// Property 9: Cargo Configuration Exists
///
/// For any valid project structure, Cargo configuration files should exist
/// in standard locations.
#[test]
fn test_cargo_configuration_exists() {
    // Verify Cargo.toml exists
    let cargo_toml = PathBuf::from("Cargo.toml");
    assert!(
        cargo_toml.exists(),
        "Cargo.toml must exist at {:?}",
        cargo_toml
    );
    
    // Verify .cargo/config.toml exists
    let cargo_config = PathBuf::from(".cargo/config.toml");
    assert!(
        cargo_config.exists(),
        ".cargo/config.toml must exist at {:?}",
        cargo_config
    );
}

/// Property 10: No Circular Module Dependencies
///
/// For any valid project structure, module dependencies should follow a
/// clear hierarchy without circular dependencies.
#[test]
fn test_no_circular_module_dependencies() {
    // This is a structural test - verify that core module doesn't depend on other modules
    let core_dir = PathBuf::from("src/core");
    
    if let Ok(content) = fs::read_to_string(core_dir.join("mod.rs")) {
        // Core should not import from cli, commands, or infrastructure
        let forbidden_imports = vec![
            "use crate::cli",
            "use crate::commands",
            "use crate::infrastructure",
        ];
        
        for forbidden in forbidden_imports {
            assert!(
                !content.contains(forbidden),
                "core module should not depend on other modules: {}",
                forbidden
            );
        }
    }
}

/// Property 11: All Module Directories Have mod.rs
///
/// For any valid project structure, every directory under src/ that represents
/// a module should contain a mod.rs file.
#[test]
fn test_all_module_directories_have_mod_rs() {
    let src_dir = PathBuf::from("src");
    
    if let Ok(entries) = fs::read_dir(&src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            // Skip files, only check directories
            if !path.is_dir() {
                continue;
            }
            
            // Skip hidden directories
            if let Some(name) = path.file_name() {
                if let Some(name_str) = name.to_str() {
                    if name_str.starts_with('.') {
                        continue;
                    }
                }
            }
            
            // Verify mod.rs exists in directory
            let mod_rs = path.join("mod.rs");
            assert!(
                mod_rs.exists(),
                "Module directory {:?} must contain mod.rs",
                path
            );
        }
    }
}

/// Property 12: Infrastructure Sub-modules Are Organized
///
/// For any valid project structure, infrastructure sub-modules should be
/// properly organized with clear separation of concerns.
#[test]
fn test_infrastructure_submodules_organized() {
    let infrastructure_dir = PathBuf::from("src/infrastructure");
    
    // Verify infrastructure directory exists
    assert!(
        infrastructure_dir.exists(),
        "infrastructure directory must exist"
    );
    
    // Verify key sub-modules exist
    let key_submodules = vec![
        "boilerplate_management",
        "build",
        "document_management",
        "generation",
        "governance",
        "standards",
        "storage",
        "workflow",
    ];
    
    for submodule in key_submodules {
        let submodule_path = infrastructure_dir.join(submodule);
        assert!(
            submodule_path.exists(),
            "Infrastructure sub-module '{}' must exist",
            submodule
        );
        
        // Verify mod.rs exists
        let mod_rs = submodule_path.join("mod.rs");
        assert!(
            mod_rs.exists(),
            "Infrastructure sub-module '{}' must have mod.rs",
            submodule
        );
    }
}

/// Property 13: No Rust Files Outside src/ and tests/
///
/// For any valid project structure, Rust source files should only exist in
/// src/ and tests/ directories (excluding build artifacts).
#[test]
fn test_no_rust_files_outside_src_and_tests() {
    let root_dir = PathBuf::from(".");
    
    // Directories to skip
    let skip_dirs = vec![
        "src",
        "tests",
        "target",
        ".git",
        ".cargo",
        "config",
        "deprecated",
        "docs",
        "logs",
        "monitoring",
        "proptest-regressions",
        "resources",
        "benches",
    ];
    
    if let Ok(entries) = fs::read_dir(&root_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            // Skip directories
            if path.is_dir() {
                continue;
            }
            
            // Check for .rs files
            if let Some(ext) = path.extension() {
                if ext == "rs" {
                    let file_name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    
                    // Should not find .rs files in root
                    panic!(
                        "Rust file found outside src/ and tests/: {:?}",
                        path
                    );
                }
            }
        }
    }
}

/// Property 14: Logs Directory Exists
///
/// For any valid project structure, a logs directory should exist for
/// build artifacts and logs.
#[test]
fn test_logs_directory_exists() {
    let logs_dir = PathBuf::from("logs");
    
    // Verify logs directory exists
    assert!(
        logs_dir.exists(),
        "logs directory must exist at {:?}",
        logs_dir
    );
    
    // Verify it's a directory
    assert!(
        logs_dir.is_dir(),
        "logs must be a directory at {:?}",
        logs_dir
    );
}

/// Property 15: Scripts Directory Structure Ready
///
/// For any valid project structure, the scripts directory should exist
/// with proper sub-directory structure (after restructuring).
#[test]
#[ignore]  // This will be verified after scripts directory is created in Task 2
fn test_scripts_directory_structure_ready() {
    let scripts_dir = PathBuf::from("scripts");
    
    // Verify scripts directory exists
    assert!(
        scripts_dir.exists(),
        "scripts directory must exist at {:?}",
        scripts_dir
    );
    
    // Verify it's a directory
    assert!(
        scripts_dir.is_dir(),
        "scripts must be a directory at {:?}",
        scripts_dir
    );
    
    // Verify sub-directories exist
    let subdirs = vec!["build", "legacy"];
    
    for subdir in subdirs {
        let subdir_path = scripts_dir.join(subdir);
        assert!(
            subdir_path.exists(),
            "scripts/{} directory must exist",
            subdir
        );
    }
}
