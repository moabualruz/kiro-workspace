//! Property-based tests for website generator verification engine
//!
//! **Feature: f31-website, Property 6: Markdown Validity and Linting**
//! **Feature: f31-website, Property 7: Link Validity**
//! **Feature: f31-website, Property 8: Code Example Correctness**
//! **Validates: Requirements F31-1.4, F31-2.4, F31-3.4, F31-4.4**

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::website_generator::{VerificationEngine, WebsiteStructure};

/// Property 6: Markdown Validity and Linting
///
/// For any generated Markdown file, the verification engine SHALL validate
/// that the file is syntactically valid and passes linting checks.
#[test]
fn prop_markdown_validity_and_linting() {
    proptest!(|(
        title in "[A-Z][a-zA-Z0-9 ]{5,50}",
        content in "[a-zA-Z0-9 .,!?]{20,200}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).expect("Failed to create docs dir");

        // Create a valid Markdown file
        let markdown_content = format!("# {}\n\n{}\n", title, content);
        let test_file = structure.docs_dir.join("test.md");
        fs::write(&test_file, &markdown_content).expect("Failed to write test file");

        // Verify Markdown syntax
        let engine = VerificationEngine::new();
        prop_assert!(
            engine.verify_markdown_syntax(&structure).is_ok(),
            "Markdown validation failed for valid content"
        );
    });
}

/// Property 6b: Invalid Markdown Detection
///
/// For any invalid Markdown file (empty or no headings), the verification
/// engine SHALL detect the issue and return an error.
#[test]
fn prop_invalid_markdown_detection() {
    proptest!(|(_seed in 0u64..100)| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).expect("Failed to create docs dir");

        // Create an invalid Markdown file (empty)
        let test_file = structure.docs_dir.join("invalid.md");
        fs::write(&test_file, "").expect("Failed to write test file");

        // Verify Markdown validation detects the issue
        let engine = VerificationEngine::new();
        prop_assert!(
            engine.verify_markdown_syntax(&structure).is_err(),
            "Markdown validation should fail for empty file"
        );
    });
}

/// Property 7: Link Validity
///
/// For any generated website with valid internal links, the verification
/// engine SHALL validate that all links point to existing files.
#[test]
fn prop_link_validity() {
    proptest!(|(
        link_text in "[a-zA-Z0-9 ]{5,30}",
        filename in "[a-z0-9_-]{5,20}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).expect("Failed to create docs dir");

        // Create a target file
        let target_file = structure.docs_dir.join(format!("{}.md", filename));
        fs::write(&target_file, "# Target\n\nContent").expect("Failed to write target file");

        // Create a file with a valid link
        let markdown_content = format!(
            "# Test\n\n[{}]({}.md)\n",
            link_text, filename
        );
        let test_file = structure.docs_dir.join("test.md");
        fs::write(&test_file, &markdown_content).expect("Failed to write test file");

        // Verify links
        let engine = VerificationEngine::new();
        prop_assert!(
            engine.verify_links(&structure).is_ok(),
            "Link validation failed for valid links"
        );
    });
}

/// Property 7b: Broken Link Detection
///
/// For any generated website with broken internal links, the verification
/// engine SHALL detect the issue and return an error.
#[test]
fn prop_broken_link_detection() {
    proptest!(|(
        link_text in "[a-zA-Z0-9 ]{5,30}",
        filename in "[a-z0-9_-]{5,20}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).expect("Failed to create docs dir");

        // Create a file with a broken link (target doesn't exist)
        let markdown_content = format!(
            "# Test\n\n[{}](nonexistent-{}.md)\n",
            link_text, filename
        );
        let test_file = structure.docs_dir.join("test.md");
        fs::write(&test_file, &markdown_content).expect("Failed to write test file");

        // Verify links detects the broken link
        let engine = VerificationEngine::new();
        prop_assert!(
            engine.verify_links(&structure).is_err(),
            "Link validation should fail for broken links"
        );
    });
}

/// Property 8: Code Example Correctness
///
/// For any generated Markdown file with code examples, the verification
/// engine SHALL validate that code blocks are not empty.
#[test]
fn prop_code_example_correctness() {
    proptest!(|(
        language in "[a-z]{2,10}",
        code in "[a-zA-Z0-9 (){};:=+\\-*/.]{10,100}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).expect("Failed to create docs dir");

        // Create a file with valid code examples
        let markdown_content = format!(
            "# Test\n\n```{}\n{}\n```\n",
            language, code
        );
        let test_file = structure.docs_dir.join("test.md");
        fs::write(&test_file, &markdown_content).expect("Failed to write test file");

        // Verify code examples
        let engine = VerificationEngine::new();
        prop_assert!(
            engine.verify_code_examples(&structure).is_ok(),
            "Code example validation failed for valid code"
        );
    });
}

/// Property 8b: Empty Code Block Detection
///
/// For any generated Markdown file with empty code blocks, the verification
/// engine SHALL detect the issue and return an error.
#[test]
fn prop_empty_code_block_detection() {
    proptest!(|(
        language in "[a-z]{2,10}"
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).expect("Failed to create docs dir");

        // Create a file with an empty code block
        let markdown_content = format!(
            "# Test\n\n```{}\n\n```\n",
            language
        );
        let test_file = structure.docs_dir.join("test.md");
        fs::write(&test_file, &markdown_content).expect("Failed to write test file");

        // Verify code examples detects empty blocks
        let engine = VerificationEngine::new();
        prop_assert!(
            engine.verify_code_examples(&structure).is_err(),
            "Code example validation should fail for empty code blocks"
        );
    });
}
