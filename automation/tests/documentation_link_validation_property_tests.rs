//! Property-based tests for documentation link validation
//!
//! **Feature: f27-documentation, Property 2: README links to other documentation**
//! **Validates: Requirements F27-1.4**
//!
//! Tests that all links in generated documentation are valid and point to existing files.

use std::fs;
use tempfile::TempDir;
use workspace_tools::documentation::verifiers::LinkVerifier;

#[test]
fn test_property_readme_links_are_valid() {
    // **Feature: f27-documentation, Property 2: README links to other documentation**
    // **Validates: Requirements F27-1.4**
    //
    // For any generated README, all links to architecture documentation and API reference
    // SHALL be valid markdown links pointing to existing files.

    let verifier = LinkVerifier::new();
    let temp_dir = TempDir::new().unwrap();

    // Create target documentation files
    fs::write(
        temp_dir.path().join("ARCHITECTURE.md"),
        "# Architecture\n\nSystem design.",
    )
    .unwrap();
    fs::write(
        temp_dir.path().join("API_REFERENCE.md"),
        "# API Reference\n\nPublic APIs.",
    )
    .unwrap();
    fs::write(
        temp_dir.path().join("CLI_REFERENCE.md"),
        "# CLI Reference\n\nCommands.",
    )
    .unwrap();

    // Create README with links to other documentation
    let readme_content = r#"# My Project

## Overview
This is a test project.

## Installation
Run `cargo install`.

## Usage
Use the CLI tool. See [CLI Reference](CLI_REFERENCE.md) for details.

## Architecture
For system design details, see [Architecture](ARCHITECTURE.md).

## API
For programmatic usage, see [API Reference](API_REFERENCE.md).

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

    // Verify all links in README
    let results = verifier
        .verify_file_links(&temp_dir.path().join("README.md"))
        .unwrap();

    // All links should be valid
    assert!(!results.is_empty(), "README should contain links");
    for result in &results {
        assert!(
            result.valid,
            "Link '{}' should be valid, but got error: {:?}",
            result.link_target, result.error
        );
    }

    // Verify we found the expected links
    let link_targets: Vec<_> = results.iter().map(|r| r.link_target.as_str()).collect();
    assert!(
        link_targets.contains(&"CLI_REFERENCE.md"),
        "README should link to CLI_REFERENCE.md"
    );
    assert!(
        link_targets.contains(&"ARCHITECTURE.md"),
        "README should link to ARCHITECTURE.md"
    );
    assert!(
        link_targets.contains(&"API_REFERENCE.md"),
        "README should link to API_REFERENCE.md"
    );
}

#[test]
fn test_property_broken_links_are_detected() {
    // **Feature: f27-documentation, Property 2: README links to other documentation**
    // **Validates: Requirements F27-1.4**
    //
    // For any generated README with broken links, the verifier SHALL detect them
    // and report them as invalid.

    let verifier = LinkVerifier::new();
    let temp_dir = TempDir::new().unwrap();

    // Create README with some broken links
    let readme_content = r#"# My Project

## Documentation
- [Valid Link](ARCHITECTURE.md)
- [Broken Link](MISSING.md)
- [Another Broken](NONEXISTENT.md)
"#;
    fs::write(temp_dir.path().join("README.md"), readme_content).unwrap();
    fs::write(temp_dir.path().join("ARCHITECTURE.md"), "# Architecture").unwrap();

    // Verify links
    let results = verifier
        .verify_file_links(&temp_dir.path().join("README.md"))
        .unwrap();

    // Should find 3 links
    assert_eq!(results.len(), 3, "Should find 3 links");

    // Check validity
    let valid_count = results.iter().filter(|r| r.valid).count();
    let invalid_count = results.iter().filter(|r| !r.valid).count();

    assert_eq!(valid_count, 1, "Should have 1 valid link");
    assert_eq!(invalid_count, 2, "Should have 2 invalid links");

    // Verify broken links have error messages
    for result in &results {
        if !result.valid {
            assert!(
                result.error.is_some(),
                "Invalid link should have error message"
            );
        }
    }
}

#[test]
fn test_property_anchor_links_are_validated() {
    // **Feature: f27-documentation, Property 2: README links to other documentation**
    // **Validates: Requirements F27-1.4**
    //
    // For any generated documentation with anchor links, the verifier SHALL validate
    // that the anchor exists in the target file.

    let verifier = LinkVerifier::new();
    let temp_dir = TempDir::new().unwrap();

    // Create target file with sections
    let arch_content = r#"# Architecture

## Overview
System design.

## Components
Major components.

## Design Decisions
Key decisions.
"#;
    fs::write(temp_dir.path().join("ARCHITECTURE.md"), arch_content).unwrap();

    // Create README with anchor links
    let readme_content = r#"# My Project

- [Architecture Overview](ARCHITECTURE.md#overview)
- [Components](ARCHITECTURE.md#components)
- [Design Decisions](ARCHITECTURE.md#design-decisions)
- [Missing Section](ARCHITECTURE.md#missing-section)
"#;
    fs::write(temp_dir.path().join("README.md"), readme_content).unwrap();

    // Verify links
    let results = verifier
        .verify_file_links(&temp_dir.path().join("README.md"))
        .unwrap();

    // Should find 4 links
    assert_eq!(results.len(), 4, "Should find 4 links");

    // Check validity
    let valid_count = results.iter().filter(|r| r.valid).count();
    let invalid_count = results.iter().filter(|r| !r.valid).count();

    assert_eq!(valid_count, 3, "Should have 3 valid anchor links");
    assert_eq!(invalid_count, 1, "Should have 1 invalid anchor link");
}

#[test]
fn test_property_external_links_are_not_validated() {
    // **Feature: f27-documentation, Property 2: README links to other documentation**
    // **Validates: Requirements F27-1.4**
    //
    // For any external links (http, https, ftp), the verifier SHALL not attempt
    // to validate them and SHALL mark them as valid.

    let verifier = LinkVerifier::new();
    let temp_dir = TempDir::new().unwrap();

    // Create README with external links
    let readme_content = r#"# My Project

- [GitHub](https://github.com/example/project)
- [Documentation](https://docs.example.com)
- [FTP Server](ftp://ftp.example.com)
"#;
    fs::write(temp_dir.path().join("README.md"), readme_content).unwrap();

    // Verify links
    let results = verifier
        .verify_file_links(&temp_dir.path().join("README.md"))
        .unwrap();

    // Should find 3 links
    assert_eq!(results.len(), 3, "Should find 3 external links");

    // All external links should be marked as valid (not validated)
    for result in &results {
        assert!(
            result.valid,
            "External link '{}' should be marked as valid",
            result.link_target
        );
    }
}

#[test]
fn test_property_relative_paths_are_resolved_correctly() {
    // **Feature: f27-documentation, Property 2: README links to other documentation**
    // **Validates: Requirements F27-1.4**
    //
    // For any relative links in documentation, the verifier SHALL correctly resolve
    // them relative to the documentation file's directory.

    let verifier = LinkVerifier::new();
    let temp_dir = TempDir::new().unwrap();

    // Create subdirectory structure
    fs::create_dir(temp_dir.path().join("docs")).unwrap();
    fs::write(temp_dir.path().join("docs").join("guide.md"), "# Guide").unwrap();
    fs::write(temp_dir.path().join("ARCHITECTURE.md"), "# Architecture").unwrap();

    // Create README in subdirectory with relative links
    let readme_content = r#"# My Project

- [Architecture](../ARCHITECTURE.md)
- [Guide](guide.md)
"#;
    fs::write(
        temp_dir.path().join("docs").join("README.md"),
        readme_content,
    )
    .unwrap();

    // Verify links
    let results = verifier
        .verify_file_links(&temp_dir.path().join("docs").join("README.md"))
        .unwrap();

    // Should find 2 links
    assert_eq!(results.len(), 2, "Should find 2 relative links");

    // Both should be valid
    for result in &results {
        assert!(
            result.valid,
            "Relative link '{}' should be valid, error: {:?}",
            result.link_target, result.error
        );
    }
}
