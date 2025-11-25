use std::fs;
use tempfile::TempDir;
use workspace_tools::generation::boilerplate::{
    Boilerplate, BoilerplateApplier, BoilerplateCompatibility, BoilerplateFile,
    BoilerplateInheritance,
};
use workspace_tools::generation::template::TemplateContext;

#[test]
fn test_boilerplate_applier_simple() {
    let temp_dir = TempDir::new().unwrap();
    let project_dir = temp_dir.path().join("my_project");

    // Create a simple boilerplate
    let boilerplate = Boilerplate::new("test-bp", "1.0.0", "test-type")
        .with_file(BoilerplateFile::new("README.md", "# My Project"))
        .with_file(BoilerplateFile::new(
            "Cargo.toml",
            "[package]\nname = \"my_project\"",
        ));

    // Create context
    let context = TemplateContext::new();

    // Apply boilerplate
    let result = BoilerplateApplier::apply(&boilerplate, &project_dir, &context).unwrap();

    // Verify files were created
    assert_eq!(result.files_created.len(), 2);
    assert!(project_dir.join("README.md").exists());
    assert!(project_dir.join("Cargo.toml").exists());

    // Verify content
    let readme_content = fs::read_to_string(project_dir.join("README.md")).unwrap();
    assert_eq!(readme_content, "# My Project");
}

#[test]
fn test_boilerplate_applier_with_templates() {
    let temp_dir = TempDir::new().unwrap();
    let project_dir = temp_dir.path().join("my_project");

    // Create a boilerplate with template files
    let readme_file = BoilerplateFile::new("README.md", "# {{project_name}}\n\nAuthor: {{author}}")
        .as_template()
        .with_required_placeholder("project_name")
        .with_required_placeholder("author");

    let boilerplate = Boilerplate::new("test-bp", "1.0.0", "test-type").with_file(readme_file);

    // Create context with required placeholders
    let context = TemplateContext::new()
        .with_variable("project_name", "My Awesome Project")
        .with_variable("author", "John Doe");

    // Apply boilerplate
    let result = BoilerplateApplier::apply(&boilerplate, &project_dir, &context).unwrap();

    // Verify file was created
    assert_eq!(result.files_created.len(), 1);
    assert!(project_dir.join("README.md").exists());

    // Verify content was rendered
    let readme_content = fs::read_to_string(project_dir.join("README.md")).unwrap();
    assert_eq!(readme_content, "# My Awesome Project\n\nAuthor: John Doe");
}

#[test]
fn test_boilerplate_applier_missing_placeholder() {
    let temp_dir = TempDir::new().unwrap();
    let project_dir = temp_dir.path().join("my_project");

    // Create a boilerplate with required placeholder
    let readme_file = BoilerplateFile::new("README.md", "# {{project_name}}")
        .as_template()
        .with_required_placeholder("project_name");

    let boilerplate = Boilerplate::new("test-bp", "1.0.0", "test-type").with_file(readme_file);

    // Create context WITHOUT required placeholder
    let context = TemplateContext::new();

    // Apply boilerplate should fail
    let result = BoilerplateApplier::apply(&boilerplate, &project_dir, &context);
    assert!(result.is_err());
}

#[test]
fn test_boilerplate_applier_nested_directories() {
    let temp_dir = TempDir::new().unwrap();
    let project_dir = temp_dir.path().join("my_project");

    // Create a boilerplate with nested files
    let boilerplate = Boilerplate::new("test-bp", "1.0.0", "test-type")
        .with_file(BoilerplateFile::new("src/main.rs", "fn main() {}"))
        .with_file(BoilerplateFile::new("src/lib.rs", "pub mod utils;"))
        .with_file(BoilerplateFile::new("Cargo.toml", "[package]"));

    // Create context
    let context = TemplateContext::new();

    // Apply boilerplate
    let result = BoilerplateApplier::apply(&boilerplate, &project_dir, &context).unwrap();

    // Verify files were created
    assert_eq!(result.files_created.len(), 3);
    assert!(project_dir.join("src/main.rs").exists());
    assert!(project_dir.join("src/lib.rs").exists());
    assert!(project_dir.join("Cargo.toml").exists());
}

#[test]
fn test_boilerplate_validation() {
    // Valid boilerplate
    let boilerplate = Boilerplate::new("test", "1.0.0", "test-type");
    assert!(boilerplate.validate().is_ok());

    // Invalid version
    let invalid_boilerplate = Boilerplate::new("test", "1.0", "test-type");
    assert!(invalid_boilerplate.validate().is_err());

    // Empty name
    let invalid_boilerplate = Boilerplate::new("", "1.0.0", "test-type");
    assert!(invalid_boilerplate.validate().is_err());
}

#[test]
fn test_boilerplate_file_validation() {
    // Valid file
    let file = BoilerplateFile::new("test.txt", "content");
    assert!(file.validate().is_ok());

    // Template file with missing placeholder
    let file = BoilerplateFile::new("test.txt", "Hello {{name}}")
        .as_template()
        .with_required_placeholder("missing");
    assert!(file.validate().is_err());

    // Template file with correct placeholder
    let file = BoilerplateFile::new("test.txt", "Hello {{name}}")
        .as_template()
        .with_required_placeholder("name");
    assert!(file.validate().is_ok());
}

#[test]
fn test_boilerplate_compatibility() {
    let compat = BoilerplateCompatibility {
        framework: Some("nestjs".to_string()),
        language: Some("typescript".to_string()),
        min_version: Some("9.0.0".to_string()),
        max_version: Some("12.0.0".to_string()),
        constraints: Vec::new(),
    };

    // Compatible versions
    assert!(compat.is_compatible("nestjs", "9.0.0"));
    assert!(compat.is_compatible("nestjs", "10.0.0"));
    assert!(compat.is_compatible("nestjs", "12.0.0"));

    // Incompatible versions
    assert!(!compat.is_compatible("nestjs", "8.0.0"));
    assert!(!compat.is_compatible("nestjs", "13.0.0"));
    assert!(!compat.is_compatible("express", "10.0.0"));
}

#[test]
fn test_boilerplate_inheritance() {
    let inheritance = BoilerplateInheritance {
        base_boilerplate: "base-bp".to_string(),
        base_version: "1.0.0".to_string(),
        overrides: vec!["src/main.rs".to_string()],
    };

    assert_eq!(inheritance.base_boilerplate, "base-bp");
    assert_eq!(inheritance.base_version, "1.0.0");
    assert_eq!(inheritance.overrides.len(), 1);
}

#[test]
fn test_boilerplate_get_all_required_placeholders() {
    let file1 = BoilerplateFile::new("file1.txt", "{{name}} {{email}}")
        .as_template()
        .with_required_placeholder("name")
        .with_required_placeholder("email");

    let file2 = BoilerplateFile::new("file2.txt", "{{name}} {{age}}")
        .as_template()
        .with_required_placeholder("name")
        .with_required_placeholder("age");

    let boilerplate = Boilerplate::new("test", "1.0.0", "test-type")
        .with_file(file1)
        .with_file(file2);

    let placeholders = boilerplate.get_all_required_placeholders();
    assert_eq!(placeholders.len(), 3);
    assert!(placeholders.contains(&"name".to_string()));
    assert!(placeholders.contains(&"email".to_string()));
    assert!(placeholders.contains(&"age".to_string()));
}
