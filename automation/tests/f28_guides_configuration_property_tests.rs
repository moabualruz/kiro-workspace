/// Property-based tests for F28 - Configuration Documentation
///
/// These tests validate the correctness properties defined in the design document:
/// - Property 8: Configuration documentation completeness
/// - Property 9: Configuration option application
///
/// Feature: f28-guides
/// Validates: Requirements F28-4.1, F28-4.2, F28-4.3, F28-4.4
use std::fs;
use std::path::Path;

#[test]
fn test_configuration_file_exists() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation file SHALL exist
    // Validates: Requirements F28-4.1, F28-4.2, F28-4.3

    let config_path = "automation/docs/configuration.md";
    assert!(
        Path::new(config_path).exists(),
        "Configuration documentation file should exist at {}",
        config_path
    );
}

#[test]
fn test_configuration_has_table_of_contents() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL include a table of contents
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Table of Contents"),
        "Configuration documentation should include a table of contents"
    );
}

#[test]
fn test_configuration_has_overview_section() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL include an overview section
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Configuration Overview"),
        "Configuration documentation should include an overview section"
    );
}

#[test]
fn test_configuration_documents_environment_variables() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL document environment variables
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Environment Variables"),
        "Configuration documentation should document environment variables"
    );

    // Check for specific environment variables
    assert!(
        content.contains("RUST_LOG"),
        "Configuration documentation should document RUST_LOG variable"
    );

    assert!(
        content.contains("WST_OUTPUT_FORMAT"),
        "Configuration documentation should document WST_OUTPUT_FORMAT variable"
    );
}

#[test]
fn test_configuration_documents_command_line_arguments() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL document command-line arguments
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Command-Line Arguments"),
        "Configuration documentation should document command-line arguments"
    );

    // Check for specific arguments
    assert!(
        content.contains("--help"),
        "Configuration documentation should document --help argument"
    );

    assert!(
        content.contains("--verbose"),
        "Configuration documentation should document --verbose argument"
    );
}

#[test]
fn test_configuration_documents_configuration_files() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL document configuration files
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Configuration Files"),
        "Configuration documentation should document configuration files"
    );

    // Check for file format documentation
    assert!(
        content.contains("YAML") || content.contains("yaml"),
        "Configuration documentation should document YAML format"
    );

    assert!(
        content.contains("TOML") || content.contains("toml"),
        "Configuration documentation should document TOML format"
    );
}

#[test]
fn test_configuration_includes_examples() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL include examples
    // Validates: Requirements F28-4.2, F28-4.3

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Configuration Examples"),
        "Configuration documentation should include examples section"
    );

    // Check for specific examples
    assert!(
        content.contains("Development Environment") || content.contains("development"),
        "Configuration documentation should include development environment example"
    );

    assert!(
        content.contains("CI/CD") || content.contains("ci/cd"),
        "Configuration documentation should include CI/CD example"
    );
}

#[test]
fn test_configuration_includes_reference() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL include a reference section
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Configuration Options Reference") || content.contains("reference"),
        "Configuration documentation should include a reference section"
    );
}

#[test]
fn test_configuration_includes_troubleshooting() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL include troubleshooting section
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Troubleshooting"),
        "Configuration documentation should include troubleshooting section"
    );
}

#[test]
fn test_configuration_includes_best_practices() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL include best practices
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Best Practices"),
        "Configuration documentation should include best practices section"
    );
}

#[test]
fn test_configuration_documents_all_global_options() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL document all global options
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for global options documentation
    assert!(
        content.contains("Global")
            && (content.contains("Environment") || content.contains("Arguments")),
        "Configuration documentation should document global options"
    );
}

#[test]
fn test_configuration_documents_feature_specific_options() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL document feature-specific options
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for feature-specific options
    assert!(
        content.contains("generation") || content.contains("Generation"),
        "Configuration documentation should document generation options"
    );

    assert!(
        content.contains("mcp") || content.contains("MCP"),
        "Configuration documentation should document MCP options"
    );
}

#[test]
fn test_configuration_includes_default_values() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL include default values for each option
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for default values in tables
    assert!(
        content.contains("Default"),
        "Configuration documentation should include default values"
    );

    // Check for specific defaults
    assert!(
        content.contains("info") || content.contains("3000"),
        "Configuration documentation should specify default values"
    );
}

#[test]
fn test_configuration_includes_descriptions() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL include descriptions for each option
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for descriptions in tables
    assert!(
        content.contains("Description"),
        "Configuration documentation should include descriptions"
    );
}

#[test]
fn test_configuration_includes_valid_values() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL include valid values for each option
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for valid values documentation
    assert!(
        content.contains("Valid") || content.contains("valid"),
        "Configuration documentation should include valid values"
    );

    // Check for specific valid values
    assert!(
        content.contains("trace") || content.contains("debug") || content.contains("info"),
        "Configuration documentation should specify valid logging levels"
    );
}

#[test]
fn test_configuration_includes_usage_examples() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL include usage examples
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for code blocks with examples
    assert!(
        content.contains("```bash") || content.contains("```yaml") || content.contains("```toml"),
        "Configuration documentation should include usage examples"
    );

    // Check for specific examples
    assert!(
        content.contains("RUST_LOG=debug") || content.contains("WST_OUTPUT_FORMAT=json"),
        "Configuration documentation should include specific usage examples"
    );
}

#[test]
fn test_configuration_is_valid_markdown() {
    // Property 8: Configuration documentation completeness
    // The file should be valid Markdown
    // Validates: Requirements F28-4.1

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for markdown heading
    assert!(
        content.starts_with("#"),
        "Configuration documentation file should start with a markdown heading"
    );

    // Check for balanced code blocks
    let code_block_count = content.matches("```").count();
    assert_eq!(
        code_block_count % 2,
        0,
        "Configuration documentation should have balanced code blocks (found {} backticks)",
        code_block_count
    );
}

#[test]
fn test_configuration_has_next_steps() {
    // Property 8: Configuration documentation completeness
    // The file should include next steps
    // Validates: Requirements F28-4.1

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("Next Steps") || content.contains("next steps"),
        "Configuration documentation should contain next steps section"
    );
}

#[test]
fn test_configuration_documents_precedence() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL document configuration precedence
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains("precedence") || content.contains("Precedence"),
        "Configuration documentation should document configuration precedence"
    );
}

#[test]
fn test_configuration_documents_file_locations() {
    // Property 8: Configuration documentation completeness
    // The configuration documentation SHALL document configuration file locations
    // Validates: Requirements F28-4.1, F28-4.2

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    assert!(
        content.contains(".wst/config")
            || content.contains("config.yaml")
            || content.contains("config.toml"),
        "Configuration documentation should document configuration file locations"
    );
}

#[test]
fn test_configuration_includes_environment_variable_examples() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL include environment variable examples
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for environment variable examples
    assert!(
        content.contains("export") || content.contains("RUST_LOG="),
        "Configuration documentation should include environment variable examples"
    );
}

#[test]
fn test_configuration_includes_yaml_examples() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL include YAML configuration examples
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for YAML examples
    assert!(
        content.contains("logging:") || content.contains("output:"),
        "Configuration documentation should include YAML configuration examples"
    );
}

#[test]
fn test_configuration_includes_toml_examples() {
    // Property 9: Configuration option application
    // The configuration documentation SHALL include TOML configuration examples
    // Validates: Requirements F28-4.3, F28-4.4

    let config_path = "automation/docs/configuration.md";
    let content =
        fs::read_to_string(config_path).expect("Failed to read configuration documentation file");

    // Check for TOML examples
    assert!(
        content.contains("[logging]") || content.contains("[output]"),
        "Configuration documentation should include TOML configuration examples"
    );
}
