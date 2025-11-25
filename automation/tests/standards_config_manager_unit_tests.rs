use workspace_tools::standards::config::{
    DefaultStandardsConfigManager, ExportFormat, StandardsConfigManager,
};
use workspace_tools::standards::configuration::{
    Severity, StandardCategory, StandardRuleDefinition,
};
use workspace_tools::standards::{
    StandardDefinition, StandardProfile, StandardReference, VersionChange,
};

/// Helper function to create a test standard
fn create_test_standard(id: &str, name: &str) -> StandardDefinition {
    StandardDefinition {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test standard: {}", name),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: format!("{}-rule-1", id),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec!["test".to_string()],
        documentation_url: None,
    }
}

/// Test 7.1.1: Define standard and retrieve it
#[test]
fn test_define_standard_and_retrieve() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");

    let id = manager.define_standard(standard.clone()).unwrap();
    assert_eq!(id, "naming-conventions");

    let retrieved = manager.get_standard(&id).unwrap();
    assert_eq!(retrieved.id, standard.id);
    assert_eq!(retrieved.name, standard.name);
    assert_eq!(retrieved.category, standard.category);
    assert_eq!(retrieved.version, standard.version);
}

/// Test 7.1.2: List all standards
#[test]
fn test_list_standards() {
    let manager = DefaultStandardsConfigManager::new();
    let standard1 = create_test_standard("naming-conventions", "Naming Conventions");
    let standard2 = create_test_standard("formatting-rules", "Formatting Rules");
    let standard3 = create_test_standard("security-rules", "Security Rules");

    manager.define_standard(standard1).unwrap();
    manager.define_standard(standard2).unwrap();
    manager.define_standard(standard3).unwrap();

    let standards = manager.list_standards().unwrap();
    assert_eq!(standards.len(), 3);

    let ids: Vec<String> = standards.iter().map(|s| s.id.clone()).collect();
    assert!(ids.contains(&"naming-conventions".to_string()));
    assert!(ids.contains(&"formatting-rules".to_string()));
    assert!(ids.contains(&"security-rules".to_string()));
}

/// Test 7.1.3: Update standard
#[test]
fn test_update_standard() {
    let manager = DefaultStandardsConfigManager::new();
    let mut standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard.clone()).unwrap();

    // Update the standard
    standard.name = "Updated Naming Conventions".to_string();
    standard.description = "Updated description".to_string();
    manager
        .update_standard("naming-conventions", standard.clone())
        .unwrap();

    let retrieved = manager.get_standard("naming-conventions").unwrap();
    assert_eq!(retrieved.name, "Updated Naming Conventions");
    assert_eq!(retrieved.description, "Updated description");
}

/// Test 7.1.4: Version standard with changes
#[test]
fn test_version_standard_with_changes() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard).unwrap();

    let changes = vec![
        VersionChange::RuleAdded("new-rule-1".to_string()),
        VersionChange::RuleAdded("new-rule-2".to_string()),
    ];

    let version = manager
        .version_standard("naming-conventions", changes)
        .unwrap();
    assert_eq!(version, "1.0.0");

    let history = manager.get_version_history("naming-conventions").unwrap();
    // History includes initial version + the new version we just created
    assert_eq!(history.len(), 2);
    assert_eq!(history[1].version, "1.0.0");
    assert_eq!(history[1].changes.len(), 2);
}

/// Test 7.1.5: Get version history
#[test]
fn test_get_version_history() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard).unwrap();

    // Create multiple versions
    let changes1 = vec![VersionChange::RuleAdded("rule-1".to_string())];
    manager
        .version_standard("naming-conventions", changes1)
        .unwrap();

    let changes2 = vec![VersionChange::RuleAdded("rule-2".to_string())];
    manager
        .version_standard("naming-conventions", changes2)
        .unwrap();

    let history = manager.get_version_history("naming-conventions").unwrap();
    // History includes initial version + 2 new versions
    assert_eq!(history.len(), 3);
}

/// Test 7.1.6: Create profile with standards
#[test]
fn test_create_profile_with_standards() {
    let manager = DefaultStandardsConfigManager::new();
    let standard1 = create_test_standard("naming-conventions", "Naming Conventions");
    let standard2 = create_test_standard("formatting-rules", "Formatting Rules");

    manager.define_standard(standard1).unwrap();
    manager.define_standard(standard2).unwrap();

    let profile = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict Profile".to_string(),
        description: "Strict standards for TypeScript projects".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![
            StandardReference {
                standard_id: "naming-conventions".to_string(),
                version: "1.0.0".to_string(),
                severity_override: None,
            },
            StandardReference {
                standard_id: "formatting-rules".to_string(),
                version: "1.0.0".to_string(),
                severity_override: Some(Severity::Warning),
            },
        ],
        created_at: None,
        updated_at: None,
    };

    let id = manager.create_profile(profile.clone()).unwrap();
    assert_eq!(id, "typescript-strict");

    let retrieved = manager.get_profile(&id).unwrap();
    assert_eq!(retrieved.id, profile.id);
    assert_eq!(retrieved.standards.len(), 2);
}

/// Test 7.1.7: List profiles
#[test]
fn test_list_profiles() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard).unwrap();

    let profile1 = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict".to_string(),
        description: "Strict TypeScript profile".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: "1.0.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    let profile2 = StandardProfile {
        id: "python-pep8".to_string(),
        name: "Python PEP8".to_string(),
        description: "PEP8 Python profile".to_string(),
        technology_stack: vec!["Python".to_string()],
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: "1.0.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    manager.create_profile(profile1).unwrap();
    manager.create_profile(profile2).unwrap();

    let profiles = manager.list_profiles().unwrap();
    assert_eq!(profiles.len(), 2);
}

/// Test 7.1.8: Pin standard version for project
#[test]
fn test_pin_standard_version() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard).unwrap();

    manager
        .pin_standard_version("my-project", "naming-conventions", "1.0.0")
        .unwrap();

    let pinned = manager
        .get_pinned_version("my-project", "naming-conventions")
        .unwrap();
    assert_eq!(pinned, Some("1.0.0".to_string()));
}

/// Test 7.1.9: Get pinned version returns None when not pinned
#[test]
fn test_get_pinned_version_not_pinned() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard).unwrap();

    let pinned = manager
        .get_pinned_version("my-project", "naming-conventions")
        .unwrap();
    assert_eq!(pinned, None);
}

/// Test 7.1.10: Export standards to YAML
#[test]
fn test_export_standards_to_yaml() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard).unwrap();

    let yaml = manager
        .export_standards(&["naming-conventions".to_string()], ExportFormat::Yaml)
        .unwrap();

    assert!(yaml.contains("naming-conventions"));
    assert!(yaml.contains("Naming Conventions"));
    assert!(yaml.contains("Test standard"));
}

/// Test 7.1.11: Export standards to JSON
#[test]
fn test_export_standards_to_json() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("naming-conventions", "Naming Conventions");
    manager.define_standard(standard).unwrap();

    let json = manager
        .export_standards(&["naming-conventions".to_string()], ExportFormat::Json)
        .unwrap();

    assert!(json.contains("naming-conventions"));
    assert!(json.contains("Naming Conventions"));
    assert!(json.contains("Test standard"));
}

/// Test 7.1.12: Export multiple standards
#[test]
fn test_export_multiple_standards() {
    let manager = DefaultStandardsConfigManager::new();
    let standard1 = create_test_standard("naming-conventions", "Naming Conventions");
    let standard2 = create_test_standard("formatting-rules", "Formatting Rules");

    manager.define_standard(standard1).unwrap();
    manager.define_standard(standard2).unwrap();

    let json = manager
        .export_standards(
            &[
                "naming-conventions".to_string(),
                "formatting-rules".to_string(),
            ],
            ExportFormat::Json,
        )
        .unwrap();

    assert!(json.contains("naming-conventions"));
    assert!(json.contains("formatting-rules"));
}

/// Test 7.1.13: Schema validation on define
#[test]
fn test_schema_validation_on_define() {
    let manager = DefaultStandardsConfigManager::new();

    // Create an invalid standard (empty ID)
    let invalid_standard = StandardDefinition {
        id: String::new(),
        name: "Invalid Standard".to_string(),
        description: "This standard has an empty ID".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![],
        tags: vec![],
        documentation_url: None,
    };

    let result = manager.define_standard(invalid_standard);
    assert!(result.is_err());
}

/// Test 7.1.14: Pattern validation on define
#[test]
fn test_pattern_validation_on_define() {
    let manager = DefaultStandardsConfigManager::new();

    // Create a standard with invalid regex pattern
    let invalid_standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "Test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "[invalid(regex".to_string(), // Invalid regex
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = manager.define_standard(invalid_standard);
    assert!(result.is_err());
}

/// Test 7.1.15: Create profile with non-existent standard fails
#[test]
fn test_create_profile_with_nonexistent_standard() {
    let manager = DefaultStandardsConfigManager::new();

    let profile = StandardProfile {
        id: "test-profile".to_string(),
        name: "Test Profile".to_string(),
        description: "Test profile".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![StandardReference {
            standard_id: "nonexistent-standard".to_string(),
            version: "1.0.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    let result = manager.create_profile(profile);
    assert!(result.is_err());
}

/// Test 7.1.16: Get non-existent standard fails
#[test]
fn test_get_nonexistent_standard() {
    let manager = DefaultStandardsConfigManager::new();
    let result = manager.get_standard("nonexistent");
    assert!(result.is_err());
}

/// Test 7.1.17: Get non-existent profile fails
#[test]
fn test_get_nonexistent_profile() {
    let manager = DefaultStandardsConfigManager::new();
    let result = manager.get_profile("nonexistent");
    assert!(result.is_err());
}

/// Test 7.1.18: Update non-existent standard fails
#[test]
fn test_update_nonexistent_standard() {
    let manager = DefaultStandardsConfigManager::new();
    let standard = create_test_standard("test-standard", "Test Standard");
    let result = manager.update_standard("nonexistent", standard);
    assert!(result.is_err());
}

/// Test 7.1.19: Version non-existent standard fails
#[test]
fn test_version_nonexistent_standard() {
    let manager = DefaultStandardsConfigManager::new();
    let changes = vec![VersionChange::RuleAdded("rule-1".to_string())];
    let result = manager.version_standard("nonexistent", changes);
    assert!(result.is_err());
}

/// Test 7.1.20: Pin version for non-existent standard fails
#[test]
fn test_pin_version_nonexistent_standard() {
    let manager = DefaultStandardsConfigManager::new();
    let result = manager.pin_standard_version("my-project", "nonexistent", "1.0.0");
    assert!(result.is_err());
}
