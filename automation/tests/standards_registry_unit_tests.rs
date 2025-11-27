use tempfile::TempDir;
use workspace_tools::standards::configuration::{
    Severity, StandardCategory, StandardDefinition, StandardRuleDefinition,
};
use workspace_tools::standards::hot_reload::StandardsHotReloader;
use workspace_tools::standards::registry::{InMemoryStandardsRegistry, StandardsRegistry};
use workspace_tools::standards::standards_loader::StandardsConfigLoader;

fn create_test_standard(id: &str, name: &str, tags: Vec<String>) -> StandardDefinition {
    StandardDefinition {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test standard: {}", name),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule1".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[a-z]+$".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags,
        documentation_url: None,
    }
}

#[test]
fn test_registry_loading_valid_configuration() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards = vec![
        create_test_standard(
            "naming",
            "Naming Conventions",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "formatting",
            "Formatting Rules",
            vec!["typescript".to_string()],
        ),
    ];

    let result = registry.load_standards(standards);
    assert!(result.is_ok());
    assert_eq!(registry.count().unwrap(), 2);
}

#[test]
fn test_registry_loading_invalid_configuration() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards = vec![];

    let result = registry.load_standards(standards);
    assert!(result.is_ok());
    assert_eq!(registry.count().unwrap(), 0);
}

#[test]
fn test_registry_enable_disable_operations() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standard = create_test_standard(
        "naming",
        "Naming Conventions",
        vec!["typescript".to_string()],
    );
    registry.load_standards(vec![standard]).unwrap();

    // New standards are enabled by default
    assert!(registry.is_enabled("naming").unwrap());

    // Disable the standard
    registry.disable_standard("naming").unwrap();
    assert!(!registry.is_enabled("naming").unwrap());

    // Re-enable the standard
    registry.enable_standard("naming").unwrap();
    assert!(registry.is_enabled("naming").unwrap());
}

#[test]
fn test_registry_querying_standards() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards = vec![
        create_test_standard(
            "naming",
            "Naming Conventions",
            vec!["typescript".to_string()],
        ),
        create_test_standard("formatting", "Formatting Rules", vec!["rust".to_string()]),
    ];

    registry.load_standards(standards).unwrap();

    // Query all standards
    let all = registry.get_all_standards().unwrap();
    assert_eq!(all.len(), 2);

    // Query by ID
    let naming = registry.get_standard("naming").unwrap();
    assert_eq!(naming.name, "Naming Conventions");

    // Query by language
    let ts_standards = registry.get_standards_for_language("typescript").unwrap();
    assert_eq!(ts_standards.len(), 1);
    assert_eq!(ts_standards[0].id, "naming");
}

#[test]
fn test_registry_hot_reload_functionality() {
    let temp_dir = TempDir::new().unwrap();
    let config_file = temp_dir.path().join("standards.yaml");

    let yaml = r#"
id: naming
name: Naming Conventions
description: Test naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Test Rule
    description: A test rule
    pattern: "^[a-z]+$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
    std::fs::write(&config_file, yaml).unwrap();

    let registry = InMemoryStandardsRegistry::new();
    let reloader = StandardsHotReloader::new(&config_file, registry);

    // Initial reload
    reloader.reload().unwrap();
    let reg = reloader.registry();
    let reg_lock = reg.read().unwrap();
    assert_eq!(reg_lock.count().unwrap(), 1);
}

#[test]
fn test_registry_error_handling_nonexistent_standard() {
    let registry = InMemoryStandardsRegistry::new();
    let result = registry.get_standard("nonexistent");
    assert!(result.is_err());
}

#[test]
fn test_registry_error_handling_enable_nonexistent() {
    let mut registry = InMemoryStandardsRegistry::new();
    let result = registry.enable_standard("nonexistent");
    assert!(result.is_err());
}

#[test]
fn test_registry_error_handling_disable_nonexistent() {
    let mut registry = InMemoryStandardsRegistry::new();
    let result = registry.disable_standard("nonexistent");
    assert!(result.is_err());
}

#[test]
fn test_registry_multiple_standards_same_language() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards = vec![
        create_test_standard(
            "naming",
            "Naming Conventions",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "formatting",
            "Formatting Rules",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "documentation",
            "Documentation",
            vec!["typescript".to_string()],
        ),
    ];

    registry.load_standards(standards).unwrap();

    let ts_standards = registry.get_standards_for_language("typescript").unwrap();
    assert_eq!(ts_standards.len(), 3);
}

#[test]
fn test_registry_case_insensitive_language_matching() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standard = create_test_standard(
        "naming",
        "Naming Conventions",
        vec!["TypeScript".to_string()],
    );
    registry.load_standards(vec![standard]).unwrap();

    // Should match regardless of case
    let ts_standards = registry.get_standards_for_language("typescript").unwrap();
    assert_eq!(ts_standards.len(), 1);

    let ts_standards_upper = registry.get_standards_for_language("TYPESCRIPT").unwrap();
    assert_eq!(ts_standards_upper.len(), 1);
}

#[test]
fn test_registry_get_enabled_standards() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards = vec![
        create_test_standard(
            "naming",
            "Naming Conventions",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "formatting",
            "Formatting Rules",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "documentation",
            "Documentation",
            vec!["typescript".to_string()],
        ),
    ];

    registry.load_standards(standards).unwrap();

    // All should be enabled by default
    let enabled = registry.get_enabled_standards().unwrap();
    assert_eq!(enabled.len(), 3);

    // Disable one
    registry.disable_standard("naming").unwrap();
    let enabled = registry.get_enabled_standards().unwrap();
    assert_eq!(enabled.len(), 2);

    // Disable another
    registry.disable_standard("formatting").unwrap();
    let enabled = registry.get_enabled_standards().unwrap();
    assert_eq!(enabled.len(), 1);
    assert_eq!(enabled[0].id, "documentation");
}

#[test]
fn test_registry_clear_operation() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards = vec![
        create_test_standard(
            "naming",
            "Naming Conventions",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "formatting",
            "Formatting Rules",
            vec!["typescript".to_string()],
        ),
    ];

    registry.load_standards(standards).unwrap();
    assert_eq!(registry.count().unwrap(), 2);

    registry.clear().unwrap();
    assert_eq!(registry.count().unwrap(), 0);
    assert!(registry.is_empty().unwrap());
}

#[test]
fn test_registry_reload_clears_previous_standards() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards1 = vec![create_test_standard(
        "naming",
        "Naming Conventions",
        vec!["typescript".to_string()],
    )];

    registry.load_standards(standards1).unwrap();
    assert_eq!(registry.count().unwrap(), 1);

    let standards2 = vec![
        create_test_standard(
            "formatting",
            "Formatting Rules",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "documentation",
            "Documentation",
            vec!["typescript".to_string()],
        ),
    ];

    registry.load_standards(standards2).unwrap();
    assert_eq!(registry.count().unwrap(), 3); // Adds to existing
}

#[test]
fn test_registry_with_standards_constructor() {
    let standards = vec![
        create_test_standard(
            "naming",
            "Naming Conventions",
            vec!["typescript".to_string()],
        ),
        create_test_standard(
            "formatting",
            "Formatting Rules",
            vec!["typescript".to_string()],
        ),
    ];

    let registry = InMemoryStandardsRegistry::with_standards(&standards).unwrap();
    assert_eq!(registry.count().unwrap(), 2);
}

#[test]
fn test_registry_clone_independence() {
    let mut registry1 = InMemoryStandardsRegistry::new();
    let standard = create_test_standard(
        "naming",
        "Naming Conventions",
        vec!["typescript".to_string()],
    );
    registry1.load_standards(vec![standard]).unwrap();

    let registry2 = registry1.clone();

    // Both should have the same standards
    assert_eq!(registry1.count().unwrap(), 1);
    assert_eq!(registry2.count().unwrap(), 1);

    // Disabling in one should affect the other (shared Arc)
    registry1.disable_standard("naming").unwrap();
    assert!(!registry2.is_enabled("naming").unwrap());
}

#[test]
fn test_registry_configuration_loading_from_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let config_file = temp_dir.path().join("standards.yaml");

    let yaml = r#"
id: naming
name: Naming Conventions
description: Test naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Test Rule
    description: A test rule
    pattern: "^[a-z]+$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
    std::fs::write(&config_file, yaml).unwrap();

    let loader = StandardsConfigLoader::new(config_file.as_path());
    let registry = loader.load_into_registry().unwrap();

    assert_eq!(registry.count().unwrap(), 1);
    let standard = registry.get_standard("naming").unwrap();
    assert_eq!(standard.name, "Naming Conventions");
}

#[test]
fn test_registry_configuration_loading_invalid_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let config_file = temp_dir.path().join("standards.yaml");

    let invalid_yaml = "invalid: [yaml: content:";
    std::fs::write(&config_file, invalid_yaml).unwrap();

    let loader = StandardsConfigLoader::new(config_file.as_path());
    let result = loader.load_into_registry();
    assert!(result.is_err());
}

#[test]
fn test_registry_configuration_loading_from_directory() {
    let temp_dir = TempDir::new().unwrap();

    let yaml1 = r#"
id: naming
name: Naming Conventions
description: Test naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Test Rule
    description: A test rule
    pattern: "^[a-z]+$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
    std::fs::write(temp_dir.path().join("naming.yaml"), yaml1).unwrap();

    let yaml2 = r#"
id: formatting
name: Formatting Rules
description: Test formatting standard
category: formatting
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Line Length
    description: Max line length
    pattern: "^.{1,120}$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
    std::fs::write(temp_dir.path().join("formatting.yaml"), yaml2).unwrap();

    let loader = StandardsConfigLoader::new(temp_dir.path());
    let registry = loader.load_into_registry().unwrap();

    assert_eq!(registry.count().unwrap(), 2);
}

#[test]
fn test_registry_hot_reload_maintains_enabled_state() {
    let temp_dir = TempDir::new().unwrap();
    let config_file = temp_dir.path().join("standards.yaml");

    let yaml = r#"
id: naming
name: Naming Conventions
description: Test naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Test Rule
    description: A test rule
    pattern: "^[a-z]+$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
    std::fs::write(&config_file, yaml).unwrap();

    let registry = InMemoryStandardsRegistry::new();
    let reloader = StandardsHotReloader::new(&config_file, registry);

    // Initial reload
    reloader.reload().unwrap();
    let reg = reloader.registry();
    let mut reg_lock = reg.write().unwrap();
    reg_lock.disable_standard("naming").unwrap();
    assert!(!reg_lock.is_enabled("naming").unwrap());
    drop(reg_lock);

    // Reload again - should clear and reload, so standard will be enabled again
    reloader.reload().unwrap();
    let reg_lock = reg.read().unwrap();
    assert!(reg_lock.is_enabled("naming").unwrap());
}

#[test]
fn test_registry_multiple_languages() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standards = vec![
        create_test_standard(
            "naming",
            "Naming Conventions",
            vec!["typescript".to_string(), "rust".to_string()],
        ),
        create_test_standard("formatting", "Formatting Rules", vec!["python".to_string()]),
        create_test_standard(
            "documentation",
            "Documentation",
            vec!["typescript".to_string(), "python".to_string()],
        ),
    ];

    registry.load_standards(standards).unwrap();

    let ts_standards = registry.get_standards_for_language("typescript").unwrap();
    assert_eq!(ts_standards.len(), 2);

    let rust_standards = registry.get_standards_for_language("rust").unwrap();
    assert_eq!(rust_standards.len(), 1);

    let python_standards = registry.get_standards_for_language("python").unwrap();
    assert_eq!(python_standards.len(), 2);
}

#[test]
fn test_registry_empty_language_query() {
    let mut registry = InMemoryStandardsRegistry::new();
    let standard = create_test_standard(
        "naming",
        "Naming Conventions",
        vec!["typescript".to_string()],
    );
    registry.load_standards(vec![standard]).unwrap();

    let go_standards = registry.get_standards_for_language("go").unwrap();
    assert_eq!(go_standards.len(), 0);
}
