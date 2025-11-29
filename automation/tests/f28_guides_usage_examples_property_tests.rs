/// Property-based tests for F28 - Usage Examples
///
/// These tests validate the correctness properties defined in the design document:
/// - Property 5: Usage examples completeness
/// - Property 6: Usage examples execution
/// - Property 7: Usage examples coverage
///
/// Feature: f28-guides
/// Validates: Requirements F28-3.1, F28-3.2, F28-3.3, F28-3.4

use std::fs;
use std::path::Path;

#[test]
fn test_usage_examples_file_exists() {
    // Property 5: Usage examples completeness
    // The usage examples documentation file SHALL exist
    // Validates: Requirements F28-3.1, F28-3.3

    let examples_path = "automation/docs/usage-examples.md";
    assert!(
        Path::new(examples_path).exists(),
        "Usage examples file should exist at {}",
        examples_path
    );
}

#[test]
fn test_usage_examples_contains_multiple_examples() {
    // Property 7: Usage examples coverage
    // The documentation SHALL include at least 5 examples
    // Validates: Requirements F28-3.4

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Count examples by looking for "Example" headings
    let example_count = content.matches("## Example").count();
    assert!(
        example_count >= 5,
        "Usage examples should include at least 5 examples (found {})",
        example_count
    );
}

#[test]
fn test_each_example_has_description() {
    // Property 5: Usage examples completeness
    // Each example SHALL include a description
    // Validates: Requirements F28-3.1, F28-3.3

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Check for description sections
    assert!(
        content.contains("### Description"),
        "Examples should include description sections"
    );

    // Count description sections
    let description_count = content.matches("### Description").count();
    assert!(
        description_count >= 5,
        "Should have at least 5 description sections (found {})",
        description_count
    );
}

#[test]
fn test_each_example_has_command() {
    // Property 5: Usage examples completeness
    // Each example SHALL include a complete, runnable command
    // Validates: Requirements F28-3.1, F28-3.3

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Check for command sections
    assert!(
        content.contains("### Command"),
        "Examples should include command sections"
    );

    // Count command sections
    let command_count = content.matches("### Command").count();
    assert!(
        command_count >= 5,
        "Should have at least 5 command sections (found {})",
        command_count
    );

    // Check for code blocks with commands
    assert!(
        content.contains("```bash") || content.contains("```"),
        "Examples should include code blocks with commands"
    );
}

#[test]
fn test_each_example_has_expected_output() {
    // Property 6: Usage examples execution
    // Each example SHALL include expected output
    // Validates: Requirements F28-3.2

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Check for expected output sections
    assert!(
        content.contains("### Expected Output"),
        "Examples should include expected output sections"
    );

    // Count expected output sections
    let output_count = content.matches("### Expected Output").count();
    assert!(
        output_count >= 5,
        "Should have at least 5 expected output sections (found {})",
        output_count
    );
}

#[test]
fn test_each_example_has_explanation() {
    // Property 5: Usage examples completeness
    // Each example SHALL include an explanation
    // Validates: Requirements F28-3.1, F28-3.3

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Check for explanation sections
    assert!(
        content.contains("### Explanation"),
        "Examples should include explanation sections"
    );

    // Count explanation sections
    let explanation_count = content.matches("### Explanation").count();
    assert!(
        explanation_count >= 5,
        "Should have at least 5 explanation sections (found {})",
        explanation_count
    );
}

#[test]
fn test_usage_examples_contains_help_command() {
    // Property 6: Usage examples execution
    // Examples should include help command
    // Validates: Requirements F28-3.2

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("--help") || content.contains("wst --help"),
        "Usage examples should include help command example"
    );
}

#[test]
fn test_usage_examples_contains_build_command() {
    // Property 6: Usage examples execution
    // Examples should include build command
    // Validates: Requirements F28-3.2

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("cargo build"),
        "Usage examples should include build command example"
    );
}

#[test]
fn test_usage_examples_contains_test_command() {
    // Property 6: Usage examples execution
    // Examples should include test command
    // Validates: Requirements F28-3.2

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("cargo test"),
        "Usage examples should include test command example"
    );
}

#[test]
fn test_usage_examples_contains_quality_checks() {
    // Property 6: Usage examples execution
    // Examples should include quality check commands
    // Validates: Requirements F28-3.2

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("cargo clippy") || content.contains("cargo fmt"),
        "Usage examples should include quality check commands"
    );
}

#[test]
fn test_usage_examples_contains_documentation_command() {
    // Property 6: Usage examples execution
    // Examples should include documentation generation command
    // Validates: Requirements F28-3.2

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("cargo doc"),
        "Usage examples should include documentation command example"
    );
}

#[test]
fn test_usage_examples_is_valid_markdown() {
    // Property 5: Usage examples completeness
    // The file should be valid Markdown
    // Validates: Requirements F28-3.1

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Check for markdown heading
    assert!(
        content.starts_with("#"),
        "Usage examples file should start with a markdown heading"
    );

    // Check for balanced code blocks
    let code_block_count = content.matches("```").count();
    assert_eq!(
        code_block_count % 2,
        0,
        "Usage examples should have balanced code blocks (found {} backticks)",
        code_block_count
    );
}

#[test]
fn test_usage_examples_contains_table_of_contents() {
    // Property 5: Usage examples completeness
    // The file should have a table of contents
    // Validates: Requirements F28-3.1

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("Table of Contents") || content.contains("table of contents"),
        "Usage examples should contain a table of contents"
    );
}

#[test]
fn test_usage_examples_contains_next_steps() {
    // Property 5: Usage examples completeness
    // The file should include next steps
    // Validates: Requirements F28-3.1

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("Next Steps") || content.contains("next steps"),
        "Usage examples should contain next steps section"
    );
}

#[test]
fn test_usage_examples_contains_troubleshooting() {
    // Property 5: Usage examples completeness
    // The file should include troubleshooting section
    // Validates: Requirements F28-3.1

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("Troubleshooting") || content.contains("troubleshooting"),
        "Usage examples should contain troubleshooting section"
    );
}

#[test]
fn test_usage_examples_contains_common_workflows() {
    // Property 5: Usage examples completeness
    // The file should include common workflows
    // Validates: Requirements F28-3.1

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    assert!(
        content.contains("Workflow") || content.contains("workflow"),
        "Usage examples should contain common workflows section"
    );
}

#[test]
fn test_usage_examples_has_related_commands() {
    // Property 5: Usage examples completeness
    // Examples should include related commands
    // Validates: Requirements F28-3.1

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Check for related commands sections
    assert!(
        content.contains("Related") || content.contains("related"),
        "Examples should include related commands or information"
    );
}

#[test]
fn test_usage_examples_has_verification_sections() {
    // Property 6: Usage examples execution
    // Examples should include verification sections
    // Validates: Requirements F28-3.2

    let examples_path = "automation/docs/usage-examples.md";
    let content = fs::read_to_string(examples_path)
        .expect("Failed to read usage examples file");

    // Check for verification sections
    assert!(
        content.contains("Verification") || content.contains("verification"),
        "Examples should include verification sections"
    );
}
