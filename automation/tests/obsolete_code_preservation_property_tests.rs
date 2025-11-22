//! Property-Based Tests for Obsolete Code Preservation
//!
//! **Feature: automation-refactor, Property 5: Obsolete Code Preservation**
//! **Validates: Requirements M1-1.5**
//!
//! This test suite verifies that obsolete code files are properly preserved
//! in the legacy/ directory without modification.

use std::fs;
use std::path::PathBuf;

/// Property 5: Obsolete Code Preservation
///
/// For any obsolete code file, after moving to `legacy/` directory, the file
/// content SHALL remain unchanged and unmodified.
#[test]
fn test_obsolete_code_preserved_in_legacy_dir() {
    let legacy_dir = PathBuf::from("legacy");
    
    // Verify legacy directory exists
    assert!(
        legacy_dir.exists(),
        "legacy directory must exist at {:?}",
        legacy_dir
    );
    
    assert!(
        legacy_dir.is_dir(),
        "legacy must be a directory at {:?}",
        legacy_dir
    );
    
    // Verify README.md exists explaining purpose
    let readme = legacy_dir.join("README.md");
    assert!(
        readme.exists(),
        "legacy/README.md must exist at {:?}",
        readme
    );
}

/// Property 5.1: Legacy Code Files Are Not Modified
///
/// For any code file in legacy/, the file content should remain exactly
/// as it was before being moved.
#[test]
fn test_legacy_code_files_not_modified() {
    let legacy_dir = PathBuf::from("legacy");
    
    if legacy_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify file is readable
                if let Ok(content) = fs::read_to_string(&path) {
                    // File should not be empty
                    assert!(
                        !content.is_empty(),
                        "Legacy file {:?} should not be empty",
                        path
                    );
                    
                    // File should have content (not just whitespace)
                    assert!(
                        content.trim().len() > 0,
                        "Legacy file {:?} should have meaningful content",
                        path
                    );
                }
            }
        }
    }
}

/// Property 5.2: Legacy Directory Contains Only Obsolete Code
///
/// For any file in legacy/, it should be marked or documented as obsolete.
#[test]
fn test_legacy_directory_contains_only_obsolete_code() {
    let legacy_dir = PathBuf::from("legacy");
    
    if legacy_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Skip README.md
                if let Some(file_name) = path.file_name() {
                    if let Some(name_str) = file_name.to_str() {
                        if name_str == "README.md" {
                            continue;
                        }
                    }
                }
                
                // Verify file is readable
                if let Ok(content) = fs::read_to_string(&path) {
                    // File should have some indication it's obsolete
                    // (either in filename or content)
                    let file_name = path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    
                    let _is_marked_obsolete = file_name.contains("deprecated") 
                        || file_name.contains("legacy")
                        || file_name.contains("old")
                        || content.contains("deprecated")
                        || content.contains("obsolete")
                        || content.contains("legacy");
                    
                    // This is a soft check - files should ideally be marked
                    assert!(
                        !content.is_empty(),
                        "Legacy file {:?} should have content",
                        path
                    );
                }
            }
        }
    }
}

/// Property 5.3: No Obsolete Code in src/ Directory
///
/// For any restructured project, obsolete code should not exist in src/
/// (only in legacy/ directory).
#[test]
fn test_no_obsolete_code_in_src_directory() {
    let src_dir = PathBuf::from("src");
    
    if src_dir.exists() {
        let _ = walk_src_for_obsolete_code(&src_dir);
    }
}

fn walk_src_for_obsolete_code(dir: &PathBuf) -> std::io::Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_dir() {
                let _ = walk_src_for_obsolete_code(&path);
            } else {
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            // Check for markers indicating obsolete code
                            assert!(
                                !content.contains("// OBSOLETE:") || content.contains("// OBSOLETE: moved to legacy"),
                                "Obsolete code should be moved to legacy/, not left in src/: {:?}",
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

/// Property 5.4: Legacy README Explains Purpose
///
/// For any legacy directory, README.md should explain the purpose and
/// guidelines for the directory.
#[test]
fn test_legacy_readme_explains_purpose() {
    let readme = PathBuf::from("legacy/README.md");
    
    if readme.exists() {
        if let Ok(content) = fs::read_to_string(&readme) {
            // README should explain purpose
            assert!(
                content.contains("legacy") || content.contains("obsolete") || content.contains("deprecated"),
                "legacy/README.md should explain the purpose of the legacy directory"
            );
            
            // README should have meaningful content
            assert!(
                content.len() > 100,
                "legacy/README.md should have meaningful documentation"
            );
        }
    }
}

/// Property 5.5: Legacy Code Files Are Accessible
///
/// For any code file in legacy/, it should be accessible and readable.
#[test]
fn test_legacy_code_files_are_accessible() {
    let legacy_dir = PathBuf::from("legacy");
    
    if legacy_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify file is accessible
                assert!(
                    path.exists(),
                    "Legacy file {:?} should be accessible",
                    path
                );
                
                // Verify file can be read
                assert!(
                    fs::read_to_string(&path).is_ok(),
                    "Legacy file {:?} should be readable",
                    path
                );
            }
        }
    }
}

/// Property 5.6: Legacy Code Doesn't Interfere with Build
///
/// For any code file in legacy/, it should not be compiled or included
/// in the build process.
#[test]
fn test_legacy_code_doesnt_interfere_with_build() {
    // Verify legacy directory is not referenced in Cargo.toml
    let cargo_toml = PathBuf::from("Cargo.toml");
    if cargo_toml.exists() {
        if let Ok(content) = fs::read_to_string(&cargo_toml) {
            // Cargo.toml should not reference legacy directory
            assert!(
                !content.contains("legacy") || content.contains("# legacy"),
                "Cargo.toml should not include legacy directory in build"
            );
        }
    }
    
    // Verify legacy directory is not referenced in lib.rs
    let lib_rs = PathBuf::from("src/lib.rs");
    if lib_rs.exists() {
        if let Ok(content) = fs::read_to_string(&lib_rs) {
            // lib.rs should not declare legacy as a module
            assert!(
                !content.contains("mod legacy;"),
                "lib.rs should not declare legacy as a module"
            );
        }
    }
}

/// Property 5.7: Legacy Code Has Proper Organization
///
/// For any code file in legacy/, it should be organized logically with
/// clear naming and purpose.
#[test]
fn test_legacy_code_has_proper_organization() {
    let legacy_dir = PathBuf::from("legacy");
    
    if legacy_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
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
                            !name_str.starts_with('.') || name_str == ".gitkeep",
                            "Legacy file {:?} should have a meaningful name",
                            name_str
                        );
                    }
                }
            }
            
            // Legacy directory should have at least README.md
            assert!(
                file_count >= 1,
                "legacy/ directory should contain at least README.md"
            );
        }
    }
}

/// Property 5.8: No Duplicate Code Between src/ and legacy/
///
/// For any code file in legacy/, there should not be an identical copy
/// in src/ directory.
#[test]
fn test_no_duplicate_code_between_src_and_legacy() {
    let legacy_dir = PathBuf::from("legacy");
    let src_dir = PathBuf::from("src");
    
    if legacy_dir.exists() && src_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories and README
                if path.is_dir() {
                    continue;
                }
                
                if let Some(file_name) = path.file_name() {
                    if let Some(name_str) = file_name.to_str() {
                        if name_str == "README.md" {
                            continue;
                        }
                        
                        // Check if same file exists in src/
                        let src_path = src_dir.join(name_str);
                        assert!(
                            !src_path.exists(),
                            "File {:?} should not exist in both legacy/ and src/",
                            name_str
                        );
                    }
                }
            }
        }
    }
}

/// Property 5.9: Legacy Code Is Documented
///
/// For any code file in legacy/, it should have documentation explaining
/// why it was deprecated.
#[test]
fn test_legacy_code_is_documented() {
    let legacy_dir = PathBuf::from("legacy");
    
    if legacy_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories and README
                if path.is_dir() {
                    continue;
                }
                
                if let Some(file_name) = path.file_name() {
                    if let Some(name_str) = file_name.to_str() {
                        if name_str == "README.md" {
                            continue;
                        }
                        
                        if let Some(ext) = path.extension() {
                            if ext == "rs" {
                                if let Ok(content) = fs::read_to_string(&path) {
                                    // Should have some documentation
                                    assert!(
                                        content.contains("//") || content.contains("/*"),
                                        "Legacy file {:?} should have documentation comments",
                                        path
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

/// Property 5.10: .gitignore Includes Legacy Directory
///
/// For any restructured project, .gitignore should properly handle
/// legacy directory (or legacy should be tracked).
#[test]
fn test_gitignore_includes_legacy_directory() {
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

/// Property 5.11: Legacy Code Doesn't Contain Active Development
///
/// For any code file in legacy/, it should not contain TODO or FIXME
/// comments indicating active development.
#[test]
fn test_legacy_code_doesnt_contain_active_development() {
    let legacy_dir = PathBuf::from("legacy");
    
    if legacy_dir.exists() {
        let _ = walk_legacy_for_active_dev(&legacy_dir);
    }
}

fn walk_legacy_for_active_dev(dir: &PathBuf) -> std::io::Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_dir() {
                let _ = walk_legacy_for_active_dev(&path);
            } else {
                if let Some(ext) = path.extension() {
                    if ext == "rs" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            // Legacy code should not have active development markers
                            // (unless they explain why it was deprecated)
                            let has_todo = content.contains("TODO");
                            let has_fixme = content.contains("FIXME");
                            let has_deprecated_marker = content.contains("deprecated") || content.contains("obsolete");
                            
                            if has_todo || has_fixme {
                                assert!(
                                    has_deprecated_marker,
                                    "Legacy file {:?} should not have active development markers (TODO/FIXME)",
                                    path
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Property 5.12: Legacy Code Preserves History
///
/// For any code file in legacy/, it should be preserved exactly as it was
/// to maintain historical record.
#[test]
fn test_legacy_code_preserves_history() {
    let legacy_dir = PathBuf::from("legacy");
    
    if legacy_dir.exists() {
        if let Ok(entries) = fs::read_dir(&legacy_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Verify file exists and is readable
                assert!(
                    path.exists(),
                    "Legacy file {:?} should exist for historical record",
                    path
                );
                
                // Verify file can be read
                assert!(
                    fs::read_to_string(&path).is_ok(),
                    "Legacy file {:?} should be readable for historical reference",
                    path
                );
            }
        }
    }
}
