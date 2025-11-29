/// Property-based tests for F28 - Getting Started Guide
///
/// These tests validate the correctness properties defined in the design document:
/// - Property 3: Getting started guide structure
/// - Property 4: Quick-start execution time
///
/// Feature: f28-guides
/// Validates: Requirements F28-2.1, F28-2.2, F28-2.3

use std::fs;
use std::path::Path;

#[test]
fn test_getting_started_guide_exists() {
    // Property 3: Getting started guide structure
    // The getting started guide SHALL exist and be accessible
    // Validates: Requirements F28-2.1, F28-2.3

    let guide_path = "automation/GETTING_STARTED.md";
    assert!(
        Path::new(guide_path).exists(),
        "Getting started guide should exist at {}",
        guide_path
    );
}

#[test]
fn test_getting_started_contains_quick_start_section() {
    // Property 3: Getting started guide structure
    // The guide SHALL include a quick-start section
    // Validates: Requirements F28-2.1, F28-2.2

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Quick Start") || content.contains("quick start"),
        "Getting started guide should contain a quick-start section"
    );
}

#[test]
fn test_getting_started_contains_basic_concepts() {
    // Property 3: Getting started guide structure
    // The guide SHALL include basic concepts and terminology
    // Validates: Requirements F28-2.1

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Basic Concepts") || content.contains("basic concepts"),
        "Getting started guide should contain basic concepts section"
    );

    assert!(
        content.contains("Terminology") || content.contains("terminology"),
        "Getting started guide should contain terminology section"
    );
}

#[test]
fn test_getting_started_contains_next_steps() {
    // Property 3: Getting started guide structure
    // The guide SHALL include links to advanced documentation
    // Validates: Requirements F28-2.3

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Next Steps") || content.contains("next steps"),
        "Getting started guide should contain next steps section"
    );
}

#[test]
fn test_getting_started_links_to_installation_guides() {
    // Property 3: Getting started guide structure
    // The guide SHALL link to installation guides
    // Validates: Requirements F28-2.3

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Installation") || content.contains("installation"),
        "Getting started guide should link to installation guides"
    );

    assert!(
        content.contains("docs/installation") || content.contains("linux-installation")
            || content.contains("macos-installation")
            || content.contains("windows-installation"),
        "Getting started guide should contain links to platform-specific installation guides"
    );
}

#[test]
fn test_getting_started_links_to_usage_examples() {
    // Property 3: Getting started guide structure
    // The guide SHALL link to usage examples
    // Validates: Requirements F28-2.3

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("usage-examples") || content.contains("Usage Examples")
            || content.contains("usage examples"),
        "Getting started guide should link to usage examples"
    );
}

#[test]
fn test_getting_started_links_to_configuration() {
    // Property 3: Getting started guide structure
    // The guide SHALL link to configuration documentation
    // Validates: Requirements F28-2.3

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("configuration") || content.contains("Configuration"),
        "Getting started guide should link to configuration documentation"
    );
}

#[test]
fn test_getting_started_contains_quick_start_steps() {
    // Property 4: Quick-start execution time
    // The quick-start section SHALL contain numbered steps
    // Validates: Requirements F28-2.2

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    // Check for numbered steps in quick-start section
    assert!(
        content.contains("1.") || content.contains("Step 1") || content.contains("step 1"),
        "Quick-start section should contain numbered steps"
    );

    assert!(
        content.contains("2.") || content.contains("Step 2") || content.contains("step 2"),
        "Quick-start section should contain at least 2 steps"
    );

    assert!(
        content.contains("3.") || content.contains("Step 3") || content.contains("step 3"),
        "Quick-start section should contain at least 3 steps"
    );
}

#[test]
fn test_getting_started_contains_expected_output() {
    // Property 4: Quick-start execution time
    // The quick-start section SHALL include expected output
    // Validates: Requirements F28-2.2

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Expected Output") || content.contains("expected output"),
        "Quick-start section should include expected output"
    );
}

#[test]
fn test_getting_started_contains_verification_steps() {
    // Property 4: Quick-start execution time
    // The quick-start section SHALL include verification steps
    // Validates: Requirements F28-2.2

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Verification") || content.contains("verification")
            || content.contains("Congratulations"),
        "Quick-start section should include verification steps"
    );
}

#[test]
fn test_getting_started_contains_build_command() {
    // Property 4: Quick-start execution time
    // The quick-start section SHALL include build command
    // Validates: Requirements F28-2.2

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("cargo build"),
        "Quick-start section should include cargo build command"
    );
}

#[test]
fn test_getting_started_contains_test_command() {
    // Property 4: Quick-start execution time
    // The quick-start section SHALL include test command
    // Validates: Requirements F28-2.2

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("cargo test"),
        "Quick-start section should include cargo test command"
    );
}

#[test]
fn test_getting_started_is_valid_markdown() {
    // Property 3: Getting started guide structure
    // The guide should be valid Markdown
    // Validates: Requirements F28-2.1

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    // Check for markdown heading
    assert!(
        content.starts_with("#"),
        "Getting started guide should start with a markdown heading"
    );

    // Check for balanced code blocks
    let code_block_count = content.matches("```").count();
    assert_eq!(
        code_block_count % 2,
        0,
        "Getting started guide should have balanced code blocks (found {} backticks)",
        code_block_count
    );
}

#[test]
fn test_getting_started_contains_table_of_contents() {
    // Property 3: Getting started guide structure
    // The guide should have a table of contents
    // Validates: Requirements F28-2.1

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Table of Contents") || content.contains("table of contents"),
        "Getting started guide should contain a table of contents"
    );
}

#[test]
fn test_getting_started_contains_core_concepts() {
    // Property 3: Getting started guide structure
    // The guide should explain core concepts
    // Validates: Requirements F28-2.1

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    // Check for key concepts
    assert!(
        content.contains("Workspace Automation Tools") || content.contains("WST"),
        "Getting started guide should explain what WST is"
    );

    assert!(
        content.contains("Layered Architecture") || content.contains("layered architecture"),
        "Getting started guide should explain the architecture"
    );

    assert!(
        content.contains("Command Pattern") || content.contains("command pattern"),
        "Getting started guide should explain the command pattern"
    );
}

#[test]
fn test_getting_started_contains_common_workflows() {
    // Property 3: Getting started guide structure
    // The guide should include common workflows
    // Validates: Requirements F28-2.1

    let guide_path = "automation/GETTING_STARTED.md";
    let content = fs::read_to_string(guide_path)
        .expect("Failed to read getting started guide");

    assert!(
        content.contains("Workflow") || content.contains("workflow"),
        "Getting started guide should include common workflows"
    );
}
