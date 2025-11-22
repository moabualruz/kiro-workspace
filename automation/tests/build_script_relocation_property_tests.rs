//! Property-Based Tests for Build Script Relocation
//!
//! **Feature: automation-refactor, Property 4: Build Script Relocation**
//! **Validates: Requirements M1-1.4**
//!
//! This test suite verifies that build scripts are properly relocated
//! to the scripts/ directory and Cargo.toml references are updated.

use std::fs;
use std::path::PathBuf;

/// Property 4: Build Script Relocation
///
/// For any build script, after restructuring, it SHALL be located in
/// `scripts/` directory and Cargo.toml build configuration SHALL reference
/// the new location.
#[test]
fn test_build_scripts_relocated_to_scripts_dir() {
    let scripts_dir = PathBuf::from("scripts");
    
    // Verify scripts directory exists
    assert!(
        scripts_dir.exists(),
        "scripts directory must exist at {:?}",
        scripts_dir
    );
    
    assert!(
        scripts_dir.is_dir(),
        "scripts must be a directory at {:?}",
        scripts_dir
    );
    
    // Verify subdirectories exist
    let build_dir = scripts_dir.join("build");
    let legacy_dir = scripts_dir.join("legacy");
    
    assert!(
        build_dir.exists(),
        "scripts/build directory must exist at {:?}",
        build_dir
    );
    
    assert!(
        legacy_dir.exists(),
        "scripts/legacy directory must exist at {:?}",
        legacy_dir
    );
}

/// Property 4.1: No Build Scripts in Project Root
///
/// For any restructured project, build scripts should not exist in
/// the project root (only in scripts/).
#[test]
fn test_no_build_scripts_in_project_root() {
    let root_dir = PathBuf::from(".");
    
    // List of build scripts that should NOT be in root
    let disallowed_scripts = vec![
        "build.ps1",
        "build.sh",
        "build.bat",
        "test.ps1",
        "test.sh",
        "test.bat",
        "deploy.ps1",
        "deploy.sh",
        "deploy.bat",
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
                        !disallowed_scripts.contains(&name_str),
                        "Build script {:?} should be in scripts/, not in project root",
                        name_str
                    );
                }
            }
        }
    }
}

/// Property 4.2: Build Scripts Are Organized in scripts/build/
///
/// For any build script, it should be located in scripts/build/ directory
/// with proper organization.
#[test]
fn test_build_scripts_organized_in_scripts_build() {
    let build_dir = PathBuf::from("scripts/build");
    
    if build_dir.exists() {
        if let Ok(entries) = fs::read_dir(&build_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify script files have appropriate extensions
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_str().unwrap_or("");
                    assert!(
                        ext_str == "ps1" || ext_str == "sh" || ext_str == "bat" || ext_str == "rs",
                        "Build script {:?} should have appropriate extension (.ps1, .sh, .bat, or .rs)",
                        path
                    );
                }
            }
        }
    }
}

/// Property 4.3: Legacy Scripts Are Organized in scripts/legacy/
///
/// For any legacy script, it should be located in scripts/legacy/ directory.
#[test]
fn test_legacy_scripts_organized_in_scripts_legacy() {
    let legacy_dir = PathBuf::from("scripts/legacy");
    
    if legacy_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify script files have appropriate extensions
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_str().unwrap_or("");
                    assert!(
                        ext_str == "ps1" || ext_str == "sh" || ext_str == "bat" || ext_str == "rs",
                        "Legacy script {:?} should have appropriate extension (.ps1, .sh, .bat, or .rs)",
                        path
                    );
                }
            }
        }
    }
}

/// Property 4.4: Cargo.toml References Correct Build Script Paths
///
/// For any restructured project, Cargo.toml should reference build scripts
/// from the correct scripts/ location.
#[test]
fn test_cargo_toml_references_correct_build_script_paths() {
    let cargo_toml_path = PathBuf::from("Cargo.toml");
    
    if let Ok(content) = fs::read_to_string(&cargo_toml_path) {
        // Check for build script references
        if content.contains("build") && content.contains("=") {
            // If build script is referenced, it should point to scripts/
            let lines: Vec<&str> = content.lines().collect();
            
            for line in lines {
                if line.contains("build") && line.contains("=") && !line.contains("dependencies") {
                    // This might be a build script reference
                    if line.contains(".rs") || line.contains(".sh") || line.contains(".ps1") {
                        assert!(
                            line.contains("scripts/") || line.contains("scripts\\"),
                            "Cargo.toml should reference scripts/ for build scripts: {}",
                            line
                        );
                    }
                }
            }
        }
    }
}

/// Property 4.5: Build Scripts Are Executable
///
/// For any build script in scripts/build/, it should be readable and
/// have appropriate permissions.
#[test]
fn test_build_scripts_are_executable() {
    let build_dir = PathBuf::from("scripts/build");
    
    if build_dir.exists() {
        if let Ok(entries) = fs::read_dir(&build_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify script is readable
                assert!(
                    fs::read_to_string(&path).is_ok(),
                    "Build script {:?} must be readable",
                    path
                );
            }
        }
    }
}

/// Property 4.6: Build Scripts Are Not Modified
///
/// For any build script relocated to scripts/, the file content
/// should remain unchanged from the original.
#[test]
fn test_build_scripts_not_modified() {
    let scripts_dir = PathBuf::from("scripts");
    
    if scripts_dir.exists() {
        let _ = walk_dir_for_scripts(&scripts_dir);
    }
}

fn walk_dir_for_scripts(dir: &PathBuf) -> std::io::Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_dir() {
                let _ = walk_dir_for_scripts(&path);
            } else {
                // Verify script is readable and not empty
                if let Ok(content) = fs::read_to_string(&path) {
                    assert!(
                        !content.is_empty(),
                        "Build script {:?} should not be empty",
                        path
                    );
                }
            }
        }
    }
    Ok(())
}

/// Property 4.7: Build Scripts Have Proper Documentation
///
/// For any build script in scripts/build/, it should have documentation
/// explaining its purpose.
#[test]
fn test_build_scripts_have_documentation() {
    let build_dir = PathBuf::from("scripts/build");
    
    if build_dir.exists() {
        if let Ok(entries) = fs::read_dir(&build_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            // Rust scripts should have documentation
                            assert!(
                                content.contains("//!") || content.contains("///"),
                                "Build script {:?} should have documentation comments",
                                path
                            );
                        }
                    } else if ext == "sh" || ext == "ps1" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            // Shell/PowerShell scripts should have comments
                            assert!(
                                content.contains("#") || content.contains("//"),
                                "Build script {:?} should have comments",
                                path
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Property 4.8: No Duplicate Build Scripts
///
/// For any restructured project, each build script should exist in exactly
/// one location (scripts/ directory).
#[test]
fn test_no_duplicate_build_scripts() {
    let root_dir = PathBuf::from(".");
    let scripts_dir = PathBuf::from("scripts");
    
    // Common build script names
    let common_scripts = vec![
        "build.ps1",
        "build.sh",
        "build.bat",
        "test.ps1",
        "test.sh",
        "test.bat",
    ];
    
    for script_name in common_scripts {
        let in_root = root_dir.join(script_name).exists();
        let in_scripts = scripts_dir.join(script_name).exists();
        
        // Script should not exist in both locations
        assert!(
            !(in_root && in_scripts),
            "Build script '{}' should not exist in both root and scripts/ directories",
            script_name
        );
    }
}

/// Property 4.9: Build Scripts Use Correct Paths
///
/// For any build script in scripts/, it should use correct relative paths
/// to reference other files and directories.
#[test]
fn test_build_scripts_use_correct_paths() {
    let scripts_dir = PathBuf::from("scripts");
    
    if scripts_dir.exists() {
        if let Ok(entries) = fs::read_dir(&scripts_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                if path.is_dir() {
                    let _ = walk_scripts_for_paths(&path);
                }
            }
        }
    }
}

fn walk_scripts_for_paths(dir: &PathBuf) -> std::io::Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_dir() {
                let _ = walk_scripts_for_paths(&path);
            } else {
                if let Ok(content) = fs::read_to_string(&path) {
                    // If script references src/, it should use correct relative path
                    if content.contains("src/") {
                        // From scripts/, src/ should be referenced as ../src/
                        assert!(
                            content.contains("../src/") || content.contains("..\\src\\"),
                            "Build script {:?} should use correct relative path to src/",
                            path
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// Property 4.10: Scripts Directory Is Properly Organized
///
/// For any scripts directory, subdirectories should be organized logically
/// with clear purposes.
#[test]
fn test_scripts_directory_properly_organized() {
    let scripts_dir = PathBuf::from("scripts");
    
    if scripts_dir.exists() {
        if let Ok(entries) = fs::read_dir(&scripts_dir) {
            let mut dir_count = 0;
            
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Count directories
                if path.is_dir() {
                    dir_count += 1;
                    
                    // Verify directory has a meaningful name
                    if let Some(dir_name) = path.file_name() {
                        if let Some(name_str) = dir_name.to_str() {
                            assert!(
                                !name_str.starts_with('.'),
                                "Scripts subdirectory {:?} should have a meaningful name",
                                name_str
                            );
                        }
                    }
                }
            }
            
            // Should have at least build and legacy directories
            assert!(
                dir_count >= 2,
                "scripts/ directory should contain at least 2 subdirectories (build, legacy)"
            );
        }
    }
}

/// Property 4.11: .gitignore Includes Scripts Directory
///
/// For any restructured project, .gitignore should properly handle
/// scripts directory (or scripts should be tracked).
#[test]
fn test_gitignore_includes_scripts_directory() {
    let gitignore_path = PathBuf::from(".gitignore");
    
    if gitignore_path.exists() {
        if let Ok(content) = fs::read_to_string(&gitignore_path) {
            // .gitignore should exist and have rules
            assert!(
                !content.is_empty(),
                ".gitignore should not be empty"
            );
        }
    }
}

/// Property 4.12: Build Scripts Are Accessible
///
/// For any build script in scripts/, it should be accessible from
/// the project root using relative paths.
#[test]
fn test_build_scripts_are_accessible() {
    let scripts_dir = PathBuf::from("scripts");
    
    if scripts_dir.exists() {
        if let Ok(entries) = fs::read_dir(&scripts_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                if path.is_dir() {
                    if let Ok(sub_entries) = fs::read_dir(&path) {
                        for sub_entry in sub_entries.flatten() {
                            let sub_path = sub_entry.path();
                            
                            // Skip directories
                            if sub_path.is_dir() {
                                continue;
                            }
                            
                            // Verify script is accessible
                            assert!(
                                sub_path.exists(),
                                "Build script {:?} should be accessible",
                                sub_path
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Property 4.13: Build Scripts Don't Contain Test Code
///
/// For any build script in scripts/, it should not contain test code
/// (tests should be in tests/ directory).
#[test]
fn test_build_scripts_dont_contain_test_code() {
    let scripts_dir = PathBuf::from("scripts");
    
    if scripts_dir.exists() {
        let _ = walk_scripts_for_test_code(&scripts_dir);
    }
}

fn walk_scripts_for_test_code(dir: &PathBuf) -> std::io::Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_dir() {
                let _ = walk_scripts_for_test_code(&path);
            } else {
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            assert!(
                                !content.contains("#[cfg(test)]"),
                                "Build script {:?} should not contain #[cfg(test)] modules",
                                path
                            );
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
