//! Build validator for dependency updates
//!
//! This module provides functionality to validate that updated dependencies
//! build successfully by executing `cargo build --release` and capturing
//! build output, errors, and warnings.

use crate::infrastructure::dependency_updates::{Error, Result};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

/// Result of a build validation
#[derive(Debug, Clone)]
pub struct BuildResult {
    /// Whether the build succeeded
    pub success: bool,

    /// Compilation errors
    pub errors: Vec<String>,

    /// Compilation warnings
    pub warnings: Vec<String>,

    /// Build duration in milliseconds
    pub duration_ms: u64,

    /// Full build output
    pub output: String,
}

impl BuildResult {
    /// Creates a new successful build result
    pub fn success(duration_ms: u64, output: String) -> Self {
        Self {
            success: true,
            errors: Vec::new(),
            warnings: Vec::new(),
            duration_ms,
            output,
        }
    }

    /// Creates a new failed build result
    pub fn failure(
        errors: Vec<String>,
        warnings: Vec<String>,
        duration_ms: u64,
        output: String,
    ) -> Self {
        Self {
            success: false,
            errors,
            warnings,
            duration_ms,
            output,
        }
    }

    /// Adds an error to the build result
    pub fn add_error(&mut self, error: String) {
        self.errors.push(error);
    }

    /// Adds a warning to the build result
    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }
}

/// Trait for validating builds
pub trait BuildValidator {
    /// Validates that the project builds successfully
    fn validate_build(&self, project_dir: &Path) -> Result<BuildResult>;
}

/// Default build validator implementation
pub struct DefaultBuildValidator;

impl DefaultBuildValidator {
    /// Creates a new default build validator
    pub fn new() -> Self {
        Self
    }

    /// Parses build output to extract errors and warnings
    fn parse_build_output(output: &str) -> (Vec<String>, Vec<String>) {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        for line in output.lines() {
            let line_lower = line.to_lowercase();

            // Check for error patterns
            if (line_lower.contains("error") && line_lower.contains("could not compile"))
                || line_lower.contains("error:")
                || line_lower.contains("error[")
            {
                errors.push(line.to_string());
            }

            // Check for warning patterns
            if line_lower.contains("warning:") || line_lower.contains("warning[") {
                warnings.push(line.to_string());
            }
        }

        (errors, warnings)
    }
}

impl Default for DefaultBuildValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl BuildValidator for DefaultBuildValidator {
    fn validate_build(&self, project_dir: &Path) -> Result<BuildResult> {
        let start = Instant::now();

        // Execute cargo build --release
        let output = Command::new("cargo")
            .arg("build")
            .arg("--release")
            .current_dir(project_dir)
            // The project builds into its own target directory: an inherited shared one lets
            // two projects with the same package name reuse each other's fingerprints
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .map_err(|e| Error::BuildFailure(format!("Failed to execute cargo build: {}", e)))?;

        let duration_ms = start.elapsed().as_millis() as u64;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let full_output = format!("{}\n{}", stdout, stderr);

        if output.status.success() {
            Ok(BuildResult::success(duration_ms, full_output))
        } else {
            let (errors, warnings) = Self::parse_build_output(&full_output);
            Ok(BuildResult::failure(
                errors,
                warnings,
                duration_ms,
                full_output,
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_result_success() {
        let result = BuildResult::success(1000, "Build successful".to_string());
        assert!(result.success);
        assert_eq!(result.duration_ms, 1000);
        assert!(result.errors.is_empty());
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn test_build_result_failure() {
        let errors = vec!["error: expected `;`".to_string()];
        let warnings = vec!["warning: unused variable".to_string()];
        let result = BuildResult::failure(
            errors.clone(),
            warnings.clone(),
            500,
            "Build failed".to_string(),
        );
        assert!(!result.success);
        assert_eq!(result.errors, errors);
        assert_eq!(result.warnings, warnings);
        assert_eq!(result.duration_ms, 500);
    }

    #[test]
    fn test_build_result_add_error() {
        let mut result = BuildResult::success(1000, "".to_string());
        result.add_error("error: test".to_string());
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0], "error: test");
    }

    #[test]
    fn test_build_result_add_warning() {
        let mut result = BuildResult::success(1000, "".to_string());
        result.add_warning("warning: test".to_string());
        assert_eq!(result.warnings.len(), 1);
        assert_eq!(result.warnings[0], "warning: test");
    }

    #[test]
    fn test_parse_build_output_with_errors() {
        let output = r#"
error: expected `;`
  --> src/main.rs:10:5
   |
10 | let x = 5
   |         ^ expected `;`

error: could not compile `project` (bin "project") due to 1 previous error
"#;
        let (errors, _warnings) = DefaultBuildValidator::parse_build_output(output);
        assert!(!errors.is_empty());
        assert!(errors.iter().any(|e| e.contains("error:")));
    }

    #[test]
    fn test_parse_build_output_with_warnings() {
        let output = r#"
warning: unused variable: `x`
 --> src/main.rs:5:9
  |
5 | let x = 5;
  |     ^ help: if this is intentional, prefix with an underscore: `_x`
  |
  = note: `#[warn(unused_variables)]` on by default

Finished `release` profile [optimized] target(s) in 0.50s
"#;
        let (_errors, warnings) = DefaultBuildValidator::parse_build_output(output);
        assert!(!warnings.is_empty());
        assert!(warnings.iter().any(|w| w.contains("warning:")));
    }

    #[test]
    fn test_parse_build_output_empty() {
        let output = "Finished `release` profile [optimized] target(s) in 0.50s";
        let (errors, warnings) = DefaultBuildValidator::parse_build_output(output);
        assert!(errors.is_empty());
        assert!(warnings.is_empty());
    }

    #[test]
    fn test_default_build_validator_creation() {
        let _validator = DefaultBuildValidator;
        let _validator2 = DefaultBuildValidator::new();
        // Just verify they can be created
    }
}
