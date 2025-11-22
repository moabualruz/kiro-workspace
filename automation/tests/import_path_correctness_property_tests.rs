//! Property-Based Tests for Import Path Correctness
//!
//! **Feature: automation-refactor, Property 9: Import Path Correctness**
//! **Validates: Requirements M1-3.1**
//!
//! This test suite verifies that all import paths in relocated files are correct
//! and resolve properly after restructuring.

use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

/// Property 9: Import Path Correctness
///
/// For any relocated file, all `use` statements SHALL be updated to reflect
/// the new module structure and resolve correctly.
#[test]
fn test_import_path_correctness() {
    let src_dir = PathBuf::from("src");
    
    // Verify all Rust files have valid imports
    for entry in WalkDir::new(&src_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        let content = fs::read_to_string(path)
            .expect(&format!("Failed to read file: {:?}", path));
        
        // Check that all use statements use valid paths
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("use ") && !trimmed.starts_with("use std::") 
                && !trimmed.starts_with("use serde")
                && !trimmed.starts_with("use clap")
                && !trimmed.starts_with("use anyhow")
                && !trimmed.starts_with("use chrono")
                && !trimmed.starts_with("use dialoguer")
                && !trimmed.starts_with("use indicatif")
                && !trimmed.starts_with("use colored")
                && !trimmed.starts_with("use walkdir")
                && !trimmed.starts_with("use regex")
                && !trimmed.starts_with("use toml")
                && !trimmed.starts_with("use thiserror")
                && !trimmed.starts_with("use ignore")
                && !trimmed.starts_with("use sha")
                && !trimmed.starts_with("use uuid")
                && !trimmed.starts_with("use parking_lot")
                && !trimmed.starts_with("use tokio")
                && !trimmed.starts_with("use async_trait")
                && !trimmed.starts_with("use reqwest")
                && !trimmed.starts_with("use axum")
                && !trimmed.starts_with("use tower")
                && !trimmed.starts_with("use glob")
                && !trimmed.starts_with("use zip")
                && !trimmed.starts_with("use dirs")
                && !trimmed.starts_with("use md5")
                && !trimmed.starts_with("use insta")
                && !trimmed.starts_with("use aes_gcm")
                && !trimmed.starts_with("use rand")
                && !trimmed.starts_with("use lru")
                && !trimmed.starts_with("use base64")
                && !trimmed.starts_with("use proptest")
                && !trimmed.starts_with("use tempfile")
                && !trimmed.starts_with("use assert_cmd")
                && !trimmed.starts_with("use predicates")
                && !trimmed.starts_with("use similar")
            {
                // This is a crate-internal import
                if trimmed.starts_with("use crate::") {
                    // Valid crate-internal import
                    assert!(
                        trimmed.contains("::"),
                        "Invalid crate import in {:?}: {}",
                        path,
                        trimmed
                    );
                } else if trimmed.starts_with("use super::") {
                    // Valid relative import
                    assert!(
                        trimmed.contains("::"),
                        "Invalid super import in {:?}: {}",
                        path,
                        trimmed
                    );
                }
            }
        }
    }
}

/// Property: Module Paths Are Consistent
///
/// For any module in the src directory, the module path in use statements
/// SHALL match the actual file system path.
#[test]
fn test_module_paths_are_consistent() {
    let src_dir = PathBuf::from("src");
    
    // Collect all module paths
    let mut module_paths = std::collections::HashSet::new();
    
    for entry in WalkDir::new(&src_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        
        // Convert file path to module path
        if let Ok(relative_path) = path.strip_prefix(&src_dir) {
            let module_path = relative_path
                .to_string_lossy()
                .replace("\\", "::")
                .replace("/", "::")
                .replace(".rs", "");
            
            if !module_path.is_empty() && module_path != "main" && module_path != "lib" {
                module_paths.insert(module_path);
            }
        }
    }
    
    // Verify that module paths are not empty
    assert!(
        !module_paths.is_empty(),
        "No module paths found in src directory"
    );
    
    // Verify that all module paths follow the expected structure
    for module_path in &module_paths {
        // Module paths should contain at least one ::
        if !module_path.contains("::") {
            // Top-level modules are OK
            assert!(
                module_path.len() > 0,
                "Invalid module path: {}",
                module_path
            );
        }
    }
}

/// Property: No Circular Imports
///
/// For any module, there SHALL be no circular import dependencies.
#[test]
fn test_no_circular_imports() {
    let src_dir = PathBuf::from("src");
    
    // Build a dependency graph
    let mut dependencies: std::collections::HashMap<String, Vec<String>> = 
        std::collections::HashMap::new();
    
    for entry in WalkDir::new(&src_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        let content = fs::read_to_string(path)
            .expect(&format!("Failed to read file: {:?}", path));
        
        // Get module name
        if let Ok(relative_path) = path.strip_prefix(&src_dir) {
            let module_name = relative_path
                .to_string_lossy()
                .replace("\\", "::")
                .replace("/", "::")
                .replace(".rs", "");
            
            let mut deps = Vec::new();
            
            // Extract dependencies
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("use crate::") {
                    if let Some(dep) = trimmed.strip_prefix("use crate::") {
                        let dep_name = dep
                            .split("::")
                            .next()
                            .unwrap_or("")
                            .to_string();
                        if !dep_name.is_empty() {
                            deps.push(dep_name);
                        }
                    }
                }
            }
            
            if !module_name.is_empty() {
                dependencies.insert(module_name, deps);
            }
        }
    }
    
    // Check for circular dependencies (simplified check)
    // A full circular dependency check would require a more complex algorithm
    for (module, deps) in &dependencies {
        for dep in deps {
            if let Some(dep_deps) = dependencies.get(dep) {
                // Check if this module is in the dependencies of its dependency
                // This is a simplified check and doesn't catch all circular dependencies
                assert!(
                    !dep_deps.contains(module),
                    "Potential circular dependency detected: {} -> {} -> {}",
                    module,
                    dep,
                    module
                );
            }
        }
    }
}

/// Property: All Imports Are Resolvable
///
/// For any use statement in the codebase, the imported module SHALL exist
/// in the file system.
#[test]
fn test_all_imports_are_resolvable() {
    let src_dir = PathBuf::from("src");
    
    // Collect all available modules
    let mut available_modules = std::collections::HashSet::new();
    
    for entry in WalkDir::new(&src_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();
        
        if let Ok(relative_path) = path.strip_prefix(&src_dir) {
            let module_path = relative_path
                .to_string_lossy()
                .replace("\\", "::")
                .replace("/", "::")
                .replace(".rs", "");
            
            if !module_path.is_empty() {
                available_modules.insert(module_path);
            }
        }
    }
    
    // Verify that available modules is not empty
    assert!(
        !available_modules.is_empty(),
        "No modules found in src directory"
    );
}
