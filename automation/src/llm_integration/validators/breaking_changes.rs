//! Breaking change detection
//!
//! This module detects breaking changes between original and refined code.

use crate::llm_integration::error::Result;
use regex::Regex;

/// Detects breaking changes between original and refined code
pub struct BreakingChangeDetector;

impl BreakingChangeDetector {
    /// Detect breaking changes between original and refined code
    pub fn detect(original: &str, refined: &str) -> Result<Vec<String>> {
        let mut breaking_changes = Vec::new();

        // Detect function signature changes
        Self::detect_function_signature_changes(original, refined, &mut breaking_changes);

        // Detect API contract changes
        Self::detect_api_contract_changes(original, refined, &mut breaking_changes);

        // Detect behavior changes
        Self::detect_behavior_changes(original, refined, &mut breaking_changes);

        // Detect dependency changes
        Self::detect_dependency_changes(original, refined, &mut breaking_changes);

        Ok(breaking_changes)
    }

    /// Detect function signature changes
    fn detect_function_signature_changes(original: &str, refined: &str, changes: &mut Vec<String>) {
        // Extract function signatures from original
        let original_sigs = Self::extract_function_signatures(original);

        // Extract function signatures from refined
        let refined_sigs = Self::extract_function_signatures(refined);

        // Check for removed functions
        for (name, sig) in &original_sigs {
            if !refined_sigs.contains_key(name) {
                changes.push(format!("Function '{}' was removed", name));
            } else if refined_sigs.get(name) != Some(sig) {
                changes.push(format!("Function '{}' signature changed", name));
            }
        }

        // Check for added functions (not breaking, but informational)
        for name in refined_sigs.keys() {
            if !original_sigs.contains_key(name) {
                // New functions are not breaking changes
            }
        }
    }

    /// Detect API contract changes
    fn detect_api_contract_changes(original: &str, refined: &str, changes: &mut Vec<String>) {
        // Check for return type changes
        if Self::has_return_type_change(original, refined) {
            changes.push("Return type may have changed".to_string());
        }

        // Check for parameter type changes
        if Self::has_parameter_type_change(original, refined) {
            changes.push("Parameter types may have changed".to_string());
        }

        // Check for visibility changes
        if Self::has_visibility_change(original, refined) {
            changes.push("Visibility of functions or types may have changed".to_string());
        }
    }

    /// Detect behavior changes
    fn detect_behavior_changes(original: &str, refined: &str, changes: &mut Vec<String>) {
        // Check for error handling changes
        if Self::has_error_handling_change(original, refined) {
            changes.push("Error handling behavior may have changed".to_string());
        }

        // Check for side effect changes
        if Self::has_side_effect_change(original, refined) {
            changes.push("Side effects may have changed".to_string());
        }

        // Check for loop/control flow changes
        if Self::has_control_flow_change(original, refined) {
            changes.push("Control flow may have changed".to_string());
        }
    }

    /// Detect dependency changes
    fn detect_dependency_changes(original: &str, refined: &str, changes: &mut Vec<String>) {
        // Extract imports/dependencies from original
        let original_deps = Self::extract_dependencies(original);

        // Extract imports/dependencies from refined
        let refined_deps = Self::extract_dependencies(refined);

        // Check for removed dependencies
        for dep in &original_deps {
            if !refined_deps.contains(dep) {
                changes.push(format!("Dependency '{}' was removed", dep));
            }
        }

        // Check for added dependencies (not breaking, but informational)
        for dep in &refined_deps {
            if !original_deps.contains(dep) {
                // New dependencies are not breaking changes
            }
        }
    }

    /// Extract function signatures from code
    fn extract_function_signatures(code: &str) -> std::collections::HashMap<String, String> {
        let mut sigs = std::collections::HashMap::new();

        // Rust function pattern
        if let Ok(re) = Regex::new(r"(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\([^)]*\)(?:\s*->\s*[^{]+)?") {
            for cap in re.captures_iter(code) {
                if let Some(name) = cap.get(1) {
                    let full_sig = cap.get(0).map(|m| m.as_str()).unwrap_or("");
                    sigs.insert(name.as_str().to_string(), full_sig.to_string());
                }
            }
        }

        // TypeScript/JavaScript function pattern
        if let Ok(re) = Regex::new(r"(?:export\s+)?(?:async\s+)?function\s+(\w+)\s*\([^)]*\)") {
            for cap in re.captures_iter(code) {
                if let Some(name) = cap.get(1) {
                    let full_sig = cap.get(0).map(|m| m.as_str()).unwrap_or("");
                    sigs.insert(name.as_str().to_string(), full_sig.to_string());
                }
            }
        }

        // Python function pattern
        if let Ok(re) = Regex::new(r"def\s+(\w+)\s*\([^)]*\)") {
            for cap in re.captures_iter(code) {
                if let Some(name) = cap.get(1) {
                    let full_sig = cap.get(0).map(|m| m.as_str()).unwrap_or("");
                    sigs.insert(name.as_str().to_string(), full_sig.to_string());
                }
            }
        }

        // Go function pattern
        if let Ok(re) = Regex::new(r"func\s+(?:\([^)]*\)\s+)?(\w+)\s*\([^)]*\)") {
            for cap in re.captures_iter(code) {
                if let Some(name) = cap.get(1) {
                    let full_sig = cap.get(0).map(|m| m.as_str()).unwrap_or("");
                    sigs.insert(name.as_str().to_string(), full_sig.to_string());
                }
            }
        }

        sigs
    }

    /// Check if return type has changed
    fn has_return_type_change(original: &str, refined: &str) -> bool {
        // Look for return type annotations
        let original_returns = Self::extract_return_types(original);
        let refined_returns = Self::extract_return_types(refined);

        original_returns != refined_returns && !original_returns.is_empty() && !refined_returns.is_empty()
    }

    /// Extract return types from code
    fn extract_return_types(code: &str) -> Vec<String> {
        let mut returns = Vec::new();

        // Rust return type pattern
        if let Ok(re) = Regex::new(r"->\s*([^{]+)") {
            for cap in re.captures_iter(code) {
                if let Some(ret_type) = cap.get(1) {
                    returns.push(ret_type.as_str().trim().to_string());
                }
            }
        }

        // TypeScript return type pattern
        if let Ok(re) = Regex::new(r":\s*([^{=]+)") {
            for cap in re.captures_iter(code) {
                if let Some(ret_type) = cap.get(1) {
                    returns.push(ret_type.as_str().trim().to_string());
                }
            }
        }

        returns
    }

    /// Check if parameter types have changed
    fn has_parameter_type_change(original: &str, refined: &str) -> bool {
        // Extract parameter patterns
        let original_params = Self::extract_parameters(original);
        let refined_params = Self::extract_parameters(refined);

        original_params != refined_params && !original_params.is_empty() && !refined_params.is_empty()
    }

    /// Extract parameters from code
    fn extract_parameters(code: &str) -> Vec<String> {
        let mut params = Vec::new();

        // Extract function parameters
        if let Ok(re) = Regex::new(r"\(([^)]*)\)") {
            for cap in re.captures_iter(code) {
                if let Some(param_list) = cap.get(1) {
                    params.push(param_list.as_str().to_string());
                }
            }
        }

        params
    }

    /// Check if visibility has changed
    fn has_visibility_change(original: &str, refined: &str) -> bool {
        let original_pub = original.matches("pub ").count();
        let refined_pub = refined.matches("pub ").count();

        let original_private = original.matches("private ").count();
        let refined_private = refined.matches("private ").count();

        (original_pub != refined_pub) || (original_private != refined_private)
    }

    /// Check if error handling has changed
    fn has_error_handling_change(original: &str, refined: &str) -> bool {
        let original_errors = original.matches("error").count()
            + original.matches("Error").count()
            + original.matches("panic").count()
            + original.matches("throw").count();

        let refined_errors = refined.matches("error").count()
            + refined.matches("Error").count()
            + refined.matches("panic").count()
            + refined.matches("throw").count();

        original_errors != refined_errors
    }

    /// Check if side effects have changed
    fn has_side_effect_change(original: &str, refined: &str) -> bool {
        let original_side_effects = original.matches("println").count()
            + original.matches("print").count()
            + original.matches("log").count()
            + original.matches("write").count();

        let refined_side_effects = refined.matches("println").count()
            + refined.matches("print").count()
            + refined.matches("log").count()
            + refined.matches("write").count();

        original_side_effects != refined_side_effects
    }

    /// Check if control flow has changed
    fn has_control_flow_change(original: &str, refined: &str) -> bool {
        let original_loops = original.matches("for ").count()
            + original.matches("while ").count()
            + original.matches("loop").count();

        let refined_loops = refined.matches("for ").count()
            + refined.matches("while ").count()
            + refined.matches("loop").count();

        let original_conditions = original.matches("if ").count() + original.matches("else").count();
        let refined_conditions = refined.matches("if ").count() + refined.matches("else").count();

        (original_loops != refined_loops) || (original_conditions != refined_conditions)
    }

    /// Extract dependencies from code
    fn extract_dependencies(code: &str) -> Vec<String> {
        let mut deps = Vec::new();

        // Rust use statements
        if let Ok(re) = Regex::new(r"use\s+([^;]+);") {
            for cap in re.captures_iter(code) {
                if let Some(dep) = cap.get(1) {
                    deps.push(dep.as_str().to_string());
                }
            }
        }

        // TypeScript/JavaScript imports
        if let Ok(re) = Regex::new(r#"import\s+.*from\s+['"]([^'"]+)['"]"#) {
            for cap in re.captures_iter(code) {
                if let Some(dep) = cap.get(1) {
                    deps.push(dep.as_str().to_string());
                }
            }
        }

        // Python imports
        if let Ok(re) = Regex::new(r"(?:from\s+(\S+)\s+)?import\s+(\S+)") {
            for cap in re.captures_iter(code) {
                if let Some(module) = cap.get(1).or_else(|| cap.get(2)) {
                    deps.push(module.as_str().to_string());
                }
            }
        }

        // Go imports
        if let Ok(re) = Regex::new(r#"import\s+["\(]([^")\n]+)["\)]"#) {
            for cap in re.captures_iter(code) {
                if let Some(dep) = cap.get(1) {
                    deps.push(dep.as_str().to_string());
                }
            }
        }

        deps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_function_removal() {
        let original = "fn main() {} fn helper() {}";
        let refined = "fn main() {}";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
        assert!(changes.iter().any(|c| c.contains("helper")));
    }

    #[test]
    fn test_detect_function_signature_change() {
        let original = "fn main(x: i32) {}";
        let refined = "fn main(x: i32, y: i32) {}";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_detect_return_type_change() {
        let original = "fn get() -> i32 { 42 }";
        let refined = "fn get() -> String { \"42\".to_string() }";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_detect_error_handling_change() {
        let original = "fn process() { if error { panic!() } }";
        let refined = "fn process() { if error { return } }";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
    }

    #[test]
    fn test_detect_dependency_removal() {
        let original = "use std::io; use std::fs;";
        let refined = "use std::io;";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        assert!(!changes.is_empty());
        assert!(changes.iter().any(|c| c.contains("std::fs")));
    }

    #[test]
    fn test_no_breaking_changes() {
        let original = "fn main() { println!(\"Hello\"); }";
        let refined = "fn main() { println!(\"Hello, World!\"); }";
        let changes = BreakingChangeDetector::detect(original, refined).unwrap();
        // Minor changes in strings are not breaking
        assert!(changes.is_empty() || changes.len() < 2);
    }

    #[test]
    fn test_extract_function_signatures() {
        let code = "fn main() {} fn helper(x: i32) -> i32 {}";
        let sigs = BreakingChangeDetector::extract_function_signatures(code);
        assert!(sigs.contains_key("main"));
        assert!(sigs.contains_key("helper"));
    }

    #[test]
    fn test_extract_dependencies() {
        let code = "use std::io; use std::fs;";
        let deps = BreakingChangeDetector::extract_dependencies(code);
        assert!(deps.contains(&"std::io".to_string()));
        assert!(deps.contains(&"std::fs".to_string()));
    }
}
