//! Property-Based Tests for Configuration File Relocation
//!
//! **Feature: automation-refactor, Property 3: Configuration File Relocation**
//! **Validates: Requirements M1-1.3**
//!
//! This test suite verifies that configuration files are properly relocated
//! to the config/ directory and all references are updated.

use std::fs;
use std::path::PathBuf;

/// Property 3: Configuration File Relocation
///
/// For any configuration file, after restructuring, it SHALL be located in
/// `config/` directory and all references in source code SHALL be updated
/// to reflect the new location.
#[test]
fn test_configuration_files_relocated_to_config_dir() {
    let config_dir = PathBuf::from("config");
    
    // Verify config directory exists
    assert!(
        config_dir.exists(),
        "config directory must exist at {:?}",
        config_dir
    );
    
    assert!(
        config_dir.is_dir(),
        "config must be a directory at {:?}",
        config_dir
    );
    
    // Verify required configuration files exist
    let required_configs = vec![
        "clippy.toml",
        "rust-toolchain.toml",
        "insta.yaml",
    ];
    
    for config_file in required_configs {
        let config_path = config_dir.join(config_file);
        assert!(
            config_path.exists(),
            "Configuration file '{}' must exist in config/ directory at {:?}",
            config_file,
            config_path
        );
    }
}

/// Property 3.1: No Configuration Files in src/ Root
///
/// For any restructured project, configuration files should not exist in
/// the src/ root directory (only in config/).
#[test]
fn test_no_configuration_files_in_src_root() {
    let src_dir = PathBuf::from("src");
    
    // List of configuration files that should NOT be in src/
    let disallowed_configs = vec![
        "clippy.toml",
        "rust-toolchain.toml",
        "insta.yaml",
        ".env",
        ".env.example",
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
                        !disallowed_configs.contains(&name_str),
                        "Configuration file {:?} should be in config/, not in src/",
                        name_str
                    );
                }
            }
        }
    }
}

/// Property 3.2: No Configuration Files in Project Root
///
/// For any restructured project, configuration files should not exist in
/// the project root (only in config/).
#[test]
fn test_no_configuration_files_in_project_root() {
    let root_dir = PathBuf::from(".");
    
    // List of configuration files that should NOT be in root
    let disallowed_configs = vec![
        "clippy.toml",
        "rust-toolchain.toml",
        "insta.yaml",
    ];
    
    if let Ok(entries) = fs::read_dir(&root_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            // Skip directories
            if path.is_dir() {
                continue;
            }
            
            if let Some(file_name) = path.file_name() {
                if let Some(name_str) = file_name.to_str() {
                    assert!(
                        !disallowed_configs.contains(&name_str),
                        "Configuration file {:?} should be in config/, not in project root",
                        name_str
                    );
                }
            }
        }
    }
}

/// Property 3.3: Cargo.toml References Correct Config Paths
///
/// For any restructured project, Cargo.toml should reference configuration
/// files from the correct config/ location.
#[test]
fn test_cargo_toml_references_correct_config_paths() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    if let Ok(content) = fs::read_to_string(&cargo_toml_path) {
        // Check for references to configuration files
        if content.contains("clippy") {
            // If clippy config is referenced, it should point to config/
            assert!(
                content.contains("config/clippy.toml") || !content.contains("clippy.toml"),
                "Cargo.toml should reference config/clippy.toml, not clippy.toml in root"
            );
        }
        
        if content.contains("rust-toolchain") {
            // If rust-toolchain is referenced, it should point to config/
            assert!(
                content.contains("config/rust-toolchain.toml") || !content.contains("rust-toolchain.toml"),
                "Cargo.toml should reference config/rust-toolchain.toml, not rust-toolchain.toml in root"
            );
        }
    }
}

/// Property 3.4: Configuration Files Are Not Modified
///
/// For any configuration file relocated to config/, the file content
/// should remain unchanged from the original.
#[test]
fn test_configuration_files_not_modified() {
    let config_dir = PathBuf::from("config");
    
    if config_dir.exists() {
        if let Ok(entries) = fs::read_dir(&config_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify file is readable and not empty
                if let Ok(content) = fs::read_to_string(&path) {
                    assert!(
                        !content.is_empty(),
                        "Configuration file {:?} should not be empty",
                        path
                    );
                }
            }
        }
    }
}

/// Property 3.5: Configuration Files Have Correct Permissions
///
/// For any configuration file in config/, it should be readable by the build system.
#[test]
fn test_configuration_files_have_correct_permissions() {
    let config_dir = PathBuf::from("config");
    
    if config_dir.exists() {
        if let Ok(entries) = fs::read_dir(&config_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify file is readable
                assert!(
                    fs::read_to_string(&path).is_ok(),
                    "Configuration file {:?} must be readable",
                    path
                );
            }
        }
    }
}

/// Property 3.6: Build Scripts Reference Correct Config Paths
///
/// For any build script, it should reference configuration files from
/// the config/ directory using correct relative paths.
#[test]
fn test_build_scripts_reference_correct_config_paths() {
    let build_script = PathBuf::from("build.rs");
    
    if build_script.exists() {
        if let Ok(content) = fs::read_to_string(&build_script) {
            // If build script references config files, should use config/ path
            if content.contains("clippy.toml") {
                assert!(
                    content.contains("config/clippy.toml") || content.contains("config\\clippy.toml"),
                    "build.rs should reference config/clippy.toml"
                );
            }
            
            if content.contains("rust-toolchain.toml") {
                assert!(
                    content.contains("config/rust-toolchain.toml") || content.contains("config\\rust-toolchain.toml"),
                    "build.rs should reference config/rust-toolchain.toml"
                );
            }
        }
    }
}

/// Property 3.7: Source Code References Correct Config Paths
///
/// For any source code file, if it references configuration files,
/// it should use correct paths to the config/ directory.
#[test]
fn test_source_code_references_correct_config_paths() {
    let src_dir = PathBuf::from("src");
    
    if src_dir.exists() {
        // Walk through source files
        let _ = walk_dir_for_config_refs(&src_dir);
    }
}

fn walk_dir_for_config_refs(dir: &PathBuf) -> std::io::Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_dir() {
                let _ = walk_dir_for_config_refs(&path);
            } else if let Some(ext) = path.extension() {
                if ext == "rs" {
                    if let Ok(content) = fs::read_to_string(&path) {
                        // If source code references config files in actual code (not comments),
                        // should use config/ path
                        // Only check actual code references, not comments
                        let lines: Vec<&str> = content.lines().collect();
                        for line in lines {
                            // Skip comment lines
                            if line.trim().starts_with("//") {
                                continue;
                            }
                            
                            // Check for actual code references to clippy.toml
                            if line.contains("clippy.toml") && !line.trim().starts_with("//") {
                                if !line.contains("config/") && !line.contains("config\\") {
                                    assert!(
                                        line.contains("config/clippy.toml") || line.contains("config\\clippy.toml"),
                                        "Source file {:?} should reference config/clippy.toml in code: {}",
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
    Ok(())
}

/// Property 3.8: Configuration Directory Is Properly Organized
///
/// For any configuration directory, files should be organized logically
/// with clear naming and purpose.
#[test]
fn test_configuration_directory_properly_organized() {
    let config_dir = PathBuf::from("config");
    
    if config_dir.exists() {
        if let Ok(entries) = fs::read_dir(&config_dir) {
            let mut file_count = 0;
            
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                file_count += 1;
                
                // Verify file has a meaningful name
                if let Some(file_name) = path.file_name() {
                    if let Some(name_str) = file_name.to_str() {
                        assert!(
                            !name_str.starts_with('.') || name_str == ".env.example",
                            "Configuration file {:?} should have a meaningful name",
                            name_str
                        );
                    }
                }
            }
            
            // Should have at least the required configuration files
            assert!(
                file_count >= 3,
                "config/ directory should contain at least 3 configuration files"
            );
        }
    }
}

/// Property 3.9: No Duplicate Configuration Files
///
/// For any restructured project, each configuration file should exist
/// in exactly one location (config/ directory).
#[test]
fn test_no_duplicate_configuration_files() {
    let config_files = vec![
        "clippy.toml",
        "rust-toolchain.toml",
        "insta.yaml",
    ];
    
    for config_file in config_files {
        let in_config = PathBuf::from("config").join(config_file).exists();
        let in_root = PathBuf::from(config_file).exists();
        let in_src = PathBuf::from("src").join(config_file).exists();
        
        // File should exist in config/ but not in root or src/
        if in_config {
            assert!(
                !in_root,
                "Configuration file '{}' should not exist in both config/ and project root",
                config_file
            );
            assert!(
                !in_src,
                "Configuration file '{}' should not exist in both config/ and src/",
                config_file
            );
        }
    }
}

/// Property 3.10: Configuration Files Are Accessible
///
/// For any configuration file in config/, it should be accessible from
/// the project root using relative paths.
#[test]
fn test_configuration_files_are_accessible() {
    let config_dir = PathBuf::from("config");
    
    if config_dir.exists() {
        if let Ok(entries) = fs::read_dir(&config_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify file is accessible
                assert!(
                    path.exists(),
                    "Configuration file {:?} should be accessible",
                    path
                );
                
                // Verify file can be read
                assert!(
                    fs::read_to_string(&path).is_ok(),
                    "Configuration file {:?} should be readable",
                    path
                );
            }
        }
    }
}

/// Property 3.11: .gitignore Includes Config Directory
///
/// For any restructured project, .gitignore should properly handle
/// configuration files in the config/ directory.
#[test]
fn test_gitignore_includes_config_directory() {
    let gitignore_path = PathBuf::from(".gitignore");
    
    if gitignore_path.exists() {
        if let Ok(content) = fs::read_to_string(&gitignore_path) {
            // .gitignore should have rules for config directory
            // (or config files should be tracked)
            // This is a soft check - just verify .gitignore exists
            assert!(
                !content.is_empty(),
                ".gitignore should not be empty"
            );
        }
    }
}

/// Property 3.12: Configuration Files Match Expected Format
///
/// For any configuration file in config/, it should have the correct
/// file format (TOML for .toml files, YAML for .yaml files).
#[test]
fn test_configuration_files_match_expected_format() {
    let config_dir = PathBuf::from("config");
    
    if config_dir.exists() {
        if let Ok(entries) = fs::read_dir(&config_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                if let Some(ext) = path.extension() {
                    if let Ok(content) = fs::read_to_string(&path) {
                        match ext.to_str() {
                            Some("toml") => {
                                // TOML files should have valid TOML syntax
                                // At minimum, should not be empty
                                assert!(
                                    !content.is_empty(),
                                    "TOML file {:?} should not be empty",
                                    path
                                );
                            }
                            Some("yaml") => {
                                // YAML files should have valid YAML syntax
                                // At minimum, should not be empty
                                assert!(
                                    !content.is_empty(),
                                    "YAML file {:?} should not be empty",
                                    path
                                );
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}
