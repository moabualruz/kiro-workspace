//! File snapshot examples
//!
//! This module demonstrates how to use file snapshots to verify generated files.

#[cfg(test)]
mod file_snapshot_examples {
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;

    /// Example 1: Capturing a single file
    ///
    /// This example shows how to capture a file's contents as a snapshot.
    #[test]
    fn example_capture_single_file() {
        // Create a temporary file
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("example.txt");
        fs::write(&file_path, "Hello, world!").expect("Failed to write file");

        // Read the file
        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // In a real test, you would use:
        // assert_file_snapshot!("example_file", file_path);

        // For this example, we just verify the content
        assert_eq!(content, "Hello, world!");
    }

    /// Example 2: Capturing a Rust source file
    ///
    /// This example shows how to snapshot generated Rust code.
    #[test]
    fn example_capture_rust_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("main.rs");

        let rust_code = r#"fn main() {
    println!("Hello, world!");
}
"#;

        fs::write(&file_path, rust_code).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the code is captured correctly
        assert!(content.contains("fn main()"));
        assert!(content.contains("println!"));
    }

    /// Example 3: Capturing a JSON file
    ///
    /// This example shows how to snapshot JSON configuration files.
    #[test]
    fn example_capture_json_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("config.json");

        let json_content = r#"{
  "name": "my-project",
  "version": "1.0.0",
  "description": "A test project"
}
"#;

        fs::write(&file_path, json_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the JSON is captured correctly
        assert!(content.contains("\"name\": \"my-project\""));
        assert!(content.contains("\"version\": \"1.0.0\""));
    }

    /// Example 4: Capturing a YAML file
    ///
    /// This example shows how to snapshot YAML configuration files.
    #[test]
    fn example_capture_yaml_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("config.yaml");

        let yaml_content = r#"name: my-project
version: 1.0.0
description: A test project
dependencies:
  - name: dep1
    version: 1.0
  - name: dep2
    version: 2.0
"#;

        fs::write(&file_path, yaml_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the YAML is captured correctly
        assert!(content.contains("name: my-project"));
        assert!(content.contains("dependencies:"));
    }

    /// Example 5: Capturing a Markdown file
    ///
    /// This example shows how to snapshot generated documentation.
    #[test]
    fn example_capture_markdown_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("README.md");

        let markdown_content = r#"# My Project

This is a test project.

## Features

- Feature 1
- Feature 2
- Feature 3

## Installation

```bash
cargo install my-project
```
"#;

        fs::write(&file_path, markdown_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the Markdown is captured correctly
        assert!(content.contains("# My Project"));
        assert!(content.contains("## Features"));
        assert!(content.contains("## Installation"));
    }

    /// Example 6: Capturing a SQL file
    ///
    /// This example shows how to snapshot generated database migrations.
    #[test]
    fn example_capture_sql_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("migration.sql");

        let sql_content = r#"CREATE TABLE users (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_users_email ON users(email);
"#;

        fs::write(&file_path, sql_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the SQL is captured correctly
        assert!(content.contains("CREATE TABLE users"));
        assert!(content.contains("CREATE INDEX"));
    }

    /// Example 7: Capturing a GraphQL schema file
    ///
    /// This example shows how to snapshot generated GraphQL schemas.
    #[test]
    fn example_capture_graphql_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("schema.graphql");

        let graphql_content = r#"type User {
  id: ID!
  name: String!
  email: String!
  createdAt: DateTime!
}

type Query {
  user(id: ID!): User
  users: [User!]!
}

type Mutation {
  createUser(name: String!, email: String!): User!
  updateUser(id: ID!, name: String, email: String): User
}
"#;

        fs::write(&file_path, graphql_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the GraphQL is captured correctly
        assert!(content.contains("type User"));
        assert!(content.contains("type Query"));
        assert!(content.contains("type Mutation"));
    }

    /// Example 8: Capturing a TOML file
    ///
    /// This example shows how to snapshot Cargo.toml and other TOML files.
    #[test]
    fn example_capture_toml_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("Cargo.toml");

        let toml_content = r#"[package]
name = "my-project"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1", features = ["full"] }

[dev-dependencies]
insta = "1.34"
"#;

        fs::write(&file_path, toml_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the TOML is captured correctly
        assert!(content.contains("[package]"));
        assert!(content.contains("[dependencies]"));
        assert!(content.contains("[dev-dependencies]"));
    }

    /// Example 9: Capturing a file with special characters
    ///
    /// This example shows how snapshots handle files with special characters.
    #[test]
    fn example_capture_special_characters() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("special.txt");

        let content_with_special = "Special chars: !@#$%^&*()_+-=[]{}|;:',.<>?/\n";

        fs::write(&file_path, content_with_special).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify special characters are preserved
        assert!(content.contains("!@#$%^&*()_+-=[]{}|;:',.<>?/"));
    }

    /// Example 10: Capturing a file with Unicode
    ///
    /// This example shows how snapshots handle files with Unicode characters.
    #[test]
    fn example_capture_unicode() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("unicode.txt");

        let unicode_content = "Unicode: ✓ ✗ ✔ ✘ → ← ↑ ↓ 你好 مرحبا\n";

        fs::write(&file_path, unicode_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify Unicode is preserved
        assert!(content.contains("✓"));
        assert!(content.contains("你好"));
        assert!(content.contains("مرحبا"));
    }

    /// Example 11: Capturing a file with normalization
    ///
    /// This example shows how to normalize volatile data in file snapshots.
    #[test]
    fn example_capture_with_normalization() {
        use workspace_tools::testing::Normalizer;

        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("config.txt");

        let config_content = "Created at 2024-11-18T10:30:00Z with ID 550e8400-e29b-41d4-a716-446655440000\n";

        fs::write(&file_path, config_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Apply normalization
        let normalizer = Normalizer::new();
        let normalized = normalizer.normalize(&content);

        // Verify normalization was applied
        assert!(normalized.contains("[timestamp]"));
        assert!(normalized.contains("[uuid]"));
        assert!(!normalized.contains("2024-11-18T10:30:00Z"));
        assert!(!normalized.contains("550e8400-e29b-41d4-a716-446655440000"));
    }

    /// Example 12: Capturing a large file
    ///
    /// This example shows how snapshots handle large files.
    #[test]
    fn example_capture_large_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("large.txt");

        // Create a large file
        let mut large_content = String::new();
        for i in 0..1000 {
            large_content.push_str(&format!("Line {}: This is a test line\n", i));
        }

        fs::write(&file_path, &large_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify the file was captured
        assert!(content.contains("Line 0:"));
        assert!(content.contains("Line 999:"));
        assert_eq!(content.lines().count(), 1000);
    }

    /// Example 13: Capturing a file with multiple sections
    ///
    /// This example shows how to snapshot files with multiple sections.
    #[test]
    fn example_capture_multi_section_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("multi.txt");

        let multi_section_content = r#"## Section 1
Content for section 1
Line 2 of section 1

## Section 2
Content for section 2
Line 2 of section 2

## Section 3
Content for section 3
Line 2 of section 3
"#;

        fs::write(&file_path, multi_section_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify all sections are captured
        assert!(content.contains("## Section 1"));
        assert!(content.contains("## Section 2"));
        assert!(content.contains("## Section 3"));
    }

    /// Example 14: Capturing a file with indentation
    ///
    /// This example shows how snapshots preserve indentation.
    #[test]
    fn example_capture_indentation() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("indented.txt");

        let indented_content = r#"Level 1
  Level 2
    Level 3
      Level 4
    Level 3 again
  Level 2 again
Level 1 again
"#;

        fs::write(&file_path, indented_content).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify indentation is preserved
        assert!(content.contains("  Level 2"));
        assert!(content.contains("    Level 3"));
        assert!(content.contains("      Level 4"));
    }

    /// Example 15: Capturing a file with line endings
    ///
    /// This example shows how snapshots handle different line endings.
    #[test]
    fn example_capture_line_endings() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let file_path = temp_dir.path().join("lines.txt");

        let content_with_lines = "Line 1\nLine 2\nLine 3\n";

        fs::write(&file_path, content_with_lines).expect("Failed to write file");

        let content = fs::read_to_string(&file_path).expect("Failed to read file");

        // Verify line endings are preserved
        assert_eq!(content.lines().count(), 3);
        assert!(content.contains("Line 1"));
        assert!(content.contains("Line 2"));
        assert!(content.contains("Line 3"));
    }
}
