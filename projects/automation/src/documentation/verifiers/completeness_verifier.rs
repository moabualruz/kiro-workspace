//! Completeness verification for generated documentation
//!
//! Verifies that all required sections are present in generated documentation
//! and that all extracted metadata is properly documented.
//!
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use crate::documentation::{DocumentationError, ExtractedMetadata, Result};
use std::fs;
use std::path::Path;

/// Verifies documentation completeness
///
/// Checks that all required sections are present in generated documentation
/// and that all extracted metadata is properly documented.
pub struct CompletenessVerifier;

impl CompletenessVerifier {
    /// Create a new completeness verifier
    pub fn new() -> Self {
        Self
    }

    /// Verify README completeness
    ///
    /// Checks that README contains all required sections:
    /// - Project name and description
    /// - Installation instructions
    /// - Usage examples
    /// - Links to other documentation
    pub fn verify_readme(&self, readme_path: &Path) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !readme_path.exists() {
            issues.push("README.md file not found".to_string());
            return Ok(issues);
        }

        let content = fs::read_to_string(readme_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read README: {}", e))
        })?;

        // Check for required sections
        let required_sections = vec![
            ("## Overview", "Overview section"),
            ("## Installation", "Installation section"),
            ("## Usage", "Usage section"),
            ("## Examples", "Examples section"),
        ];

        for (marker, section_name) in required_sections {
            if !content.contains(marker) {
                issues.push(format!("Missing required section: {}", section_name));
            }
        }

        // Check for code blocks
        let code_block_count = content.matches("```").count() / 2;
        if code_block_count < 3 {
            issues.push(format!(
                "README should have at least 3 code examples, found {}",
                code_block_count
            ));
        }

        Ok(issues)
    }

    /// Verify CLI reference completeness
    ///
    /// Checks that CLI reference includes all commands with descriptions and examples
    pub fn verify_cli_reference(
        &self,
        cli_ref_path: &Path,
        expected_command_count: usize,
    ) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !cli_ref_path.exists() {
            issues.push("CLI reference file not found".to_string());
            return Ok(issues);
        }

        let content = fs::read_to_string(cli_ref_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read CLI reference: {}", e))
        })?;

        // Check for required sections
        if !content.contains("## Commands") {
            issues.push("Missing 'Commands' section in CLI reference".to_string());
        }

        // Count command entries (look for ### Command Name pattern)
        let command_count = content.matches("### ").count();
        if command_count < expected_command_count {
            issues.push(format!(
                "CLI reference should document {} commands, found {}",
                expected_command_count, command_count
            ));
        }

        // Check for usage examples
        let example_count = content.matches("```").count() / 2;
        if example_count < expected_command_count {
            issues.push(format!(
                "CLI reference should have at least {} usage examples, found {}",
                expected_command_count, example_count
            ));
        }

        Ok(issues)
    }

    /// Verify architecture documentation completeness
    ///
    /// Checks that architecture documentation includes all components
    pub fn verify_architecture(
        &self,
        arch_path: &Path,
        expected_component_count: usize,
    ) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !arch_path.exists() {
            issues.push("Architecture documentation file not found".to_string());
            return Ok(issues);
        }

        let content = fs::read_to_string(arch_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read architecture doc: {}", e))
        })?;

        // Check for required sections
        let required_sections = vec![
            ("## Overview", "Overview section"),
            ("## Components", "Components section"),
            ("## Design Decisions", "Design Decisions section"),
        ];

        for (marker, section_name) in required_sections {
            if !content.contains(marker) {
                issues.push(format!("Missing required section: {}", section_name));
            }
        }

        // Check for diagrams (Mermaid or similar)
        if !content.contains("```mermaid") && !content.contains("```diagram") {
            issues
                .push("Architecture documentation should include at least one diagram".to_string());
        }

        // Count component entries
        let component_count = content.matches("### ").count();
        if component_count < expected_component_count {
            issues.push(format!(
                "Architecture documentation should describe {} components, found {}",
                expected_component_count, component_count
            ));
        }

        Ok(issues)
    }

    /// Verify API documentation completeness
    ///
    /// Checks that API documentation includes all public items
    pub fn verify_api_docs(
        &self,
        api_path: &Path,
        expected_item_count: usize,
    ) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        if !api_path.exists() {
            issues.push("API documentation file not found".to_string());
            return Ok(issues);
        }

        let content = fs::read_to_string(api_path).map_err(|e| {
            DocumentationError::VerificationError(format!("Failed to read API docs: {}", e))
        })?;

        // Check for required sections
        if !content.contains("## API Reference") && !content.contains("# API Reference") {
            issues.push("Missing 'API Reference' section".to_string());
        }

        // Count API items (look for function/type/trait entries)
        let item_count = content.matches("### ").count() + content.matches("#### ").count();
        if item_count < expected_item_count {
            issues.push(format!(
                "API documentation should document {} items, found {}",
                expected_item_count, item_count
            ));
        }

        // Check for usage examples
        let example_count = content.matches("```").count() / 2;
        if example_count < 1 {
            issues.push("API documentation should include at least one usage example".to_string());
        }

        Ok(issues)
    }

    /// Verify all documentation completeness
    ///
    /// Checks completeness of all documentation types
    pub fn verify_all(
        &self,
        metadata: &ExtractedMetadata,
        output_dir: &Path,
    ) -> Result<Vec<String>> {
        let mut all_issues = Vec::new();

        // Verify README
        let readme_path = output_dir.join("README.md");
        let readme_issues = self.verify_readme(&readme_path)?;
        all_issues.extend(readme_issues);

        // Verify CLI reference
        let cli_ref_path = output_dir.join("CLI_REFERENCE.md");
        let cli_issues = self.verify_cli_reference(&cli_ref_path, metadata.cli_commands.len())?;
        all_issues.extend(cli_issues);

        // Verify architecture documentation
        let arch_path = output_dir.join("ARCHITECTURE.md");
        let arch_component_count = metadata
            .architecture_info
            .as_ref()
            .map(|info| info.components.len())
            .unwrap_or(0);
        let arch_issues = self.verify_architecture(&arch_path, arch_component_count)?;
        all_issues.extend(arch_issues);

        // Verify API documentation
        let api_path = output_dir.join("API_REFERENCE.md");
        let api_issues = self.verify_api_docs(&api_path, metadata.api_items.len())?;
        all_issues.extend(api_issues);

        Ok(all_issues)
    }
}

impl Default for CompletenessVerifier {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_completeness_verifier_creation() {
        let verifier = CompletenessVerifier::new();
        // Verify it can be created without errors
        assert_eq!(std::mem::size_of_val(&verifier), 0);
    }

    #[test]
    fn test_verify_readme_missing_file() {
        let verifier = CompletenessVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let readme_path = temp_dir.path().join("README.md");

        let issues = verifier.verify_readme(&readme_path).unwrap();
        assert!(!issues.is_empty());
        assert!(issues[0].contains("not found"));
    }

    #[test]
    fn test_verify_readme_missing_sections() {
        let verifier = CompletenessVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let readme_path = temp_dir.path().join("README.md");

        // Create a minimal README without required sections
        fs::write(&readme_path, "# My Project\n\nThis is a test project.").unwrap();

        let issues = verifier.verify_readme(&readme_path).unwrap();
        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i.contains("Overview")));
    }

    #[test]
    fn test_verify_readme_complete() {
        let verifier = CompletenessVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let readme_path = temp_dir.path().join("README.md");

        // Create a complete README
        let content = r#"# My Project

## Overview
This is a test project.

## Installation
Run `cargo install`.

## Usage
Use the CLI tool.

## Examples
```rust
fn main() {}
```

```rust
fn test() {}
```

```rust
fn demo() {}
```
"#;
        fs::write(&readme_path, content).unwrap();

        let issues = verifier.verify_readme(&readme_path).unwrap();
        assert!(issues.is_empty());
    }

    #[test]
    fn test_verify_cli_reference_missing_file() {
        let verifier = CompletenessVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let cli_path = temp_dir.path().join("CLI_REFERENCE.md");

        let issues = verifier.verify_cli_reference(&cli_path, 5).unwrap();
        assert!(!issues.is_empty());
        assert!(issues[0].contains("not found"));
    }

    #[test]
    fn test_verify_architecture_missing_file() {
        let verifier = CompletenessVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let arch_path = temp_dir.path().join("ARCHITECTURE.md");

        let issues = verifier.verify_architecture(&arch_path, 3).unwrap();
        assert!(!issues.is_empty());
        assert!(issues[0].contains("not found"));
    }

    #[test]
    fn test_verify_api_docs_missing_file() {
        let verifier = CompletenessVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let api_path = temp_dir.path().join("API_REFERENCE.md");

        let issues = verifier.verify_api_docs(&api_path, 10).unwrap();
        assert!(!issues.is_empty());
        assert!(issues[0].contains("not found"));
    }
}
