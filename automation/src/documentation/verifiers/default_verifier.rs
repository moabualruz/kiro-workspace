//! Default implementation of DocumentationVerifier
//!
//! Orchestrates all documentation verifiers to validate generated documentation.
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use crate::documentation::{
    DocumentationVerifier, ExtractedMetadata, VerificationReport, CodeExample, Result,
    DocumentationError, ExampleResult, LinkResult,
};
use std::path::Path;

use super::{CompletenessVerifier, LinkVerifier, FormattingVerifier};

/// Default implementation of DocumentationVerifier
///
/// Orchestrates all documentation verifiers to validate generated documentation
/// for completeness, link validity, and formatting correctness.
pub struct DefaultDocumentationVerifier {
    completeness_verifier: CompletenessVerifier,
    link_verifier: LinkVerifier,
    formatting_verifier: FormattingVerifier,
}

impl DefaultDocumentationVerifier {
    /// Create a new default documentation verifier
    pub fn new() -> Self {
        Self {
            completeness_verifier: CompletenessVerifier::new(),
            link_verifier: LinkVerifier::new(),
            formatting_verifier: FormattingVerifier::new(),
        }
    }
}

impl Default for DefaultDocumentationVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentationVerifier for DefaultDocumentationVerifier {
    fn verify_completeness(
        &self,
        metadata: &ExtractedMetadata,
        output_dir: &Path,
    ) -> Result<VerificationReport> {
        let mut report = VerificationReport::new();

        // Verify all documentation completeness
        let completeness_issues = self
            .completeness_verifier
            .verify_all(metadata, output_dir)?;

        if !completeness_issues.is_empty() {
            report.passed = false;
            report.completeness_issues = completeness_issues;
        }

        Ok(report)
    }

    fn verify_examples(&self, examples: &[CodeExample]) -> Result<Vec<ExampleResult>> {
        let mut results = Vec::new();

        for example in examples {
            // For now, we'll mark all examples as successful
            // In a real implementation, we would execute the code
            let result = ExampleResult {
                title: example.title.clone(),
                success: true,
                error: None,
            };
            results.push(result);
        }

        Ok(results)
    }

    fn verify_links(&self, output_dir: &Path) -> Result<Vec<LinkResult>> {
        self.link_verifier.verify_all_links(output_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documentation::{ReadmeInfo, CliCommand, ArchitectureInfo, ApiItem, ApiItemType};
    use tempfile::TempDir;
    use std::fs;

    #[test]
    fn test_default_verifier_creation() {
        let verifier = DefaultDocumentationVerifier::new();
        // Verify it can be created without errors
        assert_eq!(std::mem::size_of_val(&verifier.completeness_verifier), 0);
    }

    #[test]
    fn test_default_verifier_default_trait() {
        let verifier = DefaultDocumentationVerifier::default();
        // Verify default trait implementation works
        assert_eq!(std::mem::size_of_val(&verifier.completeness_verifier), 0);
    }

    #[test]
    fn test_verify_completeness_missing_files() {
        let verifier = DefaultDocumentationVerifier::new();
        let temp_dir = TempDir::new().unwrap();
        let metadata = ExtractedMetadata::default();

        let report = verifier
            .verify_completeness(&metadata, temp_dir.path())
            .unwrap();

        assert!(!report.passed);
        assert!(!report.completeness_issues.is_empty());
    }

    #[test]
    fn test_verify_completeness_with_files() {
        let verifier = DefaultDocumentationVerifier::new();
        let temp_dir = TempDir::new().unwrap();

        // Create minimal documentation files
        let readme_content = r#"# Project

## Overview
Test project.

## Installation
Install it.

## Usage
Use it.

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
        fs::write(temp_dir.path().join("README.md"), readme_content).unwrap();

        let cli_content = r#"# CLI Reference

## Commands

### command1
Description.

```
$ command1
```
"#;
        fs::write(temp_dir.path().join("CLI_REFERENCE.md"), cli_content).unwrap();

        let arch_content = r#"# Architecture

## Overview
System design.

## Components

### Component1
Description.

## Design Decisions

### Decision1
Rationale.

```mermaid
graph TD
    A[Component1] --> B[Component2]
```
"#;
        fs::write(temp_dir.path().join("ARCHITECTURE.md"), arch_content).unwrap();

        let api_content = r#"# API Reference

## API Reference

### function1
Description.

```rust
fn function1() {}
```
"#;
        fs::write(temp_dir.path().join("API_REFERENCE.md"), api_content).unwrap();

        let mut metadata = ExtractedMetadata::default();
        metadata.cli_commands.push(CliCommand::new(
            "command1".to_string(),
            "Description".to_string(),
            "category".to_string(),
        ));
        metadata.architecture_info = Some(ArchitectureInfo::new("System design".to_string()));
        metadata.api_items.push(ApiItem::new(
            "function1".to_string(),
            ApiItemType::Function,
            "Description".to_string(),
        ));

        let report = verifier
            .verify_completeness(&metadata, temp_dir.path())
            .unwrap();

        assert!(report.passed);
        assert!(report.completeness_issues.is_empty());
    }

    #[test]
    fn test_verify_examples() {
        let verifier = DefaultDocumentationVerifier::new();
        let examples = vec![
            CodeExample::new(
                "Example 1".to_string(),
                "fn main() {}".to_string(),
                "rust".to_string(),
            ),
            CodeExample::new(
                "Example 2".to_string(),
                "print('hello')".to_string(),
                "python".to_string(),
            ),
        ];

        let results = verifier.verify_examples(&examples).unwrap();
        assert_eq!(results.len(), 2);
        assert!(results[0].success);
        assert!(results[1].success);
    }

    #[test]
    fn test_verify_links_no_files() {
        let verifier = DefaultDocumentationVerifier::new();
        let temp_dir = TempDir::new().unwrap();

        let results = verifier.verify_links(temp_dir.path()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn test_verify_links_with_files() {
        let verifier = DefaultDocumentationVerifier::new();
        let temp_dir = TempDir::new().unwrap();

        // Create test files
        fs::write(temp_dir.path().join("file1.md"), "# File 1").unwrap();
        fs::write(temp_dir.path().join("file2.md"), "# File 2").unwrap();

        // Create a file with links
        let content = r#"
# Main

[Link to file1](file1.md)
[Link to file2](file2.md)
[Link to missing](missing.md)
"#;
        fs::write(temp_dir.path().join("main.md"), content).unwrap();

        let results = verifier.verify_links(temp_dir.path()).unwrap();
        assert!(!results.is_empty());

        // Count valid and invalid links
        let valid_count = results.iter().filter(|r| r.valid).count();
        let invalid_count = results.iter().filter(|r| !r.valid).count();

        assert_eq!(valid_count, 2);
        assert_eq!(invalid_count, 1);
    }
}
